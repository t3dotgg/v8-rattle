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

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_maybe;
use crate::include::v8_maybe::{Construct_3, Dtor, NewWithZone, OpAssign};
use crate::include::v8_platform::{IdleTask, Task, TaskRunner, TraceStateObserver};
use crate::lib::{compare, functional, hash_table, tree};
use crate::lib::algorithm::{CmpWithValue, Eq, EqWithValue, LessVoid, Swap, SwapVoid};
use crate::lib::array::array;
use crate::lib::compare::{
    Closure, CmpUnspecifiedParam, SYNTH_THREE_WAY_STATIC, cmp_2, eq_strong_ordering_2, gt_strong_ordering,
    gt_strong_ordering_2, lt_strong_ordering, lt_strong_ordering_2, strong_ordering, weak_ordering,
};
use crate::lib::deque::__deque_iterator;
use crate::lib::functional::{HashPtr, equal_to, less};
use crate::lib::hash_table::{
    ConstructNodeHash, ConstructNodeHashPiecewiseConstructT, ConstructNodeHashPiecewiseConstructT_2,
    HashNodeI32I32Pair, HashNodeUsizePtr, HashTableEmplaceUniqueClosure, HashTableEmplaceUniqueClosureI32PairMove,
    HashTableEmplaceUniqueClosureTuple, HashTableEmplaceUniqueClosureU32I32, HashTableEmplaceUniqueClosureU32Vector,
    HashTableEmplaceUniqueClosureUsizePtr, HashTableEmplaceUniqueClosure_2, TryKeyExtraction, TryKeyExtractionBlock,
    TryKeyExtractionPiecewiseConstructT, TryKeyExtractionPiecewiseConstructTIsize,
    TryKeyExtractionPiecewiseConstructTJsDispatchHandle, __hash_const_iterator, __hash_iterator, __hash_node,
    __hash_node_destructor, __hash_table,
};
use crate::lib::iterator::{__wrap_iter, istreambuf_iterator, move_iterator, reverse_iterator};
use crate::lib::list::list;
use crate::lib::map::{MapUsizeString, __map_value_compare};
use crate::lib::memory::{
    AllocatorDestroyRangeReverse, ConstructAt, ConstructAtSimd128ReplaceLaneOp, ConstructWithPc, ConstructWithString,
    Construct_2, HashSharedPtr, NewWith3Values, NewWithI32, NewWithU1, UninitializedMoveClosure,
    UninitializedValueConstructNClosure, UniquePtrArray_2, UniquePtrI32VectorDefaultDelete, __is_valid_range,
    allocator, default_delete, shared_ptr, unique_ptr, unique_ptr_2, weak_ptr,
};
use crate::lib::optional::{nullopt_t, optional, optional_2};
use crate::lib::set::set;
use crate::lib::span::span;
use crate::lib::string::{
    CharTraitsI8, HashBasicString, InitWithSentinelClosure, InitWithSizeClosure, InitWithSizeClosureI8, cmp_str, string,
};
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    CallTopLevelLiveRange, CallWithValue, Greater, Greater_2, Less, Less_2, TreeEmplaceUniqueClosureStringPair,
    TreeEmplaceUniqueClosureStringPair_2, TreeInsertRangeUniqueClosure, TreeInsertRangeUniqueClosure_2,
    TreeIteratorI32Isize, TreeIteratorU32, TreeIteratorUsizePairString, TreeNodeBoolU32, TreeNodeBoolUsizeValueType,
    TreeNodeI32I32ValueType, TreeNodeI32Isize, TreeNodeI32String, TreeNodeI32StringView, TreeNodeI32U32,
    TreeNodeI32UnorderedSet, TreeNodeI32Vector, TreeNodeI8UniqueArray, TreeNodeStringBasicStringI32,
    TreeNodeStringBasicStringU32, TreeNodeStringConst, TreeNodeStringMapUsize, TreeNodeTimeTicks, TreeNodeU32F64,
    TreeNodeU32I32, TreeNodeU32PairU8, TreeNodeU32U32, TreeNodeU32UsizePair, TreeNodeU32UsizeValueType, TreeNodeU8,
    TreeNodeU8Ptr, TreeNodeUsizeI32, TreeNodeUsizePairString, TreeNodeUsizeString, TreeNodeUsizeUsize,
    TreeNodeWasmCodePointer, __tree, __tree_const_iterator, __tree_iterator, __tree_node, __tree_node_2,
};
use crate::lib::tuple::{
    TupleArray, TupleListList, get_mut_tuple_ref_2, get_mut_tuple_ref_3, tuple, tuple_0, tuple_1, tuple_13, tuple_1_2,
    tuple_1_3, tuple_2, tuple_4,
};
use crate::lib::unordered_map::{
    UnorderedMapEqualU32Vector, UnorderedMapEqualUsizePtr, UnorderedMapHasherU32Vector, UnorderedMapHasherUsizePtr,
    __hash_map_iterator, __unordered_map_equal, __unordered_map_hasher,
};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::vector::{VectorI8UniqueArray, VectorU32PairU8, VectorUsizePairUsize, vector, vector_destroy_vector};
use crate::opaque::{
    HashValueTypeI32VectorI32, HashValueTypeI8, HashValueTypeU32, HashValueTypeUsizeU32, HashValueTypeUsizeUsize,
    ValueTypeSyncPointState, ValueTypeUsize, __hash_value_type, __value_type,
};
use crate::src::base::{hashing, lazy_instance, small_map, unique_array};
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::base::hashing::{HashValue, hash};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::region_allocator::{AddressEndOrder, RegionAllocatorRegion, SizeAddressOrder};
use crate::src::base::small_map::{SmallMapMap, select_equal_key_equal_key};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::synchronization_point_support::SyncPointState;
use crate::src::codegen::compiler;
use crate::src::common::globals::{HeapObjectReferenceType, InlineCacheState, WasmCodePointer};
use crate::src::heap::memory_pool::Ctor;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetI32Allocator, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorHash, raw_hash_set_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::NewWithDynamicImportData;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "benchmarks")]
use crate::lib::tree::{
    TreeIteratorObjectTemplate, TreeNodeCounter, TreeNodeCounterStat, TreeNodeObjectTemplate,
    TreeNodePerFamilyRunReports,
};
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::copies::lib::utility::{
    __try_key_extraction_impl_counter_stat, __try_key_extraction_impl_object_template,
    __try_key_extraction_impl_piecewise_construct_t_i32, __try_key_extraction_impl_piecewise_construct_t_string,
    __try_key_extraction_impl_piecewise_construct_t_string_2, __try_key_extraction_impl_string_basic_string,
};
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, CounterFlags};
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::PerFamilyRunReports;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::statistics::CounterStat;
#[cfg(feature = "cctest")]
use crate::lib::tree::{TreeNodeCcTest, TreeNodeCodeEventEntry, TreeNodeSymbolInfo};
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::CcTest;
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::lib::utility::{
    __try_key_extraction_impl_arg1, __try_key_extraction_impl_arg1_basic_string,
};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper::SymbolInfo;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_sampler_api::CodeEventEntry;
#[cfg(feature = "mksnapshot")]
use crate::opaque::ValueTypeRootIndex;
#[cfg(feature = "mksnapshot")]
use crate::src::snapshot::copies::lib::utility::__try_key_extraction_impl_ref;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json_parser::JsonValue;
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::utility::{
    __try_key_extraction_impl_piecewise_construct_t_string_move,
    __try_key_extraction_impl_piecewise_construct_t_string_tuple,
    __try_key_extraction_impl_piecewise_construct_t_string_tuple_2,
    __try_key_extraction_impl_piecewise_construct_t_string_view,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::{BindingInfo, BuilderSlot};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::ArgSpec;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::SelectorRegistryEntry;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::fuzzer::SignatureInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Statement;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Binding;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::Generator;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generators::GenIntlOpsEnum;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::Mutator;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::probing::Hit;
#[cfg(feature = "redline")]
use crate::lib::hash_table::{HashNodeBindingInfo, HashTableBindingInfo, HashTableEmplaceUniqueClosureStringView};
#[cfg(feature = "redline")]
use crate::lib::tree::{
    TreeIteratorSelectorRegistryEntry, TreeIteratorSelectorRegistryEntry_2, TreeIteratorSelectorRegistryEntry_3,
    TreeNodeSelectorRegistryEntry, TreeNodeSelectorRegistryEntry_2, TreeNodeSelectorRegistryEntry_3,
    TreeNodeSignatureInfo,
};
#[cfg(feature = "redline")]
use crate::opaque::ValueTypeHit;
#[cfg(feature = "shell")]
use crate::lib::hash_table::HashNodeCounter;
#[cfg(feature = "shell")]
use crate::lib::tree::TreeIteratorWorker;
#[cfg(feature = "shell")]
use crate::opaque::{ValueTypeCachedData, ValueTypeContext, ValueTypeFunction, ValueTypeModuleString, ValueTypeObject};
#[cfg(feature = "shell")]
use crate::src::d8::copies::lib::utility::{
    __try_key_extraction_impl_copy, __try_key_extraction_impl_piecewise_construct_t_isolate,
    __try_key_extraction_impl_piecewise_construct_t_string_basic_string,
    __try_key_extraction_impl_piecewise_construct_t_string_pair, __try_key_extraction_impl_piecewise_construct_t_u32,
};
#[cfg(feature = "shell")]
use crate::src::d8::d8::{DynamicImportData, ModuleType, SerializationData, Worker};
#[cfg(feature = "testing")]
use crate::lib::tree::{
    TreeIteratorDevToolsSession, TreeNodeContext, TreeNodeDevToolsSession, TreeNodeI32Map, TreeNodeMockObjectState,
    TreeNodeTypeParameterizedTestSuiteInfo,
};
#[cfg(feature = "testing")]
use crate::lib::variant::UnionWasmValuePrintSymbol;
#[cfg(feature = "testing")]
use crate::lib::vector::VectorContextGlobal;
#[cfg(feature = "testing")]
use crate::opaque::ValueTypeModuleU16;
#[cfg(feature = "testing")]
use crate::test_::common::copies::lib::utility::{
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_move,
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple,
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_2,
    __try_key_extraction_impl_closure_piecewise_construct_t_u16_move,
    __try_key_extraction_impl_closure_piecewise_construct_t_u16_tuple,
    __try_key_extraction_impl_closure_piecewise_construct_t_void,
    __try_key_extraction_impl_closure_piecewise_construct_t_wasm_opcode, __try_key_extraction_impl_expectation,
    __try_key_extraction_impl_untyped_function_mocker_base,
};
#[cfg(feature = "testing")]
use crate::test_::common::wasm::fuzzer_common::PrintSymbol;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, ExpectationLess, UntypedFunctionMockerBase,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteInfo;
#[cfg(feature = "torque_base")]
use crate::lib::hash_table::{
    HashNodeIdentifier, HashTableEmplaceUniqueClosureExpressionMove, HashTableEmplaceUniqueClosureExpressionMove_2,
};
#[cfg(feature = "torque_base")]
use crate::lib::map::{JsonObject, MapSourcePosition};
#[cfg(feature = "torque_base")]
use crate::lib::set::{SetItem, SetSourceId};
#[cfg(feature = "torque_base")]
use crate::lib::tree::{
    TreeNodeAggregateType, TreeNodeBitFieldStructDeclaration, TreeNodeClassType, TreeNodeJsonObject, TreeNodeJsonValue,
    TreeNodeLocalValue, TreeNodePerFileStreams, TreeNodePublishDiagnosticsNotification, TreeNodeSourceIdSet,
    TreeNodeSourceIdString, TreeNodeSourceIdTorqueMacro, TreeNodeSourcePosition, TreeNodeSourcePositionPair,
    TreeNodeStringBasicStringDefinitionLocation, TreeNodeStringBasicStringExternMacro, TreeNodeStringMapSourcePosition,
    TreeNodeSymbolString, TreeNodeVisitResult,
};
#[cfg(feature = "torque_base")]
use crate::lib::vector::{GenericParameters, LabelDeclarationVector, NameVector, TypeVector, VectorSourcePosition};
#[cfg(feature = "torque_base")]
use crate::opaque::{
    HashValueTypeDeclarable, ValueTypeDeclarable, ValueTypeExternMacro, ValueTypeInstanceTypeTreeInstanceTypeTree,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::{cfg, implementation_visitor};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{BitFieldStructDeclaration, GenericParameter, Identifier};
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::lib::utility;
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::lib::utility::__try_key_extraction_impl_piecewise_construct_t_expression;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{Declarable, ExternMacro, GenericCallable, Macro, TorqueMacro};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Item, Symbol};
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::{CppInclude, PerFileStreams};
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::LocalValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::instance_type_generator::{CompareUnconstrainedTypes, InstanceTypeTree};
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::DefinitionLocation;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::message::PublishDiagnosticsNotification;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{LineAndColumn, SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{
    AggregateType, BuiltinPointerType, ClassType, LabelDeclaration, Type, TypeLess, UnionType, VisitResult,
};
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::node_hash_set::NodeHashSetPolicy;
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::ExportSnapshot;
#[cfg(feature = "unittests")]
use crate::imports::dispose_33;
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::lib::hash_table::HashTableEmplaceUniqueClosureMutrtcvoid;
#[cfg(feature = "unittests")]
use crate::lib::json::value;
#[cfg(feature = "unittests")]
use crate::lib::tree::{
    TreeIteratorI32MoveOnlyType, TreeIteratorI8, TreeIteratorModule, TreeIteratorUsizeMoveOnlyType, TreeNodeBlock,
    TreeNodeCanonicalTypeIndex, TreeNodeCapturedOperation, TreeNodeConstant, TreeNodeExportSnapshot,
    TreeNodeI32MachineRepresentation, TreeNodeI32MoveOnlyType, TreeNodeI32UseCounterFeature, TreeNodeI8Array,
    TreeNodeInterpreterStateKey, TreeNodeMachineRepresentation, TreeNodeModule, TreeNodeMutablePage,
    TreeNodeUsizeMoveOnlyType, TreeNodeValue,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{TupleElementOfImplCorpusTypeVariantList, TupleI8Variant, TupleU8ListU8};
#[cfg(feature = "unittests")]
use crate::lib::unordered_map::{
    UnorderedMapEqualI8CharTraitsCrashKeyStoreEntry, UnorderedMapHasherI8CharTraitsCrashKeyStoreEntry,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple, CopyConstructorStringTuple,
    TraitsString, VariantVariant,
};
#[cfg(feature = "unittests")]
use crate::opaque::{
    HashValueTypeCrashKeyStoreEntry, ValueTypeAllocatedOperand, ValueTypeConstantOperand, ValueTypeGcHistogram,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceBranchEliminationReducerGraphVisitor;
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
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant,
    TupleI8, TupleStringBasicStringCopyableAny, TupleU8ElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::utility::{
    __try_key_extraction_impl_closure_allocated_operand, __try_key_extraction_impl_closure_constant_operand,
    __try_key_extraction_impl_closure_export_snapshot, __try_key_extraction_impl_closure_i32,
    __try_key_extraction_impl_closure_module, __try_key_extraction_impl_closure_piecewise_construct_t_i32_move_i32,
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_move_tuple,
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_i32,
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple,
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple_2,
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple_3,
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple_4,
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple_5,
    __try_key_extraction_impl_closure_piecewise_construct_t_interpreter_state_key,
    __try_key_extraction_impl_closure_piecewise_construct_t_machine_representation,
    __try_key_extraction_impl_closure_piecewise_construct_t_machine_representation_2,
    __try_key_extraction_impl_closure_piecewise_construct_t_shuffle_key,
    __try_key_extraction_impl_closure_piecewise_construct_t_string_move,
    __try_key_extraction_impl_closure_piecewise_construct_t_string_move_2,
    __try_key_extraction_impl_closure_piecewise_construct_t_string_move_3,
    __try_key_extraction_impl_closure_piecewise_construct_t_string_move_4,
    __try_key_extraction_impl_closure_piecewise_construct_t_string_tuple,
    __try_key_extraction_impl_closure_piecewise_construct_t_u32,
    __try_key_extraction_impl_closure_piecewise_construct_t_use_counter_feature,
    __try_key_extraction_impl_closure_piecewise_construct_t_usize_move,
    __try_key_extraction_impl_closure_piecewise_construct_t_usize_tuple, __try_key_extraction_impl_closure_u32,
    __try_key_extraction_impl_closure_u32_ref, __try_key_extraction_impl_closure_usize, __try_key_extraction_impl_i8,
    __try_key_extraction_impl_str, __try_key_extraction_impl_with_key_address_region,
    __try_key_extraction_impl_with_key_base_page, __try_key_extraction_impl_with_key_copy_assignable,
    __try_key_extraction_impl_with_key_f32, __try_key_extraction_impl_with_key_f64,
    __try_key_extraction_impl_with_key_i16, __try_key_extraction_impl_with_key_i32,
    __try_key_extraction_impl_with_key_i32_2, __try_key_extraction_impl_with_key_i32_move,
    __try_key_extraction_impl_with_key_i32_move_2, __try_key_extraction_impl_with_key_i32_move_3,
    __try_key_extraction_impl_with_key_i64, __try_key_extraction_impl_with_key_i8,
    __try_key_extraction_impl_with_key_instruction_operand, __try_key_extraction_impl_with_key_isize,
    __try_key_extraction_impl_with_key_isize_move, __try_key_extraction_impl_with_key_machine_representation,
    __try_key_extraction_impl_with_key_move_assignable, __try_key_extraction_impl_with_key_node,
    __try_key_extraction_impl_with_key_normal_page, __try_key_extraction_impl_with_key_not_assignable,
    __try_key_extraction_impl_with_key_op_index, __try_key_extraction_impl_with_key_position_table_entry,
    __try_key_extraction_impl_with_key_rune_range, __try_key_extraction_impl_with_key_rune_range_move,
    __try_key_extraction_impl_with_key_shuffle_key, __try_key_extraction_impl_with_key_smi,
    __try_key_extraction_impl_with_key_string, __try_key_extraction_impl_with_key_string_2,
    __try_key_extraction_impl_with_key_string_3, __try_key_extraction_impl_with_key_u16,
    __try_key_extraction_impl_with_key_u64, __try_key_extraction_impl_with_key_u8,
    __try_key_extraction_impl_with_key_usize, __try_key_extraction_impl_with_key_usize_2,
    __try_key_extraction_impl_with_key_void, __try_key_extraction_impl_with_key_void_move, eq_interpreter_state_key,
    eq_u32, eq_variable_allocation_info,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::gc_tracer_unittest::GcHistogram;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::CrashKeyStoreEntry;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_compilation_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatformMockJobHandle;
#[cfg(feature = "unittests")]
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::{CopyableAny, MoveOnlyAny};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFAEdge;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::inspector_protocol::crdtp::find_by_first_test::TestObject;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::LengthThenLex;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::{RuneRange, RuneRangeLess};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Protocol;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Debugger::Location;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Runtime::PropertyPreview;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::{V8InspectorSessionInspectable, V8StackTraceId};
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_profiler::EmbedderGraph;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::lib::functional::EqualToSharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::lib::hash_table::{
    ConstructNodeHashBlock, HashNodeAbstractCode, HashNodeCpuProfiler, HashNodeI32FlatHashSet,
    HashNodeNativeContextTagInfo, HashNodeNodeIsizePair, HashNodeNodeValueNode, HashNodeProfileNode,
    HashNodePropertyAccessInfo, HashNodePropertyPreview, HashNodeU32JSDispatchHandle, HashNodeUsizePair,
    HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey, HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
    HashTableEmplaceUniqueClosureAbstractCode, HashTableEmplaceUniqueClosureCodeEntryAndPosition,
    HashTableEmplaceUniqueClosureDebugSideTable, HashTableEmplaceUniqueClosureEphemeronHashTable,
    HashTableEmplaceUniqueClosureImportWrapperCacheKey, HashTableEmplaceUniqueClosureIsizePair,
    HashTableEmplaceUniqueClosureMemoryChunkTuple, HashTableEmplaceUniqueClosureNativeContextTagInfoJSPrototype,
    HashTableEmplaceUniqueClosurePropertyAccessTarget, HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey,
    HashTableEmplaceUniqueClosureString16, HashTableEmplaceUniqueClosureString16Move,
    HashTableEmplaceUniqueClosureValueNodeTuple, HashTableNativeContextTagInfo, HashTableProfileNode,
    HashTableU32JSDispatchHandle, HashTableUsizePair, HashTableZoneAllocator,
};
#[cfg(feature = "v8")]
use crate::lib::map::MapOpIndex;
#[cfg(feature = "v8")]
use crate::lib::optional::{OptionalMoveBaseNativeModule, OptionalVariable};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::dtptngen::DateTimePatternGenerator;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::SimpleDateFormat;
#[cfg(feature = "v8")]
use crate::lib::tree::{
    TreeIteratorAccessorPair, TreeIteratorAstRawString, TreeIteratorBranchCondition,
    TreeIteratorDefaultForegroundTaskRunner, TreeIteratorF64, TreeIteratorI32I32, TreeIteratorI32ZoneList,
    TreeIteratorI32ZoneMap, TreeIteratorInlinedAllocation, TreeIteratorInliningTree, TreeIteratorInstructionOperand,
    TreeIteratorMapRefZoneCompactSet, TreeIteratorMapRefZoneVector, TreeIteratorNativeModule, TreeIteratorNodeI32,
    TreeIteratorNodeNode, TreeIteratorNodeU32, TreeIteratorNodeWithType, TreeIteratorScript,
    TreeIteratorSegmentedTableSegment, TreeIteratorSegmentedTableSegment_2, TreeIteratorSegmentedTableSegment_3,
    TreeIteratorSegmentedTableSegment_4, TreeIteratorSourceTextModule, TreeIteratorStoreOp, TreeIteratorTree,
    TreeIteratorUsizePairUsize, TreeNodeAllocatedOperand, TreeNodeAssessment, TreeNodeAstNodeSourceRanges,
    TreeNodeAstRawString, TreeNodeBasicBlock, TreeNodeBlockAssessments, TreeNodeBoundsCheckInfo,
    TreeNodeBranchCondition, TreeNodeBreakpointInfo, TreeNodeBytecodeGraphBuilderEnvironment, TreeNodeCaseClause,
    TreeNodeChooseOneOfTwoPredecessorStatesDummy, TreeNodeCodeEntryMapInfo, TreeNodeCompilationPriority,
    TreeNodeComputeStateFromManyPredecessorsVote, TreeNodeContextScopeInfo, TreeNodeDefaultForegroundTaskRunner,
    TreeNodeDelayedAssessments, TreeNodeF64, TreeNodeFieldInfo, TreeNodeFieldInfo_2, TreeNodeFieldOrElementValue,
    TreeNodeFloat64Constant, TreeNodeHeadAndTailIsolate, TreeNodeHeadAndTailVoid, TreeNodeHeapConstantHeapObjectRef,
    TreeNodeHeapConstantUsize, TreeNodeHoleyFloat64Constant, TreeNodeI32I32Pair, TreeNodeI32InstructionOperand,
    TreeNodeI32TopLevelLiveRange, TreeNodeI32ZoneList, TreeNodeI32ZoneMap, TreeNodeInductionVariable,
    TreeNodeInlinedAllocation, TreeNodeInliningTree, TreeNodeInstructionOperand, TreeNodeInt32Constant,
    TreeNodeIntPtrConstant, TreeNodeJitAllocation, TreeNodeJitPage, TreeNodeJumpInfo, TreeNodeMapRefZoneCompactSet,
    TreeNodeMapRefZoneVector, TreeNodeMeasureUnit, TreeNodeMigrateMovesDummy, TreeNodeMovableLabel, TreeNodeNameMap,
    TreeNodeNodeBasicBlock, TreeNodeNodeCodeAssemblerVariableImpl, TreeNodeNodeObservation,
    TreeNodeNodePersistentMapI32, TreeNodeNodePersistentMapNodeFieldInfo, TreeNodeNodePersistentMapU32,
    TreeNodeNodeUse, TreeNodeNodeVariable, TreeNodeNodeVector, TreeNodeNodeWithType, TreeNodeOpIndex,
    TreeNodeOrderedStats, TreeNodeOsrScopeState, TreeNodePageMemoryRegion, TreeNodePerContextData, TreeNodePhaseStats,
    TreeNodePhiMapValue, TreeNodeRange, TreeNodeRangeStack, TreeNodeRootConstant, TreeNodeScript, TreeNodeSmiConstant,
    TreeNodeSourceTextModuleDescriptorEntry, TreeNodeSourceTextModuleDescriptorEntry_2, TreeNodeStackSegment,
    TreeNodeTaggedIndexConstant, TreeNodeTree, TreeNodeTrustedConstant, TreeNodeU32PairCallTargetVector,
    TreeNodeU32Smi, TreeNodeUint32Constant, TreeNodeUsePosition, TreeNodeUsizeMoveKey, TreeNodeUsizeOpIndex,
    TreeNodeUsizePairUsize, TreeNodeUsizeZone, TreeNodeV8InspectorSessionImpl, TreeNodeWasmCode,
    TreeNodeWasmCompileControls, TreeNodeWireBytesRef,
};
#[cfg(feature = "v8")]
use crate::lib::tuple::TupleScript;
#[cfg(feature = "v8")]
use crate::lib::unordered_map::{
    UnorderedMapEqualDebugSideTable, UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo,
    UnorderedMapEqualU32JSDispatchHandle, UnorderedMapHasherDebugSideTable,
    UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo, UnorderedMapHasherU32JSDispatchHandle,
    UnorderedMapInspectedContext,
};
#[cfg(feature = "v8")]
use crate::lib::unordered_set::UnorderedSetHeapObject;
#[cfg(feature = "v8")]
use crate::lib::vector::{PinnedObjects, ProfileStackTrace, SpaceStates, VectorU32PairCallTargetVector};
#[cfg(feature = "v8")]
use crate::opaque::{
    HashValueTypeAsyncCompileJob, HashValueTypeBytecodeSequenceNode, HashValueTypeDebugSideTable, HashValueTypeFlag,
    HashValueTypeGeneratorSplitEdge, HashValueTypeHeapObject, HashValueTypeI32UnorderedMap,
    HashValueTypeI32VectorString16, HashValueTypeIsolateInfo, HashValueTypeNativeModuleInfo, HashValueTypeNodeBase,
    HashValueTypePageMemoryRegion, HashValueTypeSampler, HashValueTypeSamplingHeapProfilerSample,
    HashValueTypeTypedSlots, HashValueTypeV8ConsoleMessageStorage, HashValueTypeValue, HashValueTypeWasmCode,
    HashValueTypeWeakScriptHandle, ValueTypeAllocationNode, ValueTypeCalendar, ValueTypeDateTimePatternGenerator,
    ValueTypeDisassemblyCollectorImpl, ValueTypeI32, ValueTypeI32Vector, ValueTypeLocation, ValueTypeNativeModule,
    ValueTypeNode, ValueTypeOpIndex, ValueTypeProtocolPromiseHandler, ValueTypeSimpleDateFormat, ValueTypeWasmCode,
};
#[cfg(feature = "v8")]
use crate::src::api::api;
#[cfg(feature = "v8")]
use crate::src::ast::ast::{
    BinaryOperation, CaseClause, Conditional, ConditionalChain, Expression, FunctionLiteral, IfStatement,
    IterationStatement, JumpStatement, NaryOperation, Suspend, SwitchStatement, TryCatchStatement, TryFinallyStatement,
    VariableProxy,
};
#[cfg(feature = "v8")]
use crate::src::ast::ast_source_ranges::{
    AstNodeSourceRanges, BinaryOperationSourceRanges, BlockSourceRanges, CaseClauseSourceRanges,
    ConditionalChainSourceRanges, ConditionalSourceRanges, ExpressionSourceRanges, FunctionLiteralSourceRanges,
    IfStatementSourceRanges, IterationStatementSourceRanges, JumpStatementSourceRanges, NaryOperationSourceRanges,
    SuspendSourceRanges, SwitchStatementSourceRanges, ThrowSourceRanges, TryCatchStatementSourceRanges,
    TryFinallyStatementSourceRanges,
};
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::ast::modules::{
    AstModuleRequest, AstRawStringComparer, ModuleRequestComparer, SourceTextModuleDescriptorEntry,
};
#[cfg(feature = "v8")]
use crate::src::ast::scopes::Scope;
#[cfg(feature = "v8")]
use crate::src::ast::variables::Variable;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::JSDispatchHandle;
#[cfg(feature = "v8")]
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListTraits};
#[cfg(feature = "v8")]
use crate::src::base::vector::{ConstVector, Vector};
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::JumpInfo;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::TurbofanCompilationJob;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::codegen::signature::FunctionSig;
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::TNode;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::common::code_memory_access::{JitAllocation, JitPage};
#[cfg(feature = "v8")]
use crate::src::common::message_template::MessageTemplate;
#[cfg(feature = "v8")]
use crate::src::compiler::{escape_analysis, schedule};
#[cfg(feature = "v8")]
use crate::src::compiler::access_info::PropertyAccessInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand, ParallelMove, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::move_optimizer::{MigrateMovesDummy, MoveKey};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{
    ChooseOneOfTwoPredecessorStatesDummy, ComputeStateFromManyPredecessorsVote, DelayedInsertionMapCompare, LiveRange,
    PhiMapValue, TopLevelLiveRange, TopLevelLiveRangeComparator, UnhandledLiveRangeOrdering, UsePosition,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::{
    Assessment, BlockAssessments, DelayedAssessments, FinalAssessment, OperandAsKeyLess, PendingAssessment,
};
#[cfg(feature = "v8")]
use crate::src::compiler::branch_elimination::BranchCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_graph_builder::BytecodeGraphBuilderEnvironment;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::{CodeAssemblerVariableImpl, ImplComparator};
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::CompilationDependency;
#[cfg(feature = "v8")]
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef};
#[cfg(feature = "v8")]
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
#[cfg(feature = "v8")]
use crate::src::compiler::js_inlining_heuristic::{CandidateCompare, JSInliningHeuristicCandidate};
#[cfg(feature = "v8")]
use crate::src::compiler::load_elimination::LoadEliminationFieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::loop_variable_optimizer::InductionVariable;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::node_observer::NodeObservation;
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::PersistentMap;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducer, GraphEmitter, ReducerBase, ScopedVar, StackBottom, Var,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::branch_elimination_reducer::KnownCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, Float64, OpIndex, V, Word32, Word64};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    KeyData, LateLoadEliminationReducer, MapMaskAndOr, OffsetListTraits,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMapEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_finder::BlockCmp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{Operation, Simd128ShuffleOp, StoreOp, VariableData};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    Key, MaybeSnapshot, NoKeyData, SnapshotTableEntry, SnapshotTableKey, SnapshotTableKeyOpIndex,
    SnapshotTableKeyStoreObservability, SnapshotTableSnapshot, SnapshotTableSnapshotData,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::ElidedStringPart;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::turbolev_graph_builder::GeneratorSplitEdge;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{PackNode, StoreInfoCompare, StoreLoadInfo};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::DemandedBytes;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_load_elimination::FieldOrElementValue;
#[cfg(feature = "v8")]
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::TupleValueNode;
#[cfg(feature = "v8")]
use crate::src::copies::lib::utility::{
    __exchange_u32, __try_key_extraction_i32_pair_move, __try_key_extraction_impl_accessor_pair,
    __try_key_extraction_impl_address_region, __try_key_extraction_impl_address_region_move,
    __try_key_extraction_impl_ast_module_request, __try_key_extraction_impl_ast_raw_string,
    __try_key_extraction_impl_ast_raw_string_2, __try_key_extraction_impl_basic_block,
    __try_key_extraction_impl_basic_block_move, __try_key_extraction_impl_binary_operation_source_ranges,
    __try_key_extraction_impl_block, __try_key_extraction_impl_block_source_ranges, __try_key_extraction_impl_builtin,
    __try_key_extraction_impl_case_clause_source_ranges, __try_key_extraction_impl_code_assembler_variable_impl,
    __try_key_extraction_impl_conditional_chain_source_ranges, __try_key_extraction_impl_conditional_source_ranges,
    __try_key_extraction_impl_elements_kind_elements_kind, __try_key_extraction_impl_elements_kind_move,
    __try_key_extraction_impl_elements_kind_void, __try_key_extraction_impl_expression_source_ranges,
    __try_key_extraction_impl_function_literal_source_ranges, __try_key_extraction_impl_heap_object_header,
    __try_key_extraction_impl_heap_object_header_move, __try_key_extraction_impl_i32_2,
    __try_key_extraction_impl_i32_3, __try_key_extraction_impl_i32_4, __try_key_extraction_impl_i32_priority_tag,
    __try_key_extraction_impl_i32_ref, __try_key_extraction_impl_i32_u32, __try_key_extraction_impl_i32_usize,
    __try_key_extraction_impl_if_statement_source_ranges,
    __try_key_extraction_impl_inlined_allocation_inlined_allocation, __try_key_extraction_impl_inlined_allocation_void,
    __try_key_extraction_impl_instruction_operand_instruction_operand,
    __try_key_extraction_impl_instruction_operand_move, __try_key_extraction_impl_instruction_operand_move_2,
    __try_key_extraction_impl_instruction_operand_move_3, __try_key_extraction_impl_instruction_operand_move_4,
    __try_key_extraction_impl_instruction_operand_pair, __try_key_extraction_impl_instruction_operand_void,
    __try_key_extraction_impl_isize, __try_key_extraction_impl_isolate, __try_key_extraction_impl_isolate_move,
    __try_key_extraction_impl_isolate_move_2, __try_key_extraction_impl_iteration_statement_source_ranges,
    __try_key_extraction_impl_js_inlining_heuristic_candidate, __try_key_extraction_impl_js_prototype,
    __try_key_extraction_impl_jump_statement_source_ranges, __try_key_extraction_impl_map_ref,
    __try_key_extraction_impl_memory_chunk, __try_key_extraction_impl_move_key, __try_key_extraction_impl_move_key_2,
    __try_key_extraction_impl_nary_operation_source_ranges, __try_key_extraction_impl_native_module,
    __try_key_extraction_impl_node_move, __try_key_extraction_impl_node_move_2, __try_key_extraction_impl_node_move_3,
    __try_key_extraction_impl_node_ref, __try_key_extraction_impl_node_ref_2, __try_key_extraction_impl_op_index_move,
    __try_key_extraction_impl_op_index_move_2, __try_key_extraction_impl_page_memory_region,
    __try_key_extraction_impl_parallel_move, __try_key_extraction_impl_piecewise_construct_t_basic_block,
    __try_key_extraction_impl_piecewise_construct_t_code_assembler_variable_impl,
    __try_key_extraction_impl_piecewise_construct_t_code_assembler_variable_impl_2,
    __try_key_extraction_impl_piecewise_construct_t_f64, __try_key_extraction_impl_piecewise_construct_t_i32_move,
    __try_key_extraction_impl_piecewise_construct_t_i32_move_2,
    __try_key_extraction_impl_piecewise_construct_t_i32_move_3,
    __try_key_extraction_impl_piecewise_construct_t_i32_pair_f64,
    __try_key_extraction_impl_piecewise_construct_t_i32_pair_tuple,
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_i32,
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple,
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_2,
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_3,
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_4,
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_5,
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_6,
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_7,
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_8,
    __try_key_extraction_impl_piecewise_construct_t_inlined_allocation,
    __try_key_extraction_impl_piecewise_construct_t_instruction_operand,
    __try_key_extraction_impl_piecewise_construct_t_isolate_2, __try_key_extraction_impl_piecewise_construct_t_label,
    __try_key_extraction_impl_piecewise_construct_t_node, __try_key_extraction_impl_piecewise_construct_t_node_2,
    __try_key_extraction_impl_piecewise_construct_t_op_index,
    __try_key_extraction_impl_piecewise_construct_t_op_index_2,
    __try_key_extraction_impl_piecewise_construct_t_op_index_3,
    __try_key_extraction_impl_piecewise_construct_t_rpo_number_move,
    __try_key_extraction_impl_piecewise_construct_t_rpo_number_tuple,
    __try_key_extraction_impl_piecewise_construct_t_rpo_number_tuple_2,
    __try_key_extraction_impl_piecewise_construct_t_smi, __try_key_extraction_impl_piecewise_construct_t_string16,
    __try_key_extraction_impl_piecewise_construct_t_string16_2,
    __try_key_extraction_impl_piecewise_construct_t_string_3, __try_key_extraction_impl_piecewise_construct_t_string_4,
    __try_key_extraction_impl_piecewise_construct_t_string_5,
    __try_key_extraction_impl_piecewise_construct_t_top_level_live_range,
    __try_key_extraction_impl_piecewise_construct_t_u32_move,
    __try_key_extraction_impl_piecewise_construct_t_u32_move_2,
    __try_key_extraction_impl_piecewise_construct_t_u32_move_3,
    __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple,
    __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple_2,
    __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple_3,
    __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple_4,
    __try_key_extraction_impl_piecewise_construct_t_u32_tuple_usize,
    __try_key_extraction_impl_piecewise_construct_t_usize, __try_key_extraction_impl_piecewise_construct_t_usize_move,
    __try_key_extraction_impl_piecewise_construct_t_usize_tuple, __try_key_extraction_impl_priority_tag,
    __try_key_extraction_impl_property_key_move, __try_key_extraction_impl_property_key_property_key,
    __try_key_extraction_impl_property_key_void, __try_key_extraction_impl_rpo_number,
    __try_key_extraction_impl_rpo_number_move, __try_key_extraction_impl_segmented_table_segment,
    __try_key_extraction_impl_segmented_table_segment_2, __try_key_extraction_impl_segmented_table_segment_3,
    __try_key_extraction_impl_segmented_table_segment_4, __try_key_extraction_impl_shared_function_info,
    __try_key_extraction_impl_slot_kind, __try_key_extraction_impl_source_text_module,
    __try_key_extraction_impl_store_op, __try_key_extraction_impl_string16, __try_key_extraction_impl_string_2,
    __try_key_extraction_impl_string_3, __try_key_extraction_impl_string_5, __try_key_extraction_impl_string_6,
    __try_key_extraction_impl_string_7, __try_key_extraction_impl_string_8, __try_key_extraction_impl_string_9,
    __try_key_extraction_impl_string_view, __try_key_extraction_impl_suspend_source_ranges,
    __try_key_extraction_impl_switch_statement_source_ranges, __try_key_extraction_impl_throw_source_ranges,
    __try_key_extraction_impl_top_level_live_range, __try_key_extraction_impl_top_level_live_range_2,
    __try_key_extraction_impl_top_level_live_range_3, __try_key_extraction_impl_try_catch_statement_source_ranges,
    __try_key_extraction_impl_try_finally_statement_source_ranges, __try_key_extraction_impl_u32_pair,
    __try_key_extraction_impl_u32_pair_2, __try_key_extraction_impl_u32_pair_3, __try_key_extraction_impl_u32_pair_4,
    __try_key_extraction_impl_u32_vector, __try_key_extraction_impl_usize_move, __try_key_extraction_impl_usize_move_2,
    __try_key_extraction_impl_usize_move_3, __try_key_extraction_impl_usize_ref, __try_key_extraction_impl_value_node,
    __try_key_extraction_impl_value_node_move, __try_key_extraction_impl_value_node_tuple_value_node,
    __try_key_extraction_impl_value_node_tuple_void, __try_key_extraction_impl_value_node_value_node,
    __try_key_extraction_impl_value_node_void, __try_key_extraction_impl_variable, __try_key_extraction_impl_void_2,
    __try_key_extraction_impl_void_move, __try_key_extraction_impl_wasm_code,
    __try_key_extraction_impl_weak_callback_item, __try_key_extraction_impl_with_arg2_allocated_operand,
    __try_key_extraction_impl_with_arg2_allocation_node, __try_key_extraction_impl_with_arg2_bool,
    __try_key_extraction_impl_with_arg2_branch_condition, __try_key_extraction_impl_with_arg2_branch_condition_ref,
    __try_key_extraction_impl_with_arg2_choose_one_of_two_predecessor_states_dummy,
    __try_key_extraction_impl_with_arg2_compilation_priority, __try_key_extraction_impl_with_arg2_field_info,
    __try_key_extraction_impl_with_arg2_field_info_ref, __try_key_extraction_impl_with_arg2_field_or_element_value,
    __try_key_extraction_impl_with_arg2_field_or_element_value_ref,
    __try_key_extraction_impl_with_arg2_float64_constant,
    __try_key_extraction_impl_with_arg2_heap_constant_heap_object_ref,
    __try_key_extraction_impl_with_arg2_heap_constant_usize,
    __try_key_extraction_impl_with_arg2_holey_float64_constant, __try_key_extraction_impl_with_arg2_i32_move_key,
    __try_key_extraction_impl_with_arg2_i32_ref_i32, __try_key_extraction_impl_with_arg2_i32_ref_top_level_live_range,
    __try_key_extraction_impl_with_arg2_i32_top_level_live_range, __try_key_extraction_impl_with_arg2_i32_u8,
    __try_key_extraction_impl_with_arg2_inlining_tree, __try_key_extraction_impl_with_arg2_int32_constant,
    __try_key_extraction_impl_with_arg2_int_ptr_constant, __try_key_extraction_impl_with_arg2_jit_allocation,
    __try_key_extraction_impl_with_arg2_jit_allocation_ref, __try_key_extraction_impl_with_arg2_location,
    __try_key_extraction_impl_with_arg2_migrate_moves_dummy, __try_key_extraction_impl_with_arg2_mutrtcvoid,
    __try_key_extraction_impl_with_arg2_native_module, __try_key_extraction_impl_with_arg2_node,
    __try_key_extraction_impl_with_arg2_node_persistent_map_i32,
    __try_key_extraction_impl_with_arg2_node_persistent_map_node,
    __try_key_extraction_impl_with_arg2_node_persistent_map_ref_i32,
    __try_key_extraction_impl_with_arg2_node_persistent_map_ref_node,
    __try_key_extraction_impl_with_arg2_node_persistent_map_ref_u32,
    __try_key_extraction_impl_with_arg2_node_persistent_map_u32, __try_key_extraction_impl_with_arg2_node_ref,
    __try_key_extraction_impl_with_arg2_node_use, __try_key_extraction_impl_with_arg2_node_with_type,
    __try_key_extraction_impl_with_arg2_node_with_type_ref, __try_key_extraction_impl_with_arg2_nullopt_t,
    __try_key_extraction_impl_with_arg2_osr_scope_state, __try_key_extraction_impl_with_arg2_protocol_promise_handler,
    __try_key_extraction_impl_with_arg2_range, __try_key_extraction_impl_with_arg2_root_constant,
    __try_key_extraction_impl_with_arg2_smi_constant,
    __try_key_extraction_impl_with_arg2_source_text_module_descriptor_entry,
    __try_key_extraction_impl_with_arg2_source_text_module_descriptor_entry_ref,
    __try_key_extraction_impl_with_arg2_tagged_index_constant, __try_key_extraction_impl_with_arg2_trusted_constant,
    __try_key_extraction_impl_with_arg2_u32_smi, __try_key_extraction_impl_with_arg2_u32_u32,
    __try_key_extraction_impl_with_arg2_uint32_constant, __try_key_extraction_impl_with_arg2_wasm_code_ptr,
    __try_key_extraction_impl_with_arg2_wasm_code_unique_ptr, __try_key_extraction_impl_with_arg2_zone,
    __try_key_extraction_impl_with_arg2_zone_ref, __try_key_extraction_impl_zone, __try_key_extraction_isize,
    __try_key_extraction_property_access_target, __try_key_extraction_stack_entry_wrapper_cache_key,
    __try_key_extraction_string16, __try_key_extraction_value_node, cmp_i32, eq_i32, eq_isize_i8,
    eq_node_const_field_info, eq_node_const_map_ref, eq_op_index, eq_shared_function_info,
};
#[cfg(feature = "v8")]
use crate::src::diagnostics::compilation_statistics::{OrderedStats, PhaseStats};
#[cfg(feature = "v8")]
use crate::src::execution::futex_emulation::HeadAndTail;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::flags::flags_impl;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked, Handle};
#[cfg(feature = "v8")]
use crate::src::heap::base_page;
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationObserver;
#[cfg(feature = "v8")]
use crate::src::heap::base::stack::StackSegment;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::marking_worklists::WeakCallbackItem;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSetStruct;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::sweeper::SweepingState;
#[cfg(feature = "v8")]
use crate::src::heap::memory_chunk::{HashMemoryChunk_2, MemoryChunk};
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::heap::parallel_work_item::ParallelWorkItem;
#[cfg(feature = "v8")]
use crate::src::heap::scavenger::PinnedObjectEntry;
#[cfg(feature = "v8")]
use crate::src::heap::slot_set::TypedSlots;
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::ProtocolPromiseHandler;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::{HashString16, String16};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_console_message::{
    V8ConsoleMessage, V8ConsoleMessageStorage, V8ConsoleMessageStoragePerContextData,
};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::{BreakpointInfo, DisassemblyCollectorImpl};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_generator::SlotKind;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::{
    DefaultForegroundTaskRunner, DefaultForegroundTaskRunnerNestability,
};
#[cfg(feature = "v8")]
use crate::src::libsampler::sampler::Sampler;
#[cfg(feature = "v8")]
use crate::src::logging::log::EnumerateCompiledFunctionsClosure;
#[cfg(feature = "v8")]
use crate::src::logging::metrics::DelayedEventBase;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::GapMoveTargets;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevSubGraphBuilder, OsrScopeState};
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
    ConstructWithSpread, ConvertHoleToUndefined, ConvertReceiver, CreateArrayLiteral, CreateClosure,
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
use crate::src::maglev::maglev_kna_map::{KnaMap, KnaMapIterator};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_post_hoc_optimizations_processors::BoundsCheckInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessorNodeUse;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range_analysis::LessEqualConstraint;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::SubgraphBaseVariable;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
#[cfg(feature = "v8")]
use crate::src::objects::abstract_code::AbstractCode;
#[cfg(feature = "v8")]
use crate::src::objects::backing_store::BackingStore;
#[cfg(feature = "v8")]
use crate::src::objects::bigint::BigInt;
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::objects::hash_table::EphemeronHashTable;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::js_generator::JSGeneratorObject;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::module::{InState2, ModuleStatus};
#[cfg(feature = "v8")]
use crate::src::objects::objects::{Object, ObjectHasher};
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Boolean;
#[cfg(feature = "v8")]
use crate::src::objects::script::Script;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::{AsyncEvaluationOrdinalCompare, SourceTextModule};
#[cfg(feature = "v8")]
use crate::src::objects::string::{InternalizedString, String};
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
#[cfg(feature = "v8")]
use crate::src::objects::tagged_impl::TaggedImpl;
#[cfg(feature = "v8")]
use crate::src::objects::union::{JSAny, JSPrototype, MaybeObject, Number};
#[cfg(feature = "v8")]
use crate::src::parsing::import_attributes::ImportAttributesKeyComparer;
#[cfg(feature = "v8")]
use crate::src::parsing::scanner::ScannerLocation;
#[cfg(feature = "v8")]
use crate::src::profiler::allocation_tracker::{AllocationTrackerScriptData, RangeStack};
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::{HeapSnapshot, NativeContextTagInfo};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, CodeEntryMapInfo, CpuProfile, ProfileNode, ProfileNodeEquals, ProfileNodeHasher,
};
#[cfg(feature = "v8")]
use crate::src::profiler::sampling_heap_profiler::{AllocationNode, SamplingHeapProfilerSample};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Capture, CharacterClassStringLess, Tree};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecode_peephole::BytecodeSequenceNode;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecodes::Bytecode;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_flags::Flag;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_parser::CaptureNameLess;
#[cfg(feature = "v8")]
use crate::src::roots::roots::RootIndex;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_test_wasm::WasmCompileControls;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::{FreelistHead, SegmentedTableSegment};
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::MovableLabel;
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::{CanonicalGroup, CanonicalSingletonGroup};
#[cfg(feature = "v8")]
use crate::src::wasm::compilation_environment::CompilationEventCallback;
#[cfg(feature = "v8")]
use crate::src::wasm::decoder::{FullValidationTag, NoValidationTag};
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::DecodedLocalEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::InliningTree;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::AsyncCompileJob;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{NativeModule, UnpublishedWasmCode, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::DebugSideTable;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_deopt_data::LiftoffFrameDescriptionForDeopt;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::{IsolateInfo, LogCodesTask, NativeModuleCacheKey, NativeModuleInfo, WeakScriptHandle};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, ImportWrapperCacheKeyHash};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{CompilationPriority, NameMap, WasmModuleSignatureStorage, WireBytesRef};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::WasmFuncRef;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::DeserializationUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
#[cfg(feature = "v8")]
use crate::src::wasm::well_known_imports::WellKnownImport;
#[cfg(feature = "v8")]
use crate::src::zone::zone::{Zone, ZoneObject};
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{NodeVector, SmallZoneVector, ZoneMap, ZoneVector};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyTypedSlots;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeTypedSlots;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::dispatch::{DomainDispatcher, WeakPtr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::hash_table::{
    HashNodeBoolString, HashNodeI32String, HashNodeStringBasicStringUsize, HashTableEmplaceUniqueClosureAllocator,
    HashTableEmplaceUniqueClosureStringHashValueTypeI8, HashTableEmplaceUniqueClosureStringHashValueTypeStringConst,
    HashTableEmplaceUniqueClosureTupleTuple, HashTableEmplaceUniqueClosureUsizeHashValueTypeString,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::map::MapU32I32Allocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{ConstructWithHash, ConstructWithHashExpression, ConstructWithNaFn, ConstructWithNaString};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::HashStringView;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tree::{
    ConstructNodeI32, Deref, FindEqual, GetDeleter, Greater_3, Less_3, NewWithValue, Release, TreeEmplaceUniqueClosure,
    TreeEmplaceUniqueClosure_2, TreeEmplaceUniqueClosure_3, TreeEmplaceUniqueClosure_4, TreeIteratorBool,
    TreeNodeBoolUsizePair, __tree_node_destructor,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{TupleList, get_mut_0_5, get_mut_1_5};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::unordered_map::{UnorderedMapEqualI8CharTraitsBool, UnorderedMapHasherI8CharTraitsBool};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::VectorConstructTransaction;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::bounded_page_allocator::BoundedPageAllocator;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::VariableAllocationInfo;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::EqWithValueU32;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::{v8_isolate, v8_object};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_function::Function;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate::UseCounterFeature;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_script::{CachedData, Module, ScriptType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_template::ObjectTemplate;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::bit_reference::__bit_iterator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    CopyConstructorElementOfImplCorpusType, TraitsElementOfImplCorpusType, UnionElementOfImplCorpusTypeI32,
    UnionElementOfImplCorpusTypeU32, UnionFlag, UnionGenericKind, UnionI8, __traits, variant, variant_2, variant_3,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias::ByteSize;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, Constant, ConstantOperand};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::code_assembler::CodeAssemblerCheckedNode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::vector::VectorBool;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::maglev::maglev_graph::Graph;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::maglev::maglev_kna_map::KnaMap_2;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::regexp_nodes;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::allocation::VirtualMemory;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::{CanonicalTypeIndex, GenericKind};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator<_LHS> {
    pub _empty: u8,
    pub _of: PhantomData<_LHS>,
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

impl CallWithLhs<u16, u16> for __default_three_way_comparator<u16> {
    #[inline(always)]
    unsafe fn call(__lhs: u16, __rhs: u16) -> i32 { __default_three_way_comparator::<u16>::call(__lhs, __rhs) }
}

#[cfg(feature = "v8")]
rt::forward!(__default_three_way_comparator<f64> as CallWithLhs<f64, f64>: call(__lhs: f64, __rhs: f64) -> i32 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(__default_three_way_comparator<f32> as CallWithLhs<f32, f32>: call(__lhs: f32, __rhs: f32) -> i32 = Self::call);
#[cfg(feature = "v8")]
rt::forward!(__default_three_way_comparator<i32> as CallWithLhs<i32, i32>: call(__lhs: i32, __rhs: i32) -> i32 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(__default_three_way_comparator<i64> as CallWithLhs<i64, i64>: call(__lhs: i64, __rhs: i64) -> i32 = Self::call);
#[cfg(feature = "v8")]
rt::forward!(__default_three_way_comparator<isize> as CallWithLhs<isize, isize>: call(__lhs: isize, __rhs: isize) -> i32 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(__default_three_way_comparator<i16> as CallWithLhs<i16, i16>: call(__lhs: i16, __rhs: i16) -> i32 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(__default_three_way_comparator<i8> as CallWithLhs<i8, i8>: call(__lhs: i8, __rhs: i8) -> i32 = Self::call);
#[cfg(feature = "v8")]
rt::forward!(__default_three_way_comparator<u8> as CallWithLhs<u8, u8>: call(__lhs: u8, __rhs: u8) -> i32 = Self::call);
#[cfg(feature = "v8")]
rt::forward!(__default_three_way_comparator<u32> as CallWithLhs<u32, u32>: call(__lhs: u32, __rhs: u32) -> i32 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(__default_three_way_comparator<u64> as CallWithLhs<u64, u64>: call(__lhs: u64, __rhs: u64) -> i32 = Self::call);
#[cfg(feature = "v8")]
rt::forward!(__default_three_way_comparator<usize> as CallWithLhs<usize, usize>: call(__lhs: usize, __rhs: usize) -> i32 = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_2<_LHS, _RHS> {
    pub _empty: u8,
    pub _of: PhantomData<(_LHS, _RHS)>,
}

#[cfg(feature = "v8")]
pub type DefaultThreeWayComparatorI32 = __default_three_way_comparator_2<pair<i32, String16>, pair<i32, String16>>;

pub type DefaultThreeWayComparatorIsize = __default_three_way_comparator_2<pair<isize, isize>, pair<isize, isize>>;

#[cfg(feature = "shell")]
pub type DefaultThreeWayComparatorStringModuleType =
    __default_three_way_comparator_2<pair<string, ModuleType>, pair<string, ModuleType>>;

#[cfg(feature = "shell")]
pub type DefaultThreeWayComparatorStringScriptType =
    __default_three_way_comparator_2<pair<string, ScriptType>, pair<string, ScriptType>>;

pub type DefaultThreeWayComparatorUsize = __default_three_way_comparator_2<pair<usize, usize>, pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type DefaultThreeWayComparatorNode =
    __default_three_way_comparator_2<pair<*mut Node, usize>, pair<*mut Node, usize>>;

#[cfg(feature = "torque_base")]
pub type DefaultThreeWayComparatorTorqueMacro =
    __default_three_way_comparator_2<pair<*mut TorqueMacro, SourceId>, pair<*mut TorqueMacro, SourceId>>;

#[cfg(feature = "v8")]
pub type DefaultThreeWayComparatorSlotKind =
    __default_three_way_comparator_2<tuple<SlotKind, i32, *const rt::c_void>, tuple<SlotKind, i32, *const rt::c_void>>;

pub type DefaultThreeWayComparatorU16 =
    __default_three_way_comparator_2<vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>;

impl<const N: usize> __default_three_way_comparator_2<[i8; N], string> {
    #[inline]
    pub unsafe fn call_i8(__lhs: *const [i8; N], __rhs: *const string) -> i32 {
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
    pub unsafe fn call(__lhs: *const [i8; N], __rhs: *const string) -> i32 {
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

impl __default_three_way_comparator_2<string, string> {
    #[inline]
    pub unsafe fn call(__lhs: *const string, __rhs: *const string) -> i32 {
        let res = crate::lib::string::cmp(__lhs, __rhs);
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
        T: CmpWithValue<U, V, W>,
        U: Lt + Gt,
    {
        let res = <T as CmpWithValue<U, V, W>>::cmp(__lhs, __rhs);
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
        T: Cmp<U, V>,
    {
        let res = <T as Cmp<U, V>>::cmp(__lhs, __rhs);
        if lt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_2<string_view, string> {
    #[inline]
    pub unsafe fn call(__lhs: string_view, __rhs: *const string) -> i32 {
        let res = crate::lib::string_view::cmp(__lhs, string::to_basic_string_view(__rhs));
        if lt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

pub trait Lt: Sized {
    unsafe fn lt(__v: Self, p2: CmpUnspecifiedParam) -> bool;
}

pub trait Gt: Sized {
    unsafe fn gt(__v: Self, p2: CmpUnspecifiedParam) -> bool;
}

pub trait Cmp<_Tp, _Up>: Sized {
    unsafe fn cmp(__x: Self, __y: Self) -> strong_ordering;
}

impl<const N: usize> CallWithLhs<*const [i8; N], *const string> for __default_three_way_comparator_2<[i8; N], string> {
    #[inline(always)]
    unsafe fn call(__lhs: *const [i8; N], __rhs: *const string) -> i32 {
        __default_three_way_comparator_2::<[i8; N], string>::call(__lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__default_three_way_comparator_2<*const i8, string> as CallWithLhs<*const i8, *const string>: call(__lhs: *const i8, __rhs: *const string) -> i32 = Self::call);

impl CallWithLhs<*const string, *const string> for __default_three_way_comparator_2<string, string> {
    #[inline(always)]
    unsafe fn call(__lhs: *const string, __rhs: *const string) -> i32 {
        __default_three_way_comparator_2::<string, string>::call(__lhs, __rhs)
    }
}

impl CallWithLhs<string_view, *const string> for __default_three_way_comparator_2<string_view, string> {
    #[inline(always)]
    unsafe fn call(__lhs: string_view, __rhs: *const string) -> i32 {
        __default_three_way_comparator_2::<string_view, string>::call(__lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(DefaultThreeWayComparatorSlotKind as CallWithLhs<*const tuple<SlotKind, i32, *const rt::c_void>, *const tuple<SlotKind, i32, *const rt::c_void>>: call(__lhs: *const tuple<SlotKind, i32, *const rt::c_void>, __rhs: *const tuple<SlotKind, i32, *const rt::c_void>) -> i32 = Self::call);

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions<_Rollback> {
    pub __rollback: _Rollback,
    pub __completed: bool,
}

pub type ExceptionGuardExceptionsInitWithSizeClosure =
    __exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, __wrap_iter<*mut i8>>>;

#[cfg(feature = "torque_base")]
pub type ExceptionGuardExceptionsDestroyVector =
    __exception_guard_exceptions<vector_destroy_vector<*const Type, allocator<*const Type>, TypeVector>>;

#[cfg(feature = "torque_base")]
pub type ExceptionGuardExceptionsDestroyVector_2 = __exception_guard_exceptions<
    vector_destroy_vector<GenericParameter, allocator<GenericParameter>, GenericParameters>,
>;

#[cfg(feature = "torque_base")]
pub type ExceptionGuardExceptionsDestroyVector_3 =
    __exception_guard_exceptions<vector_destroy_vector<*mut Identifier, allocator<*mut Identifier>, NameVector>>;

#[cfg(feature = "torque_base")]
pub type ExceptionGuardExceptionsDestroyVector_4 = __exception_guard_exceptions<
    vector_destroy_vector<LabelDeclaration, allocator<LabelDeclaration>, LabelDeclarationVector>,
>;

impl<_Rollback: Copy> __exception_guard_exceptions<_Rollback> {
    #[inline]
    pub unsafe fn new(__rollback: _Rollback) -> Self { Self { __rollback, __completed: false } }

    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed = true; }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Rollback: Call,
    {
        if !(*this).__completed {
            <_Rollback as Call>::call(&raw const (*this).__rollback);
        }
    }
}

impl<T: Copy>
    __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<pair<string, T>>, *mut pair<string, T>>>
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if !(*this).__completed {
            AllocatorDestroyRangeReverse::<allocator<pair<string, T>>, *mut pair<string, T>>::call_2(
                &raw const (*this).__rollback,
            );
        }
    }
}

impl<T: Copy> __exception_guard_exceptions<vector_destroy_vector<T, allocator<T>, vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        if !(*this).__completed {
            vector_destroy_vector::<T, allocator<T>, vector<T, allocator<T>>>::call(&raw mut (*this).__rollback);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if !(*this).__completed {
            vector_destroy_vector::<T, allocator<T>, vector<T, allocator<T>>>::call_2(&raw mut (*this).__rollback);
        }
    }
}

impl rt::Destroy for __exception_guard_exceptions<InitWithSentinelClosure<istreambuf_iterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<InitWithSentinelClosure<istreambuf_iterator>>) {
        __exception_guard_exceptions::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<InitWithSizeClosureI8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<InitWithSizeClosureI8>) {
        __exception_guard_exceptions::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, *mut i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, *mut i8>>) {
        __exception_guard_exceptions::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, *const i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, *const i8>>) {
        __exception_guard_exceptions::destroy(this)
    }
}

impl rt::Destroy for ExceptionGuardExceptionsInitWithSizeClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExceptionGuardExceptionsInitWithSizeClosure) {
        ExceptionGuardExceptionsInitWithSizeClosure::destroy(this)
    }
}

impl<_Rollback: Copy> NewCopyConstructClosure<_Rollback> for __exception_guard_exceptions<_Rollback> {
    #[inline(always)]
    unsafe fn new(__rollback: _Rollback) -> Self { __exception_guard_exceptions::<_Rollback>::new(__rollback) }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions<_Rollback> {
    pub __completed: bool,
    pub _of: PhantomData<_Rollback>,
}

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedValueConstructNClosure = __exception_guard_noexceptions<
    UninitializedValueConstructNClosure<
        LayeredHashMapEntry<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedValueConstructNClosure_2 = __exception_guard_noexceptions<
    UninitializedValueConstructNClosure<
        LayeredHashMapEntry<
            KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedValueConstructNClosure_3 = __exception_guard_noexceptions<
    UninitializedValueConstructNClosure<ThreadedListBase<LessEqualConstraint, ThreadedListTraits<LessEqualConstraint>>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Map>, *mut V<Map>>>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_2 = __exception_guard_noexceptions<
    UninitializedMoveClosure<DirectHandleUnchecked<HeapNumber>, *mut DirectHandleUnchecked<HeapNumber>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_3 = __exception_guard_noexceptions<
    UninitializedMoveClosure<DecodedLocalEntry<FullValidationTag>, *mut DecodedLocalEntry<FullValidationTag>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_4 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Any>, *mut V<Any>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_5 =
    __exception_guard_noexceptions<UninitializedMoveClosure<Handle<Object>, *mut Handle<Object>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_6 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Boolean>, *mut V<Boolean>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_7 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Word32>, *mut V<Word32>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_8 = __exception_guard_noexceptions<
    UninitializedMoveClosure<DirectHandleUnchecked<JSAny>, *mut DirectHandleUnchecked<JSAny>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_9 = __exception_guard_noexceptions<
    UninitializedMoveClosure<DirectHandleUnchecked<Object>, *mut DirectHandleUnchecked<Object>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_10 = __exception_guard_noexceptions<
    UninitializedMoveClosure<DecodedLocalEntry<NoValidationTag>, *mut DecodedLocalEntry<NoValidationTag>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_11 =
    __exception_guard_noexceptions<UninitializedMoveClosure<Tagged<Map>, *mut Tagged<Map>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_12 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<HeapObject>, *mut V<HeapObject>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_13 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Number>, *mut V<Number>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_14 = __exception_guard_noexceptions<
    UninitializedMoveClosure<DirectHandleUnchecked<JSGeneratorObject>, *mut DirectHandleUnchecked<JSGeneratorObject>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_15 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<String>, *mut V<String>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_16 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Float64>, *mut V<Float64>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_17 =
    __exception_guard_noexceptions<UninitializedMoveClosure<ConstVector<u8>, *mut ConstVector<u8>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_18 = __exception_guard_noexceptions<
    UninitializedMoveClosure<SnapshotTableSnapshot<ValueType>, *mut SnapshotTableSnapshot<ValueType>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_19 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<WasmFuncRef>, *mut V<WasmFuncRef>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_20 = __exception_guard_noexceptions<
    UninitializedMoveClosure<DirectHandleUnchecked<Map>, *mut DirectHandleUnchecked<Map>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_21 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<InternalizedString>, *mut V<InternalizedString>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_22 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Word64>, *mut V<Word64>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_23 =
    __exception_guard_noexceptions<UninitializedMoveClosure<Handle<Map>, *mut Handle<Map>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_24 =
    __exception_guard_noexceptions<UninitializedMoveClosure<Tagged<String>, *mut Tagged<String>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_25 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<BigInt>, *mut V<BigInt>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_26 =
    __exception_guard_noexceptions<UninitializedMoveClosure<Tagged<String>, *const Tagged<String>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_27 = __exception_guard_noexceptions<
    UninitializedMoveClosure<DirectHandleUnchecked<String>, *mut DirectHandleUnchecked<String>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_28 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Smi>, *mut V<Smi>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_29 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Object>, *mut V<Object>>>;

pub type ExceptionGuardNoexceptionsInitWithSizeClosure =
    __exception_guard_noexceptions<InitWithSizeClosure<i8, CharTraitsI8, __wrap_iter<*const u8>>>;

pub type ExceptionGuardNoexceptionsInitWithSizeClosure_2 =
    __exception_guard_noexceptions<InitWithSizeClosure<i8, CharTraitsI8, __wrap_iter<*mut u8>>>;

pub type ExceptionGuardNoexceptionsInitWithSizeClosure_3 =
    __exception_guard_noexceptions<InitWithSizeClosure<i8, CharTraitsI8, __wrap_iter<*const i8>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsDestroyVector =
    __exception_guard_noexceptions<vector_destroy_vector<SweepingState, allocator<SweepingState>, SpaceStates>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsDestroyVector_2 = __exception_guard_noexceptions<
    vector_destroy_vector<CodeEntryAndPosition, allocator<CodeEntryAndPosition>, ProfileStackTrace>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsDestroyVector_3 = __exception_guard_noexceptions<
    vector_destroy_vector<PinnedObjectEntry, allocator<PinnedObjectEntry>, PinnedObjects>,
>;

impl<_Rollback: Copy> __exception_guard_noexceptions<_Rollback> {
    #[inline]
    pub unsafe fn new(p1: _Rollback) -> Self { Self { __completed: false, _of: PhantomData } }

    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed = true; }
}

impl<_Rollback: Copy> NewCopyConstructClosure<_Rollback> for __exception_guard_noexceptions<_Rollback> {
    #[inline(always)]
    unsafe fn new(p1: _Rollback) -> Self { __exception_guard_noexceptions::<_Rollback>::new(p1) }
}

pub trait NewCopyConstructClosure<_Rollback>: Sized {
    unsafe fn new(p1: _Rollback) -> Self;
}

#[inline]
pub unsafe fn __make_exception_guard<_Rollback: Copy, T: Copy>(ret: *mut T, __rollback: _Rollback)
where
    T: NewCopyConstructClosure<_Rollback>,
{
    *ret = <T as NewCopyConstructClosure<_Rollback>>::new(__rollback);
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self;
}

#[inline(always)]
pub unsafe fn __exchange_ptr<T: Copy>(__obj: *mut *mut T, __new_value: *mut *mut rt::c_void) -> *mut T {
    let old_value = *__obj;
    *__obj = ptr::null_mut();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ptr_2<T: Copy>(__obj: *mut *const T, __new_value: *mut *mut rt::c_void) -> *const T {
    let old_value = *__obj;
    *__obj = ptr::null();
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
    _T1: rt::Destroy + Ctor<*mut _T1, 0, (), (), (), (), (), (), (), (), (), ()> + AssignMove,
{
    <_T1 as Ctor<*mut _T1, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(ret, __obj);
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
    *ret = vector::new_move(__obj);
    let _old_value = rt::guard(ret);
    vector::assign_move(__obj, __new_value);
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

rt::forward!(*mut isize as Exchange<i32, isize, i32>: __exchange(__obj: Self, __new_value: i32) -> isize = __exchange_isize);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as Exchange<i32, u32, i32>: __exchange(__obj: Self, __new_value: i32) -> u32 = __exchange_u32);

impl Exchange<i32, usize, i32> for *mut usize {
    #[inline(always)]
    unsafe fn __exchange(__obj: Self, __new_value: i32) -> usize { __exchange_usize(__obj, __new_value) }
}

pub trait Exchange<T, _T1, _T2>: Sized {
    unsafe fn __exchange(__obj: Self, __new_value: T) -> _T1;
}

#[inline]
pub unsafe fn exchange<_T1: Copy, _T2: Copy, T: Copy>(__obj: *mut _T1, __new_value: T) -> _T1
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
    _T1: rt::Destroy + Ctor<*mut _T1, 0, (), (), (), (), (), (), (), (), (), ()> + AssignMove,
{
    __exchange_move(ret, __obj, __new_value);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn exchange_vector<T: Copy>(
    ret: *mut vector<T, allocator<T>>,
    __obj: *mut vector<T, allocator<T>>,
    __new_value: *mut vector<T, allocator<T>>,
) where
    vector<T, allocator<T>>: rt::Destroy,
{
    __exchange_vector(ret, __obj, __new_value);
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
    pub _of: PhantomData<_Tp>,
}

#[cfg(feature = "unittests")]
pub type InPlaceTypeTCopyableAnyTuple = in_place_type_t<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTElementOfImplCorpusTypeTupleCopyableAny =
    in_place_type_t<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>;

pub type InPlaceTypeTElementOfImplCorpusTypeTupleElementOfImplCorpusType =
    in_place_type_t<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTCopyableAnyList = in_place_type_t<TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type InPlaceTypeTI32 = in_place_type_t<TupleListList<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTString =
    in_place_type_t<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTElementOfImplCorpusTypeTupleVariant = in_place_type_t<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTTuple = in_place_type_t<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTVariant = in_place_type_t<TupleList<list<VariantVariant, allocator<VariantVariant>>>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTI8 = in_place_type_t<variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTElementOfImplCorpusTypeVariantI32 =
    in_place_type_t<variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTElementOfImplCorpusTypeVariantU32 =
    in_place_type_t<variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTFlag = in_place_type_t<variant_2<__traits<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTGenericKind = in_place_type_t<variant_2<__traits<GenericKind, u32>, UnionGenericKind>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_index_t<const IDX: usize> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integer_sequence_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integer_sequence_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integer_sequence {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_19<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_10<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_9<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_7<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_5<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_4<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_2<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_0<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_1 {
    pub _empty: u8,
}

#[inline]
pub unsafe fn __is_pointer_in_range<_Tp: Copy>(__begin: *const _Tp, __end: *const _Tp, __ptr: *const _Tp) -> bool {
    rt::check!(__is_valid_range(__begin, __end), __libcpp_verbose_abort(c"%s".as_ptr(), c"is_pointer_in_range.h:38: libc++ Hardening assertion std::__is_valid_range(__begin, __end) failed: [__begin, __end) is not a valid range\n".as_ptr()));
    !rt::zeroed!(LessVoid).call_2(__ptr, __begin) && rt::zeroed!(LessVoid).call_2(__ptr, __end)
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

impl<_Comparator: Copy, _LHS: Copy> __lazy_compare_result<_Comparator, _LHS> {
    #[inline]
    pub unsafe fn new(__comp: *const _Comparator, __lhs: *const _LHS, __rhs: *const _LHS) -> Self {
        Self { __comp, __lhs, __rhs }
    }

    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool
    where
        _Comparator: small_map::Call<_LHS, _LHS>,
    {
        let result =
            <_Comparator as small_map::Call<_LHS, _LHS>>::call(*(*this).__comp, *(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __less_3(this: *const Self) -> bool
    where
        _Comparator: CallWithValue<_LHS, _LHS>,
    {
        let result = <_Comparator as CallWithValue<_LHS, _LHS>>::call(*(*this).__comp, (*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __less_6(this: *const Self) -> bool
    where
        _Comparator: small_map::Call<_LHS, _LHS>,
    {
        let result: bool =
            <_Comparator as small_map::Call<_LHS, _LHS>>::call(*(*this).__comp, *(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool
    where
        _Comparator: small_map::Call<_LHS, _LHS>,
    {
        let result =
            <_Comparator as small_map::Call<_LHS, _LHS>>::call(*(*this).__comp, *(*this).__rhs, *(*this).__lhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_3(this: *const Self) -> bool
    where
        _Comparator: CallWithValue<_LHS, _LHS>,
    {
        let result = <_Comparator as CallWithValue<_LHS, _LHS>>::call(*(*this).__comp, (*this).__rhs, (*this).__lhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_6(this: *const Self) -> bool
    where
        _Comparator: small_map::Call<_LHS, _LHS>,
    {
        let result: bool =
            <_Comparator as small_map::Call<_LHS, _LHS>>::call(*(*this).__comp, *(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl<_Comparator: Copy, T: Copy> __lazy_compare_result<_Comparator, *mut T> {
    #[inline]
    pub unsafe fn __less_2(this: *const Self) -> bool
    where
        _Comparator: CallWithLhsAndLhs<T>,
    {
        let result = <_Comparator as CallWithLhsAndLhs<T>>::call(*(*this).__comp, *(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_2(this: *const Self) -> bool
    where
        _Comparator: CallWithLhsAndLhs<T>,
    {
        let result = <_Comparator as CallWithLhsAndLhs<T>>::call(*(*this).__comp, *(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl<_LHS: Copy> __lazy_compare_result<functional::LessVoid, _LHS> {
    #[inline]
    pub unsafe fn __less_4(this: *const Self) -> bool
    where
        functional::LessVoid: CallWithWrapperTypeInfo<_LHS, *const _LHS>,
    {
        let result = <functional::LessVoid as CallWithWrapperTypeInfo<_LHS, *const _LHS>>::call(
            *(*this).__comp,
            *(*this).__lhs,
            *(*this).__rhs,
        );
        result
    }

    #[inline]
    pub unsafe fn __less_5(this: *const Self) -> bool
    where
        functional::LessVoid: CallWithWrapperTypeInfo<_LHS, *const _LHS>,
    {
        let result: bool = <functional::LessVoid as CallWithWrapperTypeInfo<_LHS, *const _LHS>>::call(
            *(*this).__comp,
            *(*this).__lhs,
            *(*this).__rhs,
        );
        result
    }

    #[inline]
    pub unsafe fn __less_7(this: *const Self) -> bool
    where
        _LHS: functional::Lt,
    {
        let result = (*(*this).__comp).call_2((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __less_8(this: *const Self) -> bool
    where
        functional::LessVoid: CallWithWrapperTypeInfo<*const _LHS, *const _LHS>,
    {
        let result: bool = <functional::LessVoid as CallWithWrapperTypeInfo<*const _LHS, *const _LHS>>::call(
            *(*this).__comp,
            (*this).__lhs,
            (*this).__rhs,
        );
        result
    }

    #[inline]
    pub unsafe fn __greater_4(this: *const Self) -> bool
    where
        functional::LessVoid: CallWithWrapperTypeInfo<_LHS, *const _LHS>,
    {
        let result = <functional::LessVoid as CallWithWrapperTypeInfo<_LHS, *const _LHS>>::call(
            *(*this).__comp,
            *(*this).__rhs,
            *(*this).__lhs,
        );
        result
    }

    #[inline]
    pub unsafe fn __greater_5(this: *const Self) -> bool
    where
        functional::LessVoid: CallWithWrapperTypeInfo<_LHS, *const _LHS>,
    {
        let result: bool = <functional::LessVoid as CallWithWrapperTypeInfo<_LHS, *const _LHS>>::call(
            *(*this).__comp,
            *(*this).__rhs,
            *(*this).__lhs,
        );
        result
    }

    #[inline]
    pub unsafe fn __greater_7(this: *const Self) -> bool
    where
        _LHS: functional::Lt,
    {
        let result = (*(*this).__comp).call_2((*this).__rhs, (*this).__lhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_8(this: *const Self) -> bool
    where
        functional::LessVoid: CallWithWrapperTypeInfo<*const _LHS, *const _LHS>,
    {
        let result: bool = <functional::LessVoid as CallWithWrapperTypeInfo<*const _LHS, *const _LHS>>::call(
            *(*this).__comp,
            (*this).__rhs,
            (*this).__lhs,
        );
        result
    }
}

impl<_Comparator: Copy, T: Copy> __lazy_compare_result<_Comparator, *const T> {
    #[inline]
    pub unsafe fn __less_2(this: *const Self) -> bool
    where
        _Comparator: CallWithLhsAndLhsAstModuleRequest<T>,
    {
        let result =
            <_Comparator as CallWithLhsAndLhsAstModuleRequest<T>>::call((*this).__comp, *(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_2(this: *const Self) -> bool
    where
        _Comparator: CallWithLhsAndLhsAstModuleRequest<T>,
    {
        let result =
            <_Comparator as CallWithLhsAndLhsAstModuleRequest<T>>::call((*this).__comp, *(*this).__rhs, *(*this).__lhs);
        result
    }
}

pub trait CallWithLhsAndLhsAstModuleRequest<T>: Sized {
    unsafe fn call(this: *const Self, lhs: *const T, rhs: *const T) -> bool;
}

pub trait CallWithLhsAndLhs<T>: Sized {
    unsafe fn call(this: Self, lhs: *const T, rhs: *const T) -> bool;
}

pub trait CallWithWrapperTypeInfo<T, _T1>: Sized {
    unsafe fn call(this: functional::LessVoid, __t: T, __u: T) -> bool;
}

#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<TopLevelLiveRangeComparator, *mut TopLevelLiveRange> as Less: __less(this: *const Self) -> bool = Self::__less_2);
rt::forward!(__lazy_compare_result<AddressEndOrder, *mut RegionAllocatorRegion> as Less: __less(this: *const Self) -> bool = Self::__less_2);
rt::forward!(__lazy_compare_result<SizeAddressOrder, *mut RegionAllocatorRegion> as Less: __less(this: *const Self) -> bool = Self::__less_2);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<UnhandledLiveRangeOrdering, *mut LiveRange> as Less: __less(this: *const Self) -> bool = Self::__less_2);

#[cfg(feature = "v8")]
impl<T: Copy, const N: i32> Less for __lazy_compare_result<CaptureNameLess<T, N>, *mut Capture> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<CaptureNameLess<T, N>, *mut Capture>::__less_2(this)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<OldToNewRememberedSetStruct, WeakCallbackItem> as Less: __less(this: *const Self) -> bool = Self::__less);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<RuneRangeLess, RuneRange> as Less: __less(this: *const Self) -> bool = Self::__less);

impl<T: Copy> Less for __lazy_compare_result<less<*const T>, *const T>
where
    less<*const T>: small_map::Call<*const T, *const T>,
{
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool { __lazy_compare_result::<less<*const T>, *const T>::__less(this) }
}

impl<T: Copy> Less for __lazy_compare_result<less<*mut T>, *mut T> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool { __lazy_compare_result::<less<*mut T>, *mut T>::__less(this) }
}

#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<less<OpIndex>, OpIndex> as Less: __less(this: *const Self) -> bool = Self::__less);
rt::forward!(__lazy_compare_result<StartAddressLess, AddressRegion> as Less: __less(this: *const Self) -> bool = Self::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<DelayedInsertionMapCompare, pair<*mut ParallelMove, InstructionOperand>> as Less: __less(this: *const Self) -> bool = Self::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<BlockCmp, *const Block> as Less: __less(this: *const Self) -> bool = Self::__less);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<PositionTableEntryComparer, PositionTableEntry> as Less: __less(this: *const Self) -> bool = Self::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<CharacterClassStringLess, ConstVector<u32>> as Less: __less(this: *const Self) -> bool = Self::__less);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<LengthThenLex, string> as Less: __less(this: *const Self) -> bool = Self::__less_3);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<less<NativeModuleCacheKey>, NativeModuleCacheKey> as Less: __less(this: *const Self) -> bool = Self::__less_3);
#[cfg(feature = "testing")]
rt::forward!(__lazy_compare_result<ExpectationLess, Expectation> as Less: __less(this: *const Self) -> bool = Self::__less_3);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<CompareOperandModuloType, InstructionOperand> as Less: __less(this: *const Self) -> bool = Self::__less_3);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<OperandAsKeyLess, InstructionOperand> as Less: __less(this: *const Self) -> bool = Self::__less_3);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<StoreInfoCompare, StoreLoadInfo<StoreOp>> as Less: __less(this: *const Self) -> bool = Self::__less_3);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<less<SourceId>, SourceId> as Less_3: __less(this: *const Self) -> bool = Self::__less_6);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<TypeLess, *const Type> as Less_3: __less(this: *const Self) -> bool = Self::__less_6);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<functional::LessVoid, Option<unsafe fn(*mut *const i8) -> bool>> as Less_2: __less(this: *const Self) -> bool = Self::__less_5);

impl<T: Copy> Less_2 for __lazy_compare_result<functional::LessVoid, *const T> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, *const T>::__less_5(this)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<functional::LessVoid, SourceId> as Less_2: __less(this: *const Self) -> bool = Self::__less_5);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<functional::LessVoid, CppInclude> as Less_2: __less(this: *const Self) -> bool = Self::__less_8);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<functional::LessVoid, DefinitionLocation> as Less_2: __less(this: *const Self) -> bool = Self::__less_8);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<ImportAttributesKeyComparer, *const AstRawString> as Less: __less(this: *const Self) -> bool = Self::__less_2);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<AstRawStringComparer, *const AstRawString> as Less: __less(this: *const Self) -> bool = Self::__less_2);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<ModuleRequestComparer, *const AstModuleRequest> as Less: __less(this: *const Self) -> bool = Self::__less_2);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<AsyncEvaluationOrdinalCompare, Handle<SourceTextModule>> as Less: __less(this: *const Self) -> bool = Self::__less_async_evaluation_ordinal_compare);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<ImplComparator, *mut CodeAssemblerVariableImpl> as Less: __less(this: *const Self) -> bool = Self::__less_impl_comparator);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<CandidateCompare, JSInliningHeuristicCandidate> as Less: __less(this: *const Self) -> bool = Self::__less_candidate_compare);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<CompareUnconstrainedTypes, *mut InstanceTypeTree> as Less_3: __less(this: *const Self) -> bool = Self::__less_compare_unconstrained_types);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<TopLevelLiveRangeComparator, *mut TopLevelLiveRange> as Greater: __greater(this: *const Self) -> bool = Self::__greater_2);
rt::forward!(__lazy_compare_result<AddressEndOrder, *mut RegionAllocatorRegion> as Greater: __greater(this: *const Self) -> bool = Self::__greater_2);
rt::forward!(__lazy_compare_result<SizeAddressOrder, *mut RegionAllocatorRegion> as Greater: __greater(this: *const Self) -> bool = Self::__greater_2);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<UnhandledLiveRangeOrdering, *mut LiveRange> as Greater: __greater(this: *const Self) -> bool = Self::__greater_2);

#[cfg(feature = "v8")]
impl<T: Copy, const N: i32> Greater for __lazy_compare_result<CaptureNameLess<T, N>, *mut Capture> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<CaptureNameLess<T, N>, *mut Capture>::__greater_2(this)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<OldToNewRememberedSetStruct, WeakCallbackItem> as Greater: __greater(this: *const Self) -> bool = Self::__greater);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<RuneRangeLess, RuneRange> as Greater: __greater(this: *const Self) -> bool = Self::__greater);

impl<T: Copy> Greater for __lazy_compare_result<less<*const T>, *const T>
where
    less<*const T>: small_map::Call<*const T, *const T>,
{
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<less<*const T>, *const T>::__greater(this)
    }
}

impl<T: Copy> Greater for __lazy_compare_result<less<*mut T>, *mut T> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool { __lazy_compare_result::<less<*mut T>, *mut T>::__greater(this) }
}

#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<less<OpIndex>, OpIndex> as Greater: __greater(this: *const Self) -> bool = Self::__greater);
rt::forward!(__lazy_compare_result<StartAddressLess, AddressRegion> as Greater: __greater(this: *const Self) -> bool = Self::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<DelayedInsertionMapCompare, pair<*mut ParallelMove, InstructionOperand>> as Greater: __greater(this: *const Self) -> bool = Self::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<BlockCmp, *const Block> as Greater: __greater(this: *const Self) -> bool = Self::__greater);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<PositionTableEntryComparer, PositionTableEntry> as Greater: __greater(this: *const Self) -> bool = Self::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<CharacterClassStringLess, ConstVector<u32>> as Greater: __greater(this: *const Self) -> bool = Self::__greater);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<LengthThenLex, string> as Greater: __greater(this: *const Self) -> bool = Self::__greater_3);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<less<NativeModuleCacheKey>, NativeModuleCacheKey> as Greater: __greater(this: *const Self) -> bool = Self::__greater_3);
#[cfg(feature = "testing")]
rt::forward!(__lazy_compare_result<ExpectationLess, Expectation> as Greater: __greater(this: *const Self) -> bool = Self::__greater_3);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<CompareOperandModuloType, InstructionOperand> as Greater: __greater(this: *const Self) -> bool = Self::__greater_3);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<OperandAsKeyLess, InstructionOperand> as Greater: __greater(this: *const Self) -> bool = Self::__greater_3);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<StoreInfoCompare, StoreLoadInfo<StoreOp>> as Greater: __greater(this: *const Self) -> bool = Self::__greater_3);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<less<SourceId>, SourceId> as Greater_3: __greater(this: *const Self) -> bool = Self::__greater_6);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<TypeLess, *const Type> as Greater_3: __greater(this: *const Self) -> bool = Self::__greater_6);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<functional::LessVoid, Option<unsafe fn(*mut *const i8) -> bool>> as Greater_2: __greater(this: *const Self) -> bool = Self::__greater_5);

impl<T: Copy> Greater_2 for __lazy_compare_result<functional::LessVoid, *const T> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, *const T>::__greater_5(this)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<functional::LessVoid, SourceId> as Greater_2: __greater(this: *const Self) -> bool = Self::__greater_5);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<functional::LessVoid, CppInclude> as Greater_2: __greater(this: *const Self) -> bool = Self::__greater_8);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<functional::LessVoid, DefinitionLocation> as Greater_2: __greater(this: *const Self) -> bool = Self::__greater_8);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<ImportAttributesKeyComparer, *const AstRawString> as Greater: __greater(this: *const Self) -> bool = Self::__greater_2);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<AstRawStringComparer, *const AstRawString> as Greater: __greater(this: *const Self) -> bool = Self::__greater_2);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<ModuleRequestComparer, *const AstModuleRequest> as Greater: __greater(this: *const Self) -> bool = Self::__greater_2);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<AsyncEvaluationOrdinalCompare, Handle<SourceTextModule>> as Greater: __greater(this: *const Self) -> bool = Self::__greater_async_evaluation_ordinal_compare);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<ImplComparator, *mut CodeAssemblerVariableImpl> as Greater: __greater(this: *const Self) -> bool = Self::__greater_impl_comparator);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<CandidateCompare, JSInliningHeuristicCandidate> as Greater: __greater(this: *const Self) -> bool = Self::__greater_candidate_compare);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<CompareUnconstrainedTypes, *mut InstanceTypeTree> as Greater_3: __greater(this: *const Self) -> bool = Self::__greater_compare_unconstrained_types);

/// This class provides three way comparison between _LHS and _RHS as efficiently as possible. This can be specialized if
/// a comparator only compares part of the object, potentially allowing an efficient three way comparison between the
/// subobjects. The specialization should use the __lazy_synth_three_way_comparator for the subobjects to achieve this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_2<_Comparator, _LHS> {
    pub __comp: *const _Comparator,
    pub _of: PhantomData<_LHS>,
}

impl<_Comparator: Copy, _LHS: Copy> __lazy_synth_three_way_comparator_2<_Comparator, _LHS> {
    #[inline]
    pub unsafe fn new(__comp: *const _Comparator) -> Self { Self { __comp, _of: PhantomData } }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const _LHS,
        __rhs: *const _LHS,
    ) -> __lazy_compare_result<_Comparator, _LHS> {
        __lazy_compare_result::new((*this).__comp, __lhs, __rhs)
    }
}

impl<_Comparator: Copy, _LHS: Copy> tree::New<_Comparator> for __lazy_synth_three_way_comparator_2<_Comparator, _LHS> {
    #[inline(always)]
    unsafe fn new(__comp: *const _Comparator) -> Self {
        __lazy_synth_three_way_comparator_2::<_Comparator, _LHS>::new(__comp)
    }
}

impl<_LHS: Copy, _Comparator: Copy> CallTopLevelLiveRange<_LHS, _LHS, _Comparator, _LHS>
    for __lazy_synth_three_way_comparator_2<_Comparator, _LHS>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const _LHS,
        __rhs: *const _LHS,
    ) -> __lazy_compare_result<_Comparator, _LHS> {
        __lazy_synth_three_way_comparator_2::<_Comparator, _LHS>::call(this, __lhs, __rhs)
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
pub struct __lazy_synth_three_way_comparator<_Comparator, _LHS, _RHS> {
    pub _empty: u8,
    pub _of: PhantomData<(_Comparator, _LHS, _RHS)>,
}

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorStringString = __lazy_synth_three_way_comparator<
    less<pair<string, ModuleType>>,
    pair<string, ModuleType>,
    pair<string, ModuleType>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32 =
    __lazy_synth_three_way_comparator<functional::LessVoid, pair<i32, String16>, pair<i32, String16>>;

pub type LazySynthThreeWayComparatorIsize =
    __lazy_synth_three_way_comparator<functional::LessVoid, pair<isize, isize>, pair<isize, isize>>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorStringVoidModuleType =
    __lazy_synth_three_way_comparator<functional::LessVoid, pair<string, ModuleType>, pair<string, ModuleType>>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorStringVoidScriptType =
    __lazy_synth_three_way_comparator<functional::LessVoid, pair<string, ScriptType>, pair<string, ScriptType>>;

pub type LazySynthThreeWayComparatorUsize =
    __lazy_synth_three_way_comparator<functional::LessVoid, pair<usize, usize>, pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNode =
    __lazy_synth_three_way_comparator<functional::LessVoid, pair<*mut Node, usize>, pair<*mut Node, usize>>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorTorqueMacro = __lazy_synth_three_way_comparator<
    functional::LessVoid,
    pair<*mut TorqueMacro, SourceId>,
    pair<*mut TorqueMacro, SourceId>,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorWorker =
    __lazy_synth_three_way_comparator<functional::LessVoid, shared_ptr<Worker>, shared_ptr<Worker>>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNativeModule =
    __lazy_synth_three_way_comparator<functional::LessVoid, shared_ptr<NativeModule>, shared_ptr<NativeModule>>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSlotKind = __lazy_synth_three_way_comparator<
    functional::LessVoid,
    tuple<SlotKind, i32, *const rt::c_void>,
    tuple<SlotKind, i32, *const rt::c_void>,
>;

pub type LazySynthThreeWayComparatorU16 =
    __lazy_synth_three_way_comparator<functional::LessVoid, vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>;

impl<_Comparator: Copy, _LHS: Copy, _RHS: Copy> __lazy_synth_three_way_comparator<_Comparator, _LHS, _RHS> {
    /// This lifetimebound annotation is technically incorrect, but other specializations actually capture the lifetime of
    /// the comparator.
    #[inline]
    pub unsafe fn new(p1: _Comparator) -> Self { Self { _empty: 0, _of: PhantomData } }

    /// Same comment as above.
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy>(__lhs: T, __rhs: U) -> __eager_compare_result
    where
        V: CallWithLhs<T, U>,
    {
        __eager_compare_result::new_2(<V as CallWithLhs<T, U>>::call(__lhs, __rhs))
    }
}

impl<_Comparator: Copy, _LHS: Copy> __lazy_synth_three_way_comparator<_Comparator, _LHS, _LHS> {
    #[inline]
    pub unsafe fn call_3<T: Copy, U: Copy, V: Copy, W: Copy>(__lhs: T, __rhs: T) -> __eager_compare_result
    where
        T: CmpWithValue<U, V, W>,
        U: Lt + Gt,
    {
        __eager_compare_result::new_2(__default_three_way_comparator_2::<_LHS, _LHS>::call_2::<_, U, V, W>(
            __lhs, __rhs,
        ))
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, V: Copy>(__lhs: T, __rhs: T) -> __eager_compare_result
    where
        T: Cmp<U, V>,
    {
        __eager_compare_result::new_2(__default_three_way_comparator_2::<_LHS, _LHS>::call_3::<_, U, V>(__lhs, __rhs))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<_Comparator: Copy> __lazy_synth_three_way_comparator<_Comparator, string, string> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_string(__lhs: *const string, __rhs: *const string) -> __eager_compare_result {
        __eager_compare_result::new(__default_three_way_comparator_2::<string, string>::call_string(__lhs, __rhs))
    }
}

impl<const N: usize> __lazy_synth_three_way_comparator<functional::LessVoid, [i8; N], string> {
    #[inline]
    pub unsafe fn call_i8(__lhs: *const [i8; N], __rhs: *const string) -> __eager_compare_result {
        __eager_compare_result::new(__default_three_way_comparator_2::call_i8(__lhs, __rhs))
    }
}

pub trait CallWithLhs<T, U>: Sized {
    unsafe fn call(__lhs: T, __rhs: U) -> i32;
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

impl<_T1: Copy, _T2: Copy> pair<_T1, _T2> {
    #[inline]
    pub unsafe fn destroy<T: Copy, const N: u32>(this: *mut Self)
    where
        _T2: Dtor<T, (), (), 0, 0, N>,
    {
        <_T2 as Dtor<T, (), (), 0, 0, N>>::dtor(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        _T1: Dtor<(), (), (), 0, 0, 0>,
    {
        <_T1 as Dtor<(), (), (), 0, 0, 0>>::dtor(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        _T2: Dtor<(), (), (), 0, 0, 0>,
        _T1: Dtor<(), (), (), 0, 0, 0>,
    {
        <_T2 as Dtor<(), (), (), 0, 0, 0>>::dtor(&raw mut (*this).second);
        <_T1 as Dtor<(), (), (), 0, 0, 0>>::dtor(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn new_copy_pair_2(other: *const Self) -> Self
    where
        _T1: NewWithZone<*const _T1, (), false, (), (), false>,
    {
        Self {
            first: <_T1 as NewWithZone<*const _T1, (), false, (), (), false>>::new(&raw const (*other).first),
            second: (*other).second,
        }
    }

    #[inline]
    pub unsafe fn new_copy_pair(other: *const Self) -> Self
    where
        _T2: NewWithZone<*const _T2, (), false, (), (), false>,
    {
        Self {
            first: (*other).first,
            second: <_T2 as NewWithZone<*const _T2, (), false, (), (), false>>::new(&raw const (*other).second),
        }
    }

    #[inline]
    pub unsafe fn new_move_pair_move<T: Copy, const N: bool, U: Copy, V: Copy, const M: bool>(other: *mut Self) -> Self
    where
        _T2: NewWithZone<*mut _T2, T, N, U, V, M>,
    {
        Self {
            first: (*other).first,
            second: <_T2 as NewWithZone<*mut _T2, T, N, U, V, M>>::new(&raw mut (*other).second),
        }
    }

    #[inline]
    pub unsafe fn construct_move<const N: usize>(this: *mut Self, other: *mut Self)
    where
        _T2: Ctor<*mut _T2, N, (), (), (), (), (), (), (), (), (), ()>,
    {
        (*this).first = (*other).first;
        <_T2 as Ctor<*mut _T2, N, (), (), (), (), (), (), (), (), (), ()>>::ctor(
            &raw mut (*this).second,
            &raw mut (*other).second,
        );
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        _T1: NewWithZone<*mut _T1, (), false, (), (), false>,
    {
        Self {
            first: <_T1 as NewWithZone<*mut _T1, (), false, (), (), false>>::new(&raw mut (*other).first),
            second: (*other).second,
        }
    }

    #[inline]
    pub unsafe fn new_move_pair_move_2(other: *mut Self) -> Self
    where
        _T1: NewWithZone<*mut _T1, (), false, (), (), false>,
        _T2: NewWithZone<*mut _T2, (), false, (), (), false>,
    {
        Self {
            first: <_T1 as NewWithZone<*mut _T1, (), false, (), (), false>>::new(&raw mut (*other).first),
            second: <_T2 as NewWithZone<*mut _T2, (), false, (), (), false>>::new(&raw mut (*other).second),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        _T1: v8_maybe::New,
        _T2: v8_maybe::New,
    {
        Self { first: <_T1 as v8_maybe::New>::new(), second: <_T2 as v8_maybe::New>::new() }
    }

    #[inline]
    pub unsafe fn with_t1(__t1: _T1, __t2: _T2) -> Self { Self { first: __t1, second: __t2 } }

    #[inline]
    pub unsafe fn with_t1_2(__t1: _T1, __t2: *const _T2) -> Self { Self { first: __t1, second: *__t2 } }

    #[inline]
    pub unsafe fn construct_with_u1<T: Copy, const N: usize>(this: *mut Self, __u1: _T1, __u2: T)
    where
        _T2: Ctor<T, N, (), (), (), (), (), (), (), (), (), ()>,
    {
        (*this).first = __u1;
        <_T2 as Ctor<T, N, (), (), (), (), (), (), (), (), (), ()>>::ctor(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn with_u1(__u1: _T1, __u2: _T2) -> Self { Self { first: __u1, second: __u2 } }

    #[inline]
    pub unsafe fn with_u1_2(__u1: _T1, __u2: *mut _T2) -> Self { Self { first: __u1, second: *__u2 } }

    #[inline]
    pub unsafe fn with_u1_4<T: Copy, U: Copy, const N: bool, V: Copy, W: Copy>(__u1: _T1, __u2: T) -> Self
    where
        _T2: NewWithZone<T, U, N, V, W, N>,
    {
        Self { first: __u1, second: <_T2 as NewWithZone<T, U, N, V, W, N>>::new(__u2) }
    }

    #[inline]
    pub unsafe fn with_u1_ref_ref_3<T: Copy, U: Copy>(__u1: _T1, __u2: T) -> Self
    where
        _T2: NewWithDynamicImportData<T, U, (), ()>,
    {
        Self { first: __u1, second: <_T2 as NewWithDynamicImportData<T, U, (), ()>>::new(__u2) }
    }

    #[inline]
    pub unsafe fn with_u1_5<T: Copy>(__u1: T, __u2: *mut _T2) -> Self
    where
        _T1: NewWithZone<T, (), false, (), (), false>,
    {
        Self { first: <_T1 as NewWithZone<T, (), false, (), (), false>>::new(__u1), second: *__u2 }
    }

    #[inline]
    pub unsafe fn with_u1_move_3<T: Copy>(__u1: T, __u2: *mut _T2) -> Self
    where
        _T1: NewWithZone<T, (), false, (), (), false>,
        _T2: NewWithZone<*mut _T2, (), false, (), (), false>,
    {
        Self {
            first: <_T1 as NewWithZone<T, (), false, (), (), false>>::new(__u1),
            second: <_T2 as NewWithZone<*mut _T2, (), false, (), (), false>>::new(__u2),
        }
    }

    #[inline]
    pub unsafe fn with_u1_ref_2(__u1: *mut _T1, __u2: *mut _T2) -> Self
    where
        _T1: NewWithZone<*const _T1, (), false, (), (), false>,
    {
        Self { first: <_T1 as NewWithZone<*const _T1, (), false, (), (), false>>::new(__u1), second: *__u2 }
    }

    #[inline]
    pub unsafe fn with_u1_ref_move(__u1: *mut _T1, __u2: *mut _T2) -> Self
    where
        _T1: NewWithZone<*const _T1, (), false, (), (), false>,
        _T2: NewWithZone<*mut _T2, (), false, (), (), false>,
    {
        Self {
            first: <_T1 as NewWithZone<*const _T1, (), false, (), (), false>>::new(__u1),
            second: <_T2 as NewWithZone<*mut _T2, (), false, (), (), false>>::new(__u2),
        }
    }

    #[inline]
    pub unsafe fn construct_with_u1_2(this: *mut Self, __u1: *const _T1, __u2: *mut _T2)
    where
        _T1: NewWithZone<*const _T1, (), false, (), (), false>,
        _T2: Ctor<*mut _T2, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        (*this).first = <_T1 as NewWithZone<*const _T1, (), false, (), (), false>>::new(__u1);
        <_T2 as Ctor<*mut _T2, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn with_u1_ref_ref_2(__u1: _T1, __u2: *mut _T2) -> Self
    where
        _T2: NewWithZone<*const _T2, (), false, (), (), false>,
    {
        Self { first: __u1, second: <_T2 as NewWithZone<*const _T2, (), false, (), (), false>>::new(__u2) }
    }

    #[inline]
    pub unsafe fn with_u1_8(__u1: *const _T1, __u2: _T2) -> Self { Self { first: *__u1, second: __u2 } }

    #[inline]
    pub unsafe fn construct_with_u1_ref<const N: usize>(this: *mut Self, __u1: _T1, __u2: *mut _T2)
    where
        _T2: Ctor<*const _T2, N, (), (), (), (), (), (), (), (), (), ()>,
    {
        (*this).first = __u1;
        <_T2 as Ctor<*const _T2, N, (), (), (), (), (), (), (), (), (), ()>>::ctor(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn with_u1_ref_ref(__u1: *mut _T1, __u2: *mut _T2) -> Self
    where
        _T1: NewWithZone<*const _T1, (), false, (), (), false>,
        _T2: NewWithZone<*const _T2, (), false, (), (), false>,
    {
        Self {
            first: <_T1 as NewWithZone<*const _T1, (), false, (), (), false>>::new(__u1),
            second: <_T2 as NewWithZone<*const _T2, (), false, (), (), false>>::new(__u2),
        }
    }

    #[inline]
    pub unsafe fn construct_with_u1_move(this: *mut Self, __u1: *mut _T1, __u2: *mut _T2)
    where
        _T1: Ctor<*mut _T1, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        <_T1 as Ctor<*mut _T1, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn construct_with_u1_move_2<T: Copy>(this: *mut Self, __u1: *mut _T1, __u2: T)
    where
        _T1: Ctor<*mut _T1, 0, (), (), (), (), (), (), (), (), (), ()>,
        _T2: NewWithZone<T, (), false, (), (), false>,
    {
        <_T1 as Ctor<*mut _T1, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(&raw mut (*this).first, __u1);
        (*this).second = <_T2 as NewWithZone<T, (), false, (), (), false>>::new(__u2);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_u1_move_2<T: Copy, U: Copy>(__u1: T, __u2: _T2) -> Self
    where
        _T1: api::New<T, U>,
    {
        Self { first: <_T1 as api::New<T, U>>::new(__u1), second: __u2 }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_u1_ref<T: Copy, U: Copy>(__u1: _T1, __u2: T) -> Self
    where
        _T2: api::New<T, U>,
    {
        Self { first: __u1, second: <_T2 as api::New<T, U>>::new(__u2) }
    }

    #[inline]
    pub unsafe fn from_pair_copy_2(__p: Self) -> Self { Self { first: __p.first, second: __p.second } }

    #[inline]
    pub unsafe fn from_pair_copy_3(__p: *const Self) -> Self { Self { first: (*__p).first, second: (*__p).second } }

    #[inline]
    pub unsafe fn from_pair_3(__p: Self) -> Self { Self { first: __p.first, second: __p.second } }

    #[inline]
    pub unsafe fn from_pair_6(__p: *mut Self) -> Self
    where
        _T2: NewWithZone<*mut _T2, (), false, (), (), false>,
    {
        Self {
            first: (*__p).first,
            second: <_T2 as NewWithZone<*mut _T2, (), false, (), (), false>>::new(&raw mut (*__p).second),
        }
    }

    #[inline]
    pub unsafe fn from_pair_5(__p: *mut Self) -> Self { Self { first: (*__p).first, second: (*__p).second } }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_pair_2<_U1: Copy, _U2: Copy, T: Copy>(__p: pair<_U1, _U2>) -> Self
    where
        _T1: api::New<_U1, T>,
        _T2: api::New<_U2, String>,
    {
        Self {
            first: <_T1 as api::New<_U1, T>>::new(__p.first),
            second: <_T2 as api::New<_U2, String>>::new(__p.second),
        }
    }

    #[inline]
    pub unsafe fn with_pc_tuple<_Args10: Copy, T: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: T,
        __second_args: tuple_0,
    ) -> Self
    where
        Self: NewPiecewiseConstructT<T, _Args10>,
    {
        <Self as NewPiecewiseConstructT<T, _Args10>>::new(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc<_Args10: Copy, _Args20: Copy, T: Copy, U: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: T,
        mut __second_args: U,
    ) -> Self
    where
        Self: NewPiecewiseConstructTI32<T, U, _Args10, _Args20>,
    {
        <Self as NewPiecewiseConstructTI32<T, U, _Args10, _Args20>>::new(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence_0),
        )
    }

    #[inline]
    pub unsafe fn construct_with_pc<_Args10: Copy, T: Copy>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: T,
        __second_args: tuple_0,
    ) where
        Self: ConstructWithPiecewiseConstructT<T, _Args10>,
    {
        <Self as ConstructWithPiecewiseConstructT<T, _Args10>>::construct(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn with_pc_tuple_5<T: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const _T1>,
        __second_args: tuple_0,
    ) -> Self
    where
        _T2: unique_array::New<T>,
    {
        Self::with_piecewise_construct_t_tuple_5::<T>(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn construct_with_pc_tuple<const N: usize>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const _T1>,
        __second_args: tuple_0,
    ) where
        _T2: Construct_2<N>,
    {
        Self::construct_with_piecewise_construct_t_tuple::<N>(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn with_pc_piecewise_construct_t_2<_Args10: Copy, T: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: T,
        mut __second_args: tuple_1_2<*mut _T2>,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
    {
        Self::with_piecewise_construct_t_0_move_2::<_Args10, T>(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence_0),
        )
    }

    #[inline]
    pub unsafe fn with_pc_tuple_4<_Args10: Copy, T: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: T,
        __second_args: tuple_0,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
        _T2: v8_maybe::New,
    {
        Self::with_piecewise_construct_t_tuple_4::<_Args10, T>(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn with_pc_2<T: Copy, U: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut _T1>,
        mut __second_args: tuple_2<*mut T, *mut U>,
    ) -> Self
    where
        Self: NewPiecewiseConstructTString<_T1, T, U, *mut _T1, *mut T, *mut U>,
    {
        <Self as NewPiecewiseConstructTString<_T1, T, U, *mut _T1, *mut T, *mut U>>::new(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence_2),
        )
    }

    #[inline]
    pub unsafe fn with_pc_piecewise_construct_t<T: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const _T1>,
        mut __second_args: tuple_1_2<*mut T>,
    ) -> Self
    where
        _T2: NewWithN<T>,
    {
        Self::with_piecewise_construct_t_0_move::<T>(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence_0),
        )
    }

    #[inline]
    pub unsafe fn with_pc_move_2(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_move_2(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }

    #[inline]
    pub unsafe fn assign_move_pair_move_2(this: *mut Self, __p: *mut Self) -> *mut Self
    where
        _T2: OpAssign<*mut _T2, (), (), ()>,
    {
        (*this).first = (*__p).first;
        <_T2 as OpAssign<*mut _T2, (), (), ()>>::op_assign(&raw mut (*this).second, &raw mut (*__p).second);
        this
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __p: *mut Self) {
        swap_mut(&raw mut (*this).first, &raw mut (*__p).first);
        swap_mut(&raw mut (*this).second, &raw mut (*__p).second);
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        _T2: v8_maybe::New,
    {
        Self { first: *get_mut_tuple_ref_2(__first_args), second: <_T2 as v8_maybe::New>::new() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple_2(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        _T2: v8_maybe::New,
    {
        Self { first: *get_mut_tuple_ref_3(__first_args), second: <_T2 as v8_maybe::New>::new() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: *mut tuple_1_2<*mut _T2>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2(__first_args), second: *get_mut_tuple_ref_3(__second_args) }
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) where
        _T2: lazy_instance::Construct,
    {
        (*this).first = *get_mut_tuple_ref_2(__first_args);
        <_T2 as lazy_instance::Construct>::construct(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_move(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) where
        _T2: lazy_instance::Construct,
    {
        (*this).first = *get_mut_tuple_ref_3(__first_args);
        <_T2 as lazy_instance::Construct>::construct(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple_5<T: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        _T2: unique_array::New<T>,
    {
        Self { first: *get_mut_tuple_ref_2(__first_args), second: <_T2 as unique_array::New<T>>::new() }
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_tuple<const N: usize>(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) where
        _T2: Construct_2<N>,
    {
        (*this).first = *get_mut_tuple_ref_2(__first_args);
        (*this).second = rt::zeroed::<_T2>();
        <_T2 as Construct_2<N>>::construct(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_move_2<_Args10: Copy, T: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut T,
        __second_args: *mut tuple_1_2<*mut _T2>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
    {
        Self {
            first: <_T1 as NewWithZone<_Args10, (), false, (), (), false>>::new(<*mut T as Get<_Args10>>::get(
                __first_args,
            )),
            second: *get_mut_tuple_ref_3(__second_args),
        }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple_4<_Args10: Copy, T: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut T,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
        _T2: v8_maybe::New,
    {
        Self {
            first: <_T1 as NewWithZone<_Args10, (), false, (), (), false>>::new(<*mut T as Get<_Args10>>::get(
                __first_args,
            )),
            second: <_T2 as v8_maybe::New>::new(),
        }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_move<T: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: *mut tuple_1_2<*mut T>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self
    where
        _T2: NewWithN<T>,
    {
        Self {
            first: *get_mut_tuple_ref_2(__first_args),
            second: <_T2 as NewWithN<T>>::new(*get_mut_tuple_ref_3(__second_args)),
        }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_move_2(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3(__first_args), second: rt::zeroed::<_T2>() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_2(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: *mut tuple_1<*const _T2>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2(__first_args), second: *get_mut_tuple_ref_2(__second_args) }
    }
}

#[cfg(feature = "unittests")]
pub type PairFastTypeIdType = pair<
    *mut map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairI32MapSlotType =
    pair<*mut map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32MapSlotType_2 = pair<*mut map_slot_type<i32, GapMoveTargets<Register>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32MapSlotType_3 = pair<*mut map_slot_type<i32, GapMoveTargets<XMMRegister>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexPair = pair<*mut map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>, bool>;

#[cfg(not(feature = "libv8.so"))]
pub type PairStringMapSlotType = pair<*mut map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>, bool>;

#[cfg(feature = "v8")]
pub type PairU32MapSlotType = pair<*mut map_slot_type<u32, SnapshotTableSnapshot<*mut ValueNode>>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeMapSlotType = pair<*mut map_slot_type<usize, Handle<HeapNumber>>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObject = pair<*mut map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexMapSlotType = pair<*mut map_slot_type<OpIndex, ZoneVector<OpIndex>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexMapSlotType_2 = pair<*mut map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexMapSlotType_3 = pair<*mut map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexMapSlotType_4 = pair<*mut map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockMapSlotType =
    pair<*mut map_slot_type<*mut BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>>, bool>;

#[cfg(feature = "v8")]
pub type PairDeoptFrame = pair<*mut map_slot_type<*mut DeoptFrame, pair<bytecode_register::Register, i32>>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeBase =
    pair<*mut map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>, bool>;

#[cfg(feature = "v8")]
pub type PairPhi = pair<*mut map_slot_type<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIteratorBool =
    pair<RawHashSetIteratorHash<FlatHashMapPolicyTypedSlots, HashMutablePage, MapSlotTypeTypedSlots>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIteratorBool_2 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*const HeapObjectHeader>, *const HeapObjectHeader>, bool>;

#[cfg(feature = "redline")]
pub type PairRawHashSetIteratorBool_3 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*const Binding>, *const Binding>, bool>;

#[cfg(feature = "redline")]
pub type PairRawHashSetIteratorBool_4 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*const ast::Node>, *const ast::Node>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIteratorBool_5 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*const AstRawString>, *const AstRawString>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIteratorBool_6 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*const PackNode>, *const PackNode>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIteratorBool_7 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*mut HeapObjectHeader>, *mut HeapObjectHeader>, bool>;

pub type PairRawHashSetIteratorBool_8 = pair<raw_hash_set_iterator<FlatHashSetPolicy<i32>, i32>, bool>;

#[cfg(feature = "redline")]
pub type PairRawHashSetIteratorBool_9 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*mut Binding>, *mut Binding>, bool>;

pub type PairRawHashSetIteratorBool_10 = pair<raw_hash_set_iterator<FlatHashSetPolicy<string>, string>, bool>;

pub type PairRawHashSetIteratorBool_11 = pair<raw_hash_set_iterator<FlatHashSetPolicy<string_view>, string_view>, bool>;

pub type PairRawHashSetIteratorRawHashSetIterator =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>, raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>>;

pub type PairRawHashSetIteratorBool_12 = pair<raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>, bool>;

pub type PairRawHashSetIteratorRawHashSetIterator_2 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<u32>, u32>, raw_hash_set_iterator<FlatHashSetPolicy<u32>, u32>>;

pub type PairRawHashSetIteratorBool_13 = pair<raw_hash_set_iterator<FlatHashSetPolicy<u32>, u32>, bool>;

pub type PairRawHashSetIteratorRawHashSetIterator_3 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<u16>, u16>, raw_hash_set_iterator<FlatHashSetPolicy<u16>, u16>>;

pub type PairRawHashSetIteratorBool_14 = pair<raw_hash_set_iterator<FlatHashSetPolicy<u16>, u16>, bool>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairRawHashSetIteratorBool_15 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*mut Isolate>, *mut Isolate>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIteratorBool_16 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*mut NormalPage>, *mut NormalPage>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIteratorBool_17 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*mut VirtualObject>, *mut VirtualObject>, bool>;

#[cfg(feature = "torque_base")]
pub type PairRawHashSetIteratorBool_18 = pair<RawHashSetIteratorHash<NodeHashSetPolicy, hash<Item>, *mut Item>, bool>;

pub type PairF64Const = pair<f64, unique_ptr<Task, default_delete<Task>>>;

#[cfg(feature = "unittests")]
pub type PairI32VectorDictionaryEntryI32 =
    pair<*const DictionaryEntry<vector<i32, allocator<i32>>>, *const DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type PairU8VectorDictionaryEntryU8 =
    pair<*const DictionaryEntry<vector<u8, allocator<u8>>>, *const DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type PairU16DictionaryEntryU16 =
    pair<*const DictionaryEntry<vector<u16, allocator<u16>>>, *const DictionaryEntry<vector<u16, allocator<u16>>>>;

#[cfg(feature = "v8")]
pub type PairI32ConstI32UnorderedMap =
    pair<i32, unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>>;

impl<_T1: Copy, T: Copy> pair<_T1, unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        unique_ptr::<T, default_delete<T>>::destroy_2::<()>(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
        _T1: Dtor<(), (), (), 0, 0, 0>,
    {
        unique_ptr::<T, default_delete<T>>::destroy_2::<()>(&raw mut (*this).second);
        <_T1 as Dtor<(), (), (), 0, 0, 0>>::dtor(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn with_pc_tuple_2<_Args10: Copy, U: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: U,
        __second_args: tuple_0,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut U: Get<_Args10>,
    {
        Self::with_piecewise_construct_t_tuple::<_Args10, U>(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple<_Args10: Copy, U: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut U,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut U: Get<_Args10>,
    {
        Self {
            first: <_T1 as NewWithZone<_Args10, (), false, (), (), false>>::new(<*mut U as Get<_Args10>>::get(
                __first_args,
            )),
            second: unique_ptr::new(),
        }
    }
}

#[cfg(feature = "torque_base")]
pub type PairI32ConstInstanceTypeTree = pair<i32, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>;

#[cfg(feature = "v8")]
pub type PairI32ConstV8ConsoleMessageStorage =
    pair<i32, unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>>;

#[cfg(feature = "unittests")]
pub type PairI32ConstASTNode = pair<i32, vector<*mut ASTNode, allocator<*mut ASTNode>>>;

pub type PairI32ConstI32Vector = pair<i32, vector<i32, allocator<i32>>>;

#[cfg(not(feature = "libv8.so"))]
impl<_T1: Copy, T: Copy> pair<_T1, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        vector::<T, allocator<T>>::destroy_2(&raw mut (*this).second);
    }
}

#[cfg(feature = "v8")]
pub type PairI32ConstSampler = pair<i32, vector<*mut Sampler, allocator<*mut Sampler>>>;

#[cfg(feature = "v8")]
pub type PairIsizeConst = pair<isize, unique_ptr<ProtocolPromiseHandler, default_delete<ProtocolPromiseHandler>>>;

pub type PairF64Array = pair<*const array<f64, 8>, *const array<f64, 8>>;

pub type PairF32Array = pair<*const array<f32, 16>, *const array<f32, 16>>;

pub type PairF32Array_2 = pair<*const array<f32, 8>, *const array<f32, 8>>;

pub type PairI32ArrayPtr = pair<*const array<i32, 4>, *const array<i32, 4>>;

pub type PairI16Array = pair<*const array<i16, 16>, *const array<i16, 16>>;

pub type PairI8Array = pair<*const array<i8, 32>, *const array<i8, 32>>;

pub type PairU8Array = pair<*const array<u8, 16>, *const array<u8, 16>>;

pub type PairU8Array_2 = pair<*const array<u8, 32>, *const array<u8, 32>>;

pub type PairUsizeArray = pair<*const array<usize, 12>, *const array<usize, 12>>;

pub type PairUsizeArray_2 = pair<*const array<usize, 4>, *const array<usize, 4>>;

pub type PairUsizeArray_3 = pair<*const array<usize, 8>, *const array<usize, 8>>;

pub type PairU16PtrArray = pair<*const array<u16, 16>, *const array<u16, 16>>;

#[cfg(feature = "unittests")]
pub type PairCopyableAnyListPtr =
    pair<*const list<CopyableAny, allocator<CopyableAny>>, *const list<CopyableAny, allocator<CopyableAny>>>;

pub type PairElementOfImplCorpusTypeList = pair<
    *const list<ElementOfImplCorpusType, allocator<usize>>,
    *const list<ElementOfImplCorpusType, allocator<usize>>,
>;

pub type PairI32ListPtr = pair<*const list<i32, allocator<i32>>, *const list<i32, allocator<i32>>>;

#[cfg(feature = "unittests")]
pub type PairI8Tuple = pair<*const list<TupleI8, allocator<TupleI8>>, *const list<TupleI8, allocator<TupleI8>>>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTupleList = pair<
    *const list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
    *const list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
>;

#[cfg(feature = "unittests")]
pub type PairU8TupleTuple =
    pair<*const list<TupleU8ListU8, allocator<TupleU8ListU8>>, *const list<TupleU8ListU8, allocator<TupleU8ListU8>>>;

#[cfg(feature = "unittests")]
pub type PairStringTuplePtr = pair<
    *const list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    *const list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type PairI8VariantTuple = pair<
    *const list<TupleI8Variant, allocator<TupleI8Variant>>,
    *const list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTupleVariant = pair<
    *const list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    *const list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
>;

#[cfg(feature = "unittests")]
pub type PairTupleListTuple = pair<
    *const list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    *const list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
>;

#[cfg(feature = "unittests")]
pub type PairTupleVariant = pair<
    *const list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    *const list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
>;

#[cfg(feature = "unittests")]
pub type PairU8TuplePtr = pair<
    *const list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
    *const list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type PairVariantList = pair<
    *const list<VariantVariant, allocator<VariantVariant>>,
    *const list<VariantVariant, allocator<VariantVariant>>,
>;

pub type PairStrPair = pair<*const pair<*const i8, *const i8>, *const pair<*const i8, *const i8>>;

pub type PairStrPair_2 = pair<*const pair<*const i8, i32>, *const pair<*const i8, i32>>;

#[cfg(feature = "unittests")]
pub type PairUseCounterFeaturePair = pair<*const pair<UseCounterFeature, i32>, *const pair<UseCounterFeature, i32>>;

pub type PairF64Pair = pair<*const pair<f64, usize>, *const pair<f64, usize>>;

pub type PairI32Pair = pair<*const pair<i32, i32>, *const pair<i32, i32>>;

pub type PairU8SpanPair =
    pair<*const pair<span<u8, *const u8>, rt::MemberFn>, *const pair<span<u8, *const u8>, rt::MemberFn>>;

#[cfg(feature = "redline")]
pub type PairStringPairPtr = pair<*const pair<string, JsonValue>, *const pair<string, JsonValue>>;

pub type PairStringPairPtr_2 = pair<*const pair<string, string>, *const pair<string, string>>;

pub type PairStringPairPtr_3 = pair<*const pair<string, usize>, *const pair<string, usize>>;

#[cfg(feature = "shell")]
pub type PairStringPairConstModule = pair<pair<string, ModuleType>, Global<Module>>;

#[cfg(feature = "shell")]
impl<T: Copy> pair<pair<string, ModuleType>, Global<T>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        Global::destroy(&raw mut (*this).second);
        pair::destroy_2(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn construct_with_u1_string_pair(
        this: *mut Self,
        __u1: *mut pair<string, ModuleType>,
        __u2: *mut Global<T>,
    ) {
        (*this).first = pair::new_move(__u1);
        Global::construct_move(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn construct_from_pair(this: *mut Self, __p: *mut Self) {
        (*this).first = pair::new_move(&raw mut (*__p).first);
        Global::construct_move(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

#[cfg(feature = "shell")]
pub type PairStringPairConstObject = pair<pair<string, ModuleType>, Global<v8_object::Object>>;

#[cfg(feature = "shell")]
pub type PairStringPairConstCachedData =
    pair<pair<string, ScriptType>, unique_ptr<CachedData, default_delete<CachedData>>>;

#[cfg(feature = "unittests")]
pub type PairStringPairPtr_4 = pair<*const pair<string, ByteSize>, *const pair<string, ByteSize>>;

pub type PairStringViewPair = pair<*const pair<string_view, i32>, *const pair<string_view, i32>>;

pub type PairStringViewPair_2 = pair<*const pair<string_view, string_view>, *const pair<string_view, string_view>>;

#[cfg(feature = "unittests")]
pub type PairStringHasSubstrMatcher = pair<
    *const pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
    *const pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
>;

pub type PairU32Pair = pair<*const pair<u32, f64>, *const pair<u32, f64>>;

pub type PairU32Pair_2 = pair<*const pair<u32, i32>, *const pair<u32, i32>>;

pub type PairU32Pair_3 = pair<*const pair<u32, u32>, *const pair<u32, u32>>;

pub type PairUsizePair = pair<*const pair<usize, *const i8>, *const pair<usize, *const i8>>;

#[cfg(feature = "v8")]
pub type PairStringHandle =
    pair<*const pair<Handle<String>, Handle<Object>>, *const pair<Handle<String>, Handle<Object>>>;

#[cfg(feature = "torque_base")]
pub type PairGenericCallable =
    pair<*const pair<*mut GenericCallable, string>, *const pair<*mut GenericCallable, string>>;

#[cfg(feature = "testing")]
pub type PairWasmValuePair = pair<*const pair<WasmValue, WasmValue>, *const pair<WasmValue, WasmValue>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairFnPair = pair<
    *const pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *const pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type PairValue = pair<*const shared_ptr<Global<Value>>, *const shared_ptr<Global<Value>>>;

#[cfg(feature = "shell")]
pub type PairWorkerConst = pair<shared_ptr<Worker>, pair<Global<Context>, Global<Function>>>;

#[cfg(feature = "unittests")]
impl pair<string, value::Value> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        dispose_33(&raw mut (*this).second);
        string::destroy(&raw mut (*this).first);
    }
}

#[cfg(feature = "unittests")]
pub type PairStringBasicStringMoveOnlyAny = pair<string, unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringCalendar = pair<string, unique_ptr<Calendar, default_delete<Calendar>>>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringDateTimePatternGenerator =
    pair<string, unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringSimpleDateFormat =
    pair<string, unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>>>;

pub type PairStringBasicStringSyncPointState = pair<string, unique_ptr<SyncPointState, default_delete<SyncPointState>>>;

#[cfg(feature = "unittests")]
pub type PairStringBasicStringCrashKeyStoreEntry =
    pair<string, unique_ptr<CrashKeyStoreEntry, default_delete<CrashKeyStoreEntry>>>;

#[cfg(feature = "unittests")]
pub type PairStringBasicStringGcHistogram = pair<string, unique_ptr<GcHistogram, default_delete<GcHistogram>>>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringExternMacro = pair<string, vector<*const ExternMacro, allocator<*const ExternMacro>>>;

impl<T: Copy> pair<string, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        vector::destroy_3(&raw mut (*this).second);
        string::destroy(&raw mut (*this).first);
    }
}

#[cfg(feature = "redline")]
pub type PairStringBasicStringHit = pair<string, vector<Hit, allocator<Hit>>>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringFlag = pair<string, vector<*mut flags_impl::Flag, allocator<*mut flags_impl::Flag>>>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringDeclarable = pair<string, vector<*mut Declarable, allocator<*mut Declarable>>>;

pub type PairStrTuple = pair<*const tuple<*const i8, usize, usize>, *const tuple<*const i8, usize, usize>>;

#[cfg(feature = "unittests")]
pub type PairCopyableAnyTuple = pair<
    *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type PairCopyableAnyTuple_2 =
    pair<*const tuple<CopyableAny, CopyableAny, CopyableAny>, *const tuple<CopyableAny, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTuplePtr = pair<
    *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTuplePtr_2 = pair<
    *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

pub type PairElementOfImplCorpusTypeTuplePtr_3 = pair<
    *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

pub type PairElementOfImplCorpusTypeTuplePtr_4 =
    pair<*const tuple_13<ElementOfImplCorpusType, u8, bool>, *const tuple_13<ElementOfImplCorpusType, u8, bool>>;

pub type PairElementOfImplCorpusTypeTuplePtr_5 = pair<
    *const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    *const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

#[cfg(feature = "unittests")]
pub type PairASTNode =
    pair<*const tuple<ASTNode, CopyableAny, CopyableAny>, *const tuple<ASTNode, CopyableAny, CopyableAny>>;

pub type PairI32Tuple = pair<*const tuple<i32, i32, tuple_1_3>, *const tuple<i32, i32, tuple_1_3>>;

pub type PairI32ArrayTuple = pair<*const TupleArray<array<i32, 4>>, *const TupleArray<array<i32, 4>>>;

#[cfg(feature = "unittests")]
pub type PairCopyableAnyListTuple = pair<
    *const TupleList<list<CopyableAny, allocator<CopyableAny>>>,
    *const TupleList<list<CopyableAny, allocator<CopyableAny>>>,
>;

pub type PairI32ListTuple =
    pair<*const TupleListList<list<i32, allocator<i32>>>, *const TupleListList<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type PairStringTupleTuple = pair<
    *const TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    *const TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTupleVariant_2 = pair<
    *const TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    *const TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type PairVariantVariant = pair<
    *const TupleList<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >,
    *const TupleList<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type PairTupleListList = pair<
    *const TupleList<list<VariantVariant, allocator<VariantVariant>>>,
    *const TupleList<list<VariantVariant, allocator<VariantVariant>>>,
>;

#[cfg(feature = "v8")]
pub type PairSlotKindConst = pair<tuple<SlotKind, i32, *const rt::c_void>, i32>;

#[cfg(feature = "unittests")]
pub type PairI8VariantPtr = pair<
    *const variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>,
    *const variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>,
>;

#[cfg(feature = "unittests")]
pub type PairCopyableAnyVariant = pair<
    *const variant<TraitsString, CopyConstructorStringTuple>,
    *const variant<TraitsString, CopyConstructorStringTuple>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeVariant = pair<
    *const variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    *const variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeVariant_2 = pair<
    *const variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
    *const variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeVariant_3 = pair<
    *const variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    *const variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTupleVariant_3 = pair<
    *const variant_3<8, CopyAssignmentElementOfImplCorpusType>,
    *const variant_3<8, CopyAssignmentElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTupleVariant_4 = pair<
    *const variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    *const variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
>;

#[cfg(feature = "unittests")]
pub type PairFlag =
    pair<*const variant_2<__traits<Flag, Flag>, UnionFlag>, *const variant_2<__traits<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "testing")]
pub type PairWasmValueVariant = pair<
    *const variant_2<__traits<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>,
    *const variant_2<__traits<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>,
>;

#[cfg(feature = "torque_base")]
impl<_T2: Copy> pair<TypeVector, _T2> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self) { TypeVector::destroy_3(&raw mut (*this).first); }
}

#[cfg(feature = "unittests")]
pub type PairRegexpDFAEdge = pair<
    *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
>;

pub type PairI32VectorPtr = pair<*const vector<i32, allocator<i32>>, *const vector<i32, allocator<i32>>>;

pub type PairStringVector = pair<*const vector<string, allocator<string>>, *const vector<string, allocator<string>>>;

pub type PairU8VectorPtr = pair<*const vector<u8, allocator<u8>>, *const vector<u8, allocator<u8>>>;

pub type PairU16PtrVector = pair<*const vector<u16, allocator<u16>>, *const vector<u16, allocator<u16>>>;

#[cfg(feature = "testing")]
pub type PairU16Const = pair<vector<u16, allocator<u16>>, Global<Module>>;

#[cfg(feature = "v8")]
pub type PairValueType =
    pair<*const vector<ValueType, allocator<ValueType>>, *const vector<ValueType, allocator<ValueType>>>;

#[cfg(feature = "mksnapshot")]
pub type PairU32ConstRootIndex = pair<u32, list<RootIndex, allocator<RootIndex>>>;

pub type PairU32ConstU32 = pair<u32, vector<u32, allocator<u32>>>;

pub type PairU32ConstUsize = pair<u32, vector<usize, allocator<usize>>>;

pub type PairUsizeConstI8 = pair<usize, UniquePtrArray_2<[i8; 0], *mut i8>>;

#[cfg(feature = "v8")]
pub type PairUsizeConstAllocationNode = pair<usize, unique_ptr<AllocationNode, default_delete<AllocationNode>>>;

#[cfg(feature = "v8")]
pub type PairUsizeConstWasmCode = pair<usize, unique_ptr<WasmCode, default_delete<WasmCode>>>;

pub type PairUsizeConstUsize = pair<usize, vector<usize, allocator<usize>>>;

#[cfg(feature = "unittests")]
pub type PairMachineRepresentationConstAllocatedOperand =
    pair<MachineRepresentation, vector<AllocatedOperand, allocator<AllocatedOperand>>>;

#[cfg(feature = "unittests")]
pub type PairMachineRepresentationConstConstantOperand =
    pair<MachineRepresentation, vector<ConstantOperand, allocator<ConstantOperand>>>;

#[cfg(feature = "v8")]
impl pair<BlockIndex, OptionalVariable> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) { OptionalVariable::destroy_2(&raw mut (*this).second); }
}

#[cfg(feature = "v8")]
pub type PairOpIndexConst = pair<OpIndex, SmallMapMap<select_equal_key_equal_key<MapOpIndex>, OpIndex>>;

#[cfg(feature = "v8")]
pub type PairStringV = pair<V<String>, pair<ElidedStringPart, ElidedStringPart>>;

#[cfg(feature = "v8")]
pub type PairBasicBlockConstNodeBase = pair<*const BasicBlock, vector<*const NodeBase, allocator<*const NodeBase>>>;

#[cfg(feature = "v8")]
pub type PairBasicBlockConstGeneratorSplitEdge =
    pair<*const BasicBlock, vector<GeneratorSplitEdge, allocator<GeneratorSplitEdge>>>;

#[cfg(feature = "v8")]
pub type PairBytecodeConst = pair<Bytecode, unique_ptr<BytecodeSequenceNode, default_delete<BytecodeSequenceNode>>>;

impl<_T1: Copy, T: Copy> pair<_T1, set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) { set::destroy_6(&raw mut (*this).second); }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> pair<SourceId, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) { vector::destroy_3(&raw mut (*this).second); }
}

#[cfg(feature = "torque_base")]
pub type PairSourceIdConst = pair<SourceId, vector<*mut Declarable, allocator<*mut Declarable>>>;

#[cfg(feature = "v8")]
pub type PairNativeModuleCacheKeyConst =
    pair<NativeModuleCacheKey, optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>>;

#[cfg(feature = "v8")]
pub type PairWasmCodeConst = pair<*const WasmCode, unique_ptr<DebugSideTable, default_delete<DebugSideTable>>>;

#[cfg(feature = "v8")]
pub type PairString16ConstDisassemblyCollectorImpl =
    pair<String16, unique_ptr<DisassemblyCollectorImpl, default_delete<DisassemblyCollectorImpl>>>;

#[cfg(feature = "v8")]
pub type PairString16ConstLocation = pair<String16, unique_ptr<Location, default_delete<Location>>>;

#[cfg(feature = "v8")]
pub type PairString16ConstValue = pair<String16, unique_ptr<Protocol::Value, default_delete<Protocol::Value>>>;

#[cfg(feature = "v8")]
pub type PairString16ConstI32 = pair<String16, vector<i32, allocator<i32>>>;

#[cfg(feature = "v8")]
pub type PairMicrotaskQueue = pair<
    *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
>;

#[cfg(feature = "v8")]
pub type PairPageMemoryRegionConst =
    pair<*mut PageMemoryRegion, unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>>;

#[cfg(feature = "unittests")]
pub type PairI32VectorDictionaryEntryBool = pair<*mut DictionaryEntry<vector<i32, allocator<i32>>>, bool>;

#[cfg(feature = "unittests")]
pub type PairI32VectorDictionaryEntryI32_2 =
    pair<*mut DictionaryEntry<vector<i32, allocator<i32>>>, *mut DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type PairU8VectorDictionaryEntryBool = pair<*mut DictionaryEntry<vector<u8, allocator<u8>>>, bool>;

#[cfg(feature = "unittests")]
pub type PairU8VectorDictionaryEntryU8_2 =
    pair<*mut DictionaryEntry<vector<u8, allocator<u8>>>, *mut DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type PairU16DictionaryEntryBool = pair<*mut DictionaryEntry<vector<u16, allocator<u16>>>, bool>;

#[cfg(feature = "unittests")]
pub type PairU16DictionaryEntryU16_2 =
    pair<*mut DictionaryEntry<vector<u16, allocator<u16>>>, *mut DictionaryEntry<vector<u16, allocator<u16>>>>;

#[cfg(feature = "unittests")]
pub type PairI32 = pair<i32, KnaMap_2<i32, i32, 4, 5>>;

#[cfg(feature = "unittests")]
pub type PairBoolVector = pair<__bit_iterator<VectorBool, true>, __bit_iterator<VectorBool, true>>;

#[cfg(feature = "v8")]
pub type PairDefaultForegroundTaskRunnerNestabilityPair = pair<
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

pub type PairStringDequeIterator = pair<
    __deque_iterator<string, *mut string, *mut *mut string>,
    __deque_iterator<string, *mut string, *mut *mut string>,
>;

#[cfg(feature = "v8")]
pub type PairTurbofanCompilationJobPtrBool = pair<
    __deque_iterator<
        *mut TurbofanCompilationJob,
        *mut *mut TurbofanCompilationJob,
        *mut *mut *mut TurbofanCompilationJob,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairTurbofanCompilationJobPtrTurbofanCompilationJob = pair<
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
pub type PairDeoptimizationExit = pair<
    __deque_iterator<*mut DeoptimizationExit, *mut *mut DeoptimizationExit, *mut *mut *mut DeoptimizationExit>,
    bool,
>;

pub type PairStrHashNodeHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<*const i8, *const i8>>, bool>;

#[cfg(feature = "redline")]
pub type PairIdentifierHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*const ast::Identifier, *const ast::Identifier>>, bool>;

#[cfg(feature = "unittests")]
pub type PairHeapEntryHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*const HeapEntry, *const HeapEntry>>, bool>;

#[cfg(feature = "v8")]
pub type PairMemoryChunkHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>, bool>;

#[cfg(feature = "v8")]
pub type PairZoneHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<*const Zone, *const Zone>>, bool>;

#[cfg(feature = "v8")]
pub type PairCompilationDependencyHashConstIteratorBool =
    pair<__hash_const_iterator<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>, bool>;

#[cfg(feature = "v8")]
pub type PairCompilationDependencyHashConstIteratorCompilationDependency = pair<
    __hash_const_iterator<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>,
    __hash_const_iterator<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>,
>;

#[cfg(feature = "v8")]
pub type PairOperationHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*const Operation, *const Operation>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockHashNodeHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*const BasicBlock, *const BasicBlock>>, bool>;

#[cfg(feature = "v8")]
pub type PairDeoptFrameHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*const DeoptFrame, *const DeoptFrame>>, bool>;

#[cfg(feature = "v8")]
pub type PairVirtualObjectHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*const VirtualObject, *const VirtualObject>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairClassTypeHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*const ClassType, *const ClassType>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairMacroHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<*const Macro, *const Macro>>, bool>;

pub type PairI32PtrHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<*mut i32, *mut i32>>, bool>;

pub type PairI32HashNodeHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<i32, i32>>, bool>;

pub type PairIsizeHashNodeHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<isize, isize>>, bool>;

#[cfg(feature = "redline")]
pub type PairStatementHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut Statement, *mut Statement>>, bool>;

pub type PairStringHashNodeHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<string, string>>, bool>;

pub type PairU32HashNodeHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<u32, u32>>, bool>;

pub type PairUsizeHashNodeHashConstIteratorBool = pair<__hash_const_iterator<*mut __hash_node<usize, usize>>, bool>;

pub type PairUsizeHashNodeHashConstIteratorUsize =
    pair<__hash_const_iterator<*mut __hash_node<usize, usize>>, __hash_const_iterator<*mut __hash_node<usize, usize>>>;

#[cfg(feature = "shell")]
pub type PairDynamicImportDataHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut DynamicImportData, *mut DynamicImportData>>, bool>;

pub type PairTraceStateObserverHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>, bool>;

#[cfg(feature = "v8")]
pub type PairAllocationObserverHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut AllocationObserver, *mut AllocationObserver>>, bool>;

#[cfg(feature = "v8")]
pub type PairCodeEntryHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>, bool>;

pub type PairInlineCacheStateHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<InlineCacheState, InlineCacheState>>, bool>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairIsolateHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<*mut Isolate, *mut Isolate>>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>, bool>;

#[cfg(feature = "v8")]
pub type PairObjectHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<TaggedObject, TaggedObject>>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeHashNodeHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<*mut Node, *mut Node>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexHashNodeHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<OpIndex, OpIndex>>, bool>;

#[cfg(feature = "v8")]
pub type PairInlinedAllocationHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut InlinedAllocation, *mut InlinedAllocation>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairBlockHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut cfg::Block, *mut cfg::Block>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairBuiltinPointerTypeHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<BuiltinPointerType, BuiltinPointerType>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairUnionTypeHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<UnionType, UnionType>>, bool>;

#[cfg(feature = "unittests")]
pub type PairMockJobHandleHashConstIterator_2 =
    pair<__hash_const_iterator<*mut __hash_node<*mut MockPlatformMockJobHandle, *mut MockPlatformMockJobHandle>>, bool>;

#[cfg(feature = "unittests")]
pub type PairMockJobHandleHashConstIterator = pair<
    __hash_const_iterator<
        *mut __hash_node<
            *mut streaming_compilation_unittest::MockPlatformMockJobHandle,
            *mut streaming_compilation_unittest::MockPlatformMockJobHandle,
        >,
    >,
    bool,
>;

#[cfg(feature = "unittests")]
pub type PairCanonicalTypeIndexHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>, bool>;

#[cfg(feature = "v8")]
pub type PairNativeModuleHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut NativeModule, *mut NativeModule>>, bool>;

#[cfg(feature = "v8")]
pub type PairCanonicalGroupHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<CanonicalGroup, CanonicalGroup>>, bool>;

#[cfg(feature = "v8")]
pub type PairCanonicalSingletonGroupHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<CanonicalSingletonGroup, CanonicalSingletonGroup>>, bool>;

#[cfg(feature = "v8")]
pub type PairWasmCodeHashNodeHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut WasmCode, *mut WasmCode>>, bool>;

#[cfg(feature = "v8")]
pub type PairWeakPtrHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<*mut WeakPtr, *mut WeakPtr>>, bool>;

#[cfg(feature = "v8")]
pub type PairString16HashNodeHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<String16, String16>>, bool>;

pub type PairVoidHashNodeHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut rt::c_void, *mut rt::c_void>>, bool>;

pub type PairStrHashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<*const i8, *const i8>>, bool>;

#[cfg(feature = "redline")]
pub type PairIdentifierHashIterator =
    pair<__hash_iterator<*mut __hash_node<*const ast::Identifier, *const ast::Identifier>>, bool>;

#[cfg(feature = "unittests")]
pub type PairHeapEntryHashIterator = pair<__hash_iterator<*mut __hash_node<*const HeapEntry, *const HeapEntry>>, bool>;

#[cfg(feature = "v8")]
pub type PairMemoryChunkHashIterator =
    pair<__hash_iterator<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>, bool>;

#[cfg(feature = "v8")]
pub type PairZoneHashIterator = pair<__hash_iterator<*mut __hash_node<*const Zone, *const Zone>>, bool>;

#[cfg(feature = "v8")]
pub type PairCompilationDependencyHashIterator =
    pair<__hash_iterator<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>, bool>;

#[cfg(feature = "v8")]
pub type PairOperationHashIterator = pair<__hash_iterator<*mut __hash_node<*const Operation, *const Operation>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockHashNodeHashIterator =
    pair<__hash_iterator<*mut __hash_node<*const BasicBlock, *const BasicBlock>>, bool>;

#[cfg(feature = "v8")]
pub type PairDeoptFrameHashIterator =
    pair<__hash_iterator<*mut __hash_node<*const DeoptFrame, *const DeoptFrame>>, bool>;

#[cfg(feature = "v8")]
pub type PairVirtualObjectHashIterator =
    pair<__hash_iterator<*mut __hash_node<*const VirtualObject, *const VirtualObject>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairClassTypeHashIterator = pair<__hash_iterator<*mut __hash_node<*const ClassType, *const ClassType>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairMacroHashIterator = pair<__hash_iterator<*mut __hash_node<*const Macro, *const Macro>>, bool>;

pub type PairI32PtrHashIterator = pair<__hash_iterator<*mut __hash_node<*mut i32, *mut i32>>, bool>;

pub type PairI32HashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<i32, i32>>, bool>;

pub type PairIsizeHashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<isize, isize>>, bool>;

#[cfg(feature = "redline")]
pub type PairStatementHashIterator = pair<__hash_iterator<*mut __hash_node<*mut Statement, *mut Statement>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockHashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeNodeBase, PairBasicBlockConstNodeBase>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockHashValueType_2 = pair<
    __hash_iterator<*mut __hash_node<HashValueTypeGeneratorSplitEdge, PairBasicBlockConstGeneratorSplitEdge>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairWasmCodeHashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>, bool>;

#[cfg(feature = "v8")]
pub type PairPageMemoryRegionHashIterator =
    pair<__hash_iterator<*mut __hash_node<HashValueTypePageMemoryRegion, PairPageMemoryRegionConst>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueType_2 = pair<
    __hash_iterator<*mut __hash_node<HashValueTypeV8ConsoleMessageStorage, PairI32ConstV8ConsoleMessageStorage>>,
    bool,
>;

pub type PairI32HashValueType_3 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeI32VectorI32, PairI32ConstI32Vector>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueType_4 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeSampler, PairI32ConstSampler>>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringHashValueType = pair<
    __hash_iterator<*mut __hash_node<HashValueTypeCrashKeyStoreEntry, PairStringBasicStringCrashKeyStoreEntry>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairStringHashValueType_2 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeFlag, PairStringBasicStringFlag>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringHashValueType_3 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>, bool>;

pub type PairU32HashValueType = pair<__hash_iterator<*mut __hash_node<HashValueTypeU32, PairU32ConstU32>>, bool>;

pub type PairU32HashValueType_2 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeUsizeU32, PairU32ConstUsize>>, bool>;

pub type PairUsizeHashValueType = pair<__hash_iterator<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>, bool>;

pub type PairUsizeHashValueType_2 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeUsizeUsize, PairUsizeConstUsize>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasePageHashIterator =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>, bool>;

#[cfg(feature = "v8")]
pub type PairIsolateHashIteratorHashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeIsolateInfo, PairIsolateConstIsolateInfo>>, bool>;

#[cfg(feature = "v8")]
pub type PairMutablePageHashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>, bool>;

#[cfg(feature = "v8")]
pub type PairSamplingHeapProfilerSampleHashIterator = pair<
    __hash_iterator<*mut __hash_node<HashValueTypeSamplingHeapProfilerSample, PairSamplingHeapProfilerSampleConst>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairBytecodeHashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>, bool>;

#[cfg(feature = "v8")]
pub type PairAsyncCompileJobHashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeAsyncCompileJob, PairAsyncCompileJobConst>>, bool>;

#[cfg(feature = "v8")]
pub type PairNativeModuleHashIteratorHashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>, bool>;

#[cfg(feature = "v8")]
pub type PairNativeModuleHashIteratorHashValueType_2 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>>, bool>;

#[cfg(feature = "v8")]
pub type PairNativeModuleHashIteratorHashValueType_3 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeWasmCode, PairNativeModuleConstWasmCode>>, bool>;

#[cfg(feature = "v8")]
pub type PairString16HashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeValue, PairString16ConstValue>>, bool>;

#[cfg(feature = "v8")]
pub type PairString16HashValueType_2 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeI32VectorString16, PairString16ConstI32>>, bool>;

pub type PairStringHashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<string, string>>, bool>;

pub type PairU32HashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<u32, u32>>, bool>;

pub type PairUsizeHashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<usize, usize>>, bool>;

#[cfg(feature = "shell")]
pub type PairDynamicImportDataHashIterator =
    pair<__hash_iterator<*mut __hash_node<*mut DynamicImportData, *mut DynamicImportData>>, bool>;

pub type PairTraceStateObserverHashIterator =
    pair<__hash_iterator<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>, bool>;

#[cfg(feature = "v8")]
pub type PairAllocationObserverHashIterator =
    pair<__hash_iterator<*mut __hash_node<*mut AllocationObserver, *mut AllocationObserver>>, bool>;

#[cfg(feature = "v8")]
pub type PairCodeEntryHashIterator = pair<__hash_iterator<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>, bool>;

pub type PairInlineCacheStateHashIterator =
    pair<__hash_iterator<*mut __hash_node<InlineCacheState, InlineCacheState>>, bool>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairIsolateHashIteratorHashNode = pair<__hash_iterator<*mut __hash_node<*mut Isolate, *mut Isolate>>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectHashIterator = pair<__hash_iterator<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>, bool>;

#[cfg(feature = "v8")]
pub type PairObjectHashIterator = pair<__hash_iterator<*mut __hash_node<TaggedObject, TaggedObject>>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeHashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<*mut Node, *mut Node>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexHashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<OpIndex, OpIndex>>, bool>;

#[cfg(feature = "v8")]
pub type PairInlinedAllocationHashIterator =
    pair<__hash_iterator<*mut __hash_node<*mut InlinedAllocation, *mut InlinedAllocation>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairBlockHashIterator = pair<__hash_iterator<*mut __hash_node<*mut cfg::Block, *mut cfg::Block>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairBuiltinPointerTypeHashIterator =
    pair<__hash_iterator<*mut __hash_node<BuiltinPointerType, BuiltinPointerType>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairUnionTypeHashIterator = pair<__hash_iterator<*mut __hash_node<UnionType, UnionType>>, bool>;

#[cfg(feature = "unittests")]
pub type PairMockJobHandleHashIterator_2 =
    pair<__hash_iterator<*mut __hash_node<*mut MockPlatformMockJobHandle, *mut MockPlatformMockJobHandle>>, bool>;

#[cfg(feature = "unittests")]
pub type PairMockJobHandleHashIterator = pair<
    __hash_iterator<
        *mut __hash_node<
            *mut streaming_compilation_unittest::MockPlatformMockJobHandle,
            *mut streaming_compilation_unittest::MockPlatformMockJobHandle,
        >,
    >,
    bool,
>;

#[cfg(feature = "unittests")]
pub type PairCanonicalTypeIndexHashIterator =
    pair<__hash_iterator<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>, bool>;

#[cfg(feature = "v8")]
pub type PairNativeModuleHashIteratorHashNode =
    pair<__hash_iterator<*mut __hash_node<*mut NativeModule, *mut NativeModule>>, bool>;

#[cfg(feature = "v8")]
pub type PairCanonicalGroupHashIterator = pair<__hash_iterator<*mut __hash_node<CanonicalGroup, CanonicalGroup>>, bool>;

#[cfg(feature = "v8")]
pub type PairCanonicalSingletonGroupHashIterator =
    pair<__hash_iterator<*mut __hash_node<CanonicalSingletonGroup, CanonicalSingletonGroup>>, bool>;

#[cfg(feature = "v8")]
pub type PairWasmCodeHashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<*mut WasmCode, *mut WasmCode>>, bool>;

#[cfg(feature = "v8")]
pub type PairWeakPtrHashIterator = pair<__hash_iterator<*mut __hash_node<*mut WeakPtr, *mut WeakPtr>>, bool>;

#[cfg(feature = "v8")]
pub type PairString16HashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<String16, String16>>, bool>;

pub type PairVoidHashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<*mut rt::c_void, *mut rt::c_void>>, bool>;

#[cfg(feature = "v8")]
pub type PairWasmCodeHashValueTypeHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>>, bool>;

#[cfg(feature = "v8")]
pub type PairPageMemoryRegionHashMapIterator = pair<
    __hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypePageMemoryRegion, PairPageMemoryRegionConst>>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashMapIterator = pair<
    __hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashMapIterator_2 = pair<
    __hash_map_iterator<
        __hash_iterator<*mut __hash_node<HashValueTypeV8ConsoleMessageStorage, PairI32ConstV8ConsoleMessageStorage>>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashMapIterator_3 =
    pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypeSampler, PairI32ConstSampler>>>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringHashValueTypeHashMapIteratorBool = pair<
    __hash_map_iterator<
        __hash_iterator<*mut __hash_node<HashValueTypeCrashKeyStoreEntry, PairStringBasicStringCrashKeyStoreEntry>>,
    >,
    bool,
>;

#[cfg(feature = "shell")]
pub type PairStringHashValueTypeHashMapIteratorString = pair<
    __hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>,
    __hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>,
>;

pub type PairU32HashValueTypeHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypeU32, PairU32ConstU32>>>, bool>;

pub type PairUsizeHashValueTypeHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasePageHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>>, bool>;

#[cfg(feature = "v8")]
pub type PairIsolateHashMapIteratorBool = pair<
    __hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypeIsolateInfo, PairIsolateConstIsolateInfo>>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairIsolateHashMapIteratorIsolate = pair<
    __hash_map_iterator<__hash_iterator<*mut HashNodeCpuProfiler>>,
    __hash_map_iterator<__hash_iterator<*mut HashNodeCpuProfiler>>,
>;

#[cfg(feature = "v8")]
pub type PairSamplingHeapProfilerSampleHashMapIterator = pair<
    __hash_map_iterator<
        __hash_iterator<*mut __hash_node<HashValueTypeSamplingHeapProfilerSample, PairSamplingHeapProfilerSampleConst>>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairNativeModuleHashMapIterator = pair<
    __hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>>,
    bool,
>;

pub type PairU16TreeConstIterator = pair<__tree_const_iterator<u16, *mut __tree_node_2<u16>>, bool>;

#[cfg(feature = "unittests")]
pub type PairCopyAssignableTreeConstIterator = pair<
    __tree_const_iterator<*const CopyAssignable, *mut __tree_node<*const CopyAssignable, *const CopyAssignable>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairMemoryChunkTreeConstIterator =
    pair<__tree_const_iterator<*const MemoryChunk, *mut __tree_node<*const MemoryChunk, *const MemoryChunk>>, bool>;

#[cfg(feature = "unittests")]
pub type PairMoveAssignableTreeConstIterator = pair<
    __tree_const_iterator<*const MoveAssignable, *mut __tree_node<*const MoveAssignable, *const MoveAssignable>>,
    bool,
>;

#[cfg(feature = "unittests")]
pub type PairNotAssignableTreeConstIterator = pair<
    __tree_const_iterator<*const NotAssignable, *mut __tree_node<*const NotAssignable, *const NotAssignable>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairAstModuleRequestTreeConstIterator = pair<
    __tree_const_iterator<*const AstModuleRequest, *mut __tree_node<*const AstModuleRequest, *const AstModuleRequest>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairBlockTreeConstIterator =
    pair<__tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairItemTreeConstIterator =
    pair<__tree_const_iterator<*const Item, *mut __tree_node<*const Item, *const Item>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairTypeTreeConstIterator =
    pair<__tree_const_iterator<*const Type, *mut __tree_node<*const Type, *const Type>>, bool>;

#[cfg(feature = "unittests")]
pub type PairBasePageTreeConstIterator =
    pair<__tree_const_iterator<*mut BasePage, *mut __tree_node<*mut BasePage, *mut BasePage>>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectHeaderTreeConstIterator = pair<
    __tree_const_iterator<*mut HeapObjectHeader, *mut __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairWeakCallbackItemTreeConstIterator =
    pair<__tree_const_iterator<WeakCallbackItem, *mut __tree_node<WeakCallbackItem, WeakCallbackItem>>, bool>;

pub type PairF64TreeConstIterator = pair<__tree_const_iterator<f64, *mut __tree_node<f64, f64>>, bool>;

pub type PairF32TreeConstIterator = pair<__tree_const_iterator<f32, *mut __tree_node_2<f32>>, bool>;

pub type PairI32TreeConstIteratorBool = pair<__tree_const_iterator<i32, *mut __tree_node_2<i32>>, bool>;

pub type PairI32TreeConstIteratorI32 =
    pair<__tree_const_iterator<i32, *mut __tree_node_2<i32>>, __tree_const_iterator<i32, *mut __tree_node_2<i32>>>;

pub type PairI64TreeConstIterator = pair<__tree_const_iterator<i64, *mut __tree_node<i64, i64>>, bool>;

pub type PairIsizeTreeConstIterator = pair<__tree_const_iterator<isize, *mut __tree_node<isize, isize>>, bool>;

#[cfg(feature = "unittests")]
pub type PairRuneRangeTreeConstIterator = pair<__tree_const_iterator<RuneRange, *mut __tree_node_2<RuneRange>>, bool>;

pub type PairI16TreeConstIterator = pair<__tree_const_iterator<i16, *mut __tree_node_2<i16>>, bool>;

pub type PairI8TreeConstIterator = pair<__tree_const_iterator<i8, *mut __tree_node_2<i8>>, bool>;

#[cfg(feature = "unittests")]
pub type PairAstRawStringTreeConstIterator = pair<
    __tree_const_iterator<
        __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        *mut TreeNodeSourceTextModuleDescriptorEntry_2,
    >,
    __tree_const_iterator<
        __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        *mut TreeNodeSourceTextModuleDescriptorEntry_2,
    >,
>;

#[cfg(feature = "torque_base")]
pub type PairTorqueMacroTreeConstIterator =
    pair<__tree_const_iterator<pair<*mut TorqueMacro, SourceId>, *mut TreeNodeSourceIdTorqueMacro>, bool>;

pub type PairStringTreeConstIterator = pair<__tree_const_iterator<string, *mut __tree_node<string, string>>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodeTupleTreeConstIterator =
    pair<__tree_const_iterator<TupleValueNode, *mut __tree_node<TupleValueNode, TupleValueNode>>, bool>;

#[cfg(feature = "testing")]
pub type PairExpectationTreeConstIterator =
    pair<__tree_const_iterator<Expectation, *mut __tree_node<Expectation, Expectation>>, bool>;

#[cfg(feature = "testing")]
pub type PairUntypedFunctionMockerBaseTreeConstIterator = pair<
    __tree_const_iterator<
        *mut UntypedFunctionMockerBase,
        *mut __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>,
    >,
    bool,
>;

pub type PairU8TreeConstIterator = pair<__tree_const_iterator<u8, *mut __tree_node_2<u8>>, bool>;

pub type PairU32TreeConstIterator = pair<__tree_const_iterator<u32, *mut __tree_node_2<u32>>, bool>;

pub type PairU64TreeConstIterator = pair<__tree_const_iterator<u64, *mut __tree_node<u64, u64>>, bool>;

pub type PairUsizeTreeConstIterator = pair<__tree_const_iterator<usize, *mut __tree_node<usize, usize>>, bool>;

pub type PairRegionAllocatorRegionTreeConstIterator = pair<
    __tree_const_iterator<
        *mut RegionAllocatorRegion,
        *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairElementsKindTreeConstIterator =
    pair<__tree_const_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>, bool>;

#[cfg(feature = "unittests")]
pub type PairNormalPageTreeConstIterator =
    pair<__tree_const_iterator<*mut NormalPage, *mut __tree_node<*mut NormalPage, *mut NormalPage>>, bool>;

#[cfg(feature = "unittests")]
pub type PairSmiTreeConstIterator =
    pair<__tree_const_iterator<TaggedSmi, *mut __tree_node<TaggedSmi, TaggedSmi>>, bool>;

#[cfg(feature = "v8")]
pub type PairVariablePtrTreeConstIterator =
    pair<__tree_const_iterator<*mut Variable, *mut __tree_node<*mut Variable, *mut Variable>>, bool>;

#[cfg(feature = "v8")]
pub type PairCodeAssemblerVariableImplTreeConstIterator = pair<
    __tree_const_iterator<
        *mut CodeAssemblerVariableImpl,
        *mut __tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairInstructionOperandTreeConstIterator =
    pair<__tree_const_iterator<InstructionOperand, *mut __tree_node<InstructionOperand, InstructionOperand>>, bool>;

#[cfg(feature = "v8")]
pub type PairJSInliningHeuristicCandidateTreeConstIterator = pair<
    __tree_const_iterator<
        JSInliningHeuristicCandidate,
        *mut __tree_node<JSInliningHeuristicCandidate, JSInliningHeuristicCandidate>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairNodeTreeConstIterator =
    pair<__tree_const_iterator<*mut Node, *mut __tree_node<*mut Node, *mut Node>>, bool>;

#[cfg(feature = "v8")]
pub type PairRpoNumberTreeConstIterator = pair<__tree_const_iterator<RpoNumber, *mut __tree_node_2<RpoNumber>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexTreeConstIterator = pair<__tree_const_iterator<OpIndex, *mut __tree_node_2<OpIndex>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockTreeConstIterator =
    pair<__tree_const_iterator<*mut BasicBlock, *mut __tree_node<*mut BasicBlock, *mut BasicBlock>>, bool>;

#[cfg(feature = "v8")]
pub type PairInlinedAllocationTreeConstIterator = pair<
    __tree_const_iterator<*mut InlinedAllocation, *mut __tree_node<*mut InlinedAllocation, *mut InlinedAllocation>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairPropertyKeyTreeConstIterator =
    pair<__tree_const_iterator<PropertyKey, *mut __tree_node<PropertyKey, PropertyKey>>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodeTreeConstIterator =
    pair<__tree_const_iterator<*mut ValueNode, *mut __tree_node<*mut ValueNode, *mut ValueNode>>, bool>;

#[cfg(feature = "unittests")]
pub type PairNodeTreeConstIterator_2 = pair<
    __tree_const_iterator<*mut regexp_nodes::Node, *mut __tree_node<*mut regexp_nodes::Node, *mut regexp_nodes::Node>>,
    bool,
>;

#[cfg(feature = "torque_base")]
pub type PairCppIncludeTreeConstIterator =
    pair<__tree_const_iterator<CppInclude, *mut __tree_node<CppInclude, CppInclude>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairSourceIdTreeConstIterator = pair<__tree_const_iterator<SourceId, *mut __tree_node_2<SourceId>>, bool>;

pub type PairVoidTreeConstIterator =
    pair<__tree_const_iterator<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>>, bool>;

pub type PairU16TreeIterator = pair<__tree_iterator<u16, *mut __tree_node_2<u16>>, bool>;

#[cfg(feature = "unittests")]
pub type PairCopyAssignableTreeIterator =
    pair<__tree_iterator<*const CopyAssignable, *mut __tree_node<*const CopyAssignable, *const CopyAssignable>>, bool>;

#[cfg(feature = "v8")]
pub type PairMemoryChunkTreeIterator =
    pair<__tree_iterator<*const MemoryChunk, *mut __tree_node<*const MemoryChunk, *const MemoryChunk>>, bool>;

#[cfg(feature = "unittests")]
pub type PairMoveAssignableTreeIterator =
    pair<__tree_iterator<*const MoveAssignable, *mut __tree_node<*const MoveAssignable, *const MoveAssignable>>, bool>;

#[cfg(feature = "unittests")]
pub type PairNotAssignableTreeIterator =
    pair<__tree_iterator<*const NotAssignable, *mut __tree_node<*const NotAssignable, *const NotAssignable>>, bool>;

#[cfg(feature = "v8")]
pub type PairAstModuleRequestTreeIterator = pair<
    __tree_iterator<*const AstModuleRequest, *mut __tree_node<*const AstModuleRequest, *const AstModuleRequest>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairBlockTreeIterator =
    pair<__tree_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairItemTreeIterator = pair<__tree_iterator<*const Item, *mut __tree_node<*const Item, *const Item>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairTypeTreeIterator = pair<__tree_iterator<*const Type, *mut __tree_node<*const Type, *const Type>>, bool>;

#[cfg(feature = "unittests")]
pub type PairBasePageTreeIterator =
    pair<__tree_iterator<*mut BasePage, *mut __tree_node<*mut BasePage, *mut BasePage>>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectHeaderTreeIterator =
    pair<__tree_iterator<*mut HeapObjectHeader, *mut __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>>, bool>;

#[cfg(feature = "v8")]
pub type PairWeakCallbackItemTreeIterator =
    pair<__tree_iterator<WeakCallbackItem, *mut __tree_node<WeakCallbackItem, WeakCallbackItem>>, bool>;

pub type PairF64TreeIterator = pair<__tree_iterator<f64, *mut __tree_node<f64, f64>>, bool>;

pub type PairF32TreeIterator = pair<__tree_iterator<f32, *mut __tree_node_2<f32>>, bool>;

pub type PairI32TreeIterator = pair<__tree_iterator<i32, *mut __tree_node_2<i32>>, bool>;

pub type PairI64TreeIterator = pair<__tree_iterator<i64, *mut __tree_node<i64, i64>>, bool>;

pub type PairIsizeTreeIterator = pair<__tree_iterator<isize, *mut __tree_node<isize, isize>>, bool>;

#[cfg(feature = "unittests")]
pub type PairRuneRangeTreeIterator = pair<__tree_iterator<RuneRange, *mut __tree_node_2<RuneRange>>, bool>;

pub type PairI16TreeIterator = pair<__tree_iterator<i16, *mut __tree_node_2<i16>>, bool>;

pub type PairI8TreeIterator = pair<__tree_iterator<i8, *mut __tree_node_2<i8>>, bool>;

pub type PairStringValueTypeStringBasicString =
    pair<__tree_iterator<__value_type<string, string>, *mut TreeNodeStringConst>, bool>;

#[cfg(feature = "v8")]
pub type PairStringValueTypeMeasureUnit =
    pair<__tree_iterator<__value_type<string, MeasureUnit>, *mut TreeNodeMeasureUnit>, bool>;

#[cfg(feature = "v8")]
pub type PairStrValueType =
    pair<__tree_iterator<__value_type<*const u8, *mut PageMemoryRegion>, *mut TreeNodePageMemoryRegion>, bool>;

#[cfg(feature = "v8")]
pub type PairAstRawStringTreeIterator = pair<
    __tree_iterator<
        __value_type<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
        *mut TreeNodeSourceTextModuleDescriptorEntry,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairAstRawStringTreeIterator_2 = pair<
    __tree_iterator<
        __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        *mut TreeNodeSourceTextModuleDescriptorEntry_2,
    >,
    bool,
>;

#[cfg(feature = "torque_base")]
pub type PairExternMacro =
    pair<__tree_iterator<__value_type<*const ExternMacro, string>, *mut TreeNodeStringBasicStringExternMacro>, bool>;

pub type PairVoidPtr = pair<__tree_iterator<__value_type<*mut *const rt::c_void, *mut u8>, *mut TreeNodeU8Ptr>, bool>;

#[cfg(feature = "cctest")]
pub type PairVoidValueTypeCodeEventEntry =
    pair<__tree_iterator<__value_type<*const rt::c_void, CodeEventEntry>, *mut TreeNodeCodeEventEntry>, bool>;

#[cfg(feature = "testing")]
pub type PairVoidValueTypeMockObjectState =
    pair<__tree_iterator<__value_type<*const rt::c_void, MockObjectState>, *mut TreeNodeMockObjectState>, bool>;

pub type PairF64ValueType = pair<__tree_iterator<__value_type<f64, u32>, *mut TreeNodeU32F64>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeOsrScopeState =
    pair<__tree_iterator<__value_type<i32, OsrScopeState>, *mut TreeNodeOsrScopeState>, bool>;

#[cfg(feature = "benchmarks")]
pub type PairI32ValueTypePerFamilyRunReports =
    pair<__tree_iterator<__value_type<i32, PerFamilyRunReports>, *mut TreeNodePerFamilyRunReports>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeStackSegment =
    pair<__tree_iterator<__value_type<i32, StackSegment>, *mut TreeNodeStackSegment>, bool>;

pub type PairI32ValueTypeI32 = pair<__tree_iterator<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>, bool>;

pub type PairI32ValueTypeString =
    pair<__tree_iterator<__value_type<i32, string>, *mut TreeNodeStringBasicStringI32>, bool>;

pub type PairI32ValueTypeI32UnorderedSet =
    pair<__tree_iterator<__value_type<i32, UnorderedSetI32EqualTo>, *mut TreeNodeI32UnorderedSet>, bool>;

#[cfg(feature = "testing")]
pub type PairI32ValueTypeContext =
    pair<__tree_iterator<__value_type<i32, VectorContextGlobal>, *mut TreeNodeContext>, bool>;

pub type PairI32ValueTypeU32 = pair<__tree_iterator<__value_type<i32, u32>, *mut TreeNodeU32I32>, bool>;

pub type PairI32ValueTypeUsize = pair<__tree_iterator<__value_type<i32, usize>, *mut TreeNodeUsizeI32>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeCaseClause =
    pair<__tree_iterator<__value_type<i32, *mut CaseClause>, *mut TreeNodeCaseClause>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeJumpInfo = pair<__tree_iterator<__value_type<i32, JumpInfo>, *mut TreeNodeJumpInfo>, bool>;

#[cfg(feature = "unittests")]
pub type PairI32ValueTypeMutablePage =
    pair<__tree_iterator<__value_type<i32, *mut MutablePage>, *mut TreeNodeMutablePage>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeBasicBlock =
    pair<__tree_iterator<__value_type<i32, *mut schedule::BasicBlock>, *mut TreeNodeBasicBlock>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeBytecodeGraphBuilderEnvironment = pair<
    __tree_iterator<
        __value_type<i32, *mut BytecodeGraphBuilderEnvironment>,
        *mut TreeNodeBytecodeGraphBuilderEnvironment,
    >,
    bool,
>;

#[cfg(feature = "unittests")]
pub type PairI32ValueTypeConstant = pair<__tree_iterator<__value_type<i32, Constant>, *mut TreeNodeConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeInductionVariable =
    pair<__tree_iterator<__value_type<i32, *mut InductionVariable>, *mut TreeNodeInductionVariable>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypePhiMapValue =
    pair<__tree_iterator<__value_type<i32, *mut PhiMapValue>, *mut TreeNodePhiMapValue>, bool>;

#[cfg(feature = "unittests")]
pub type PairI32ValueTypeBlock = pair<__tree_iterator<__value_type<i32, *mut Block>, *mut TreeNodeBlock>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeContextScopeInfo =
    pair<__tree_iterator<__value_type<i32, ContextScopeInfo>, *mut TreeNodeContextScopeInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeInt32Constant =
    pair<__tree_iterator<__value_type<i32, *mut Int32Constant>, *mut TreeNodeInt32Constant>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeSmiConstant =
    pair<__tree_iterator<__value_type<i32, *mut SmiConstant>, *mut TreeNodeSmiConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeTaggedIndexConstant =
    pair<__tree_iterator<__value_type<i32, *mut TaggedIndexConstant>, *mut TreeNodeTaggedIndexConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypePerContextData =
    pair<__tree_iterator<__value_type<i32, V8ConsoleMessageStoragePerContextData>, *mut TreeNodePerContextData>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeV8InspectorSessionImpl =
    pair<__tree_iterator<__value_type<i32, *mut V8InspectorSessionImpl>, *mut TreeNodeV8InspectorSessionImpl>, bool>;

#[cfg(feature = "v8")]
pub type PairIsizeValueTypeProtocolPromiseHandler = pair<
    __tree_iterator<ValueTypeProtocolPromiseHandler, *mut __tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairIsizeValueTypeIntPtrConstant =
    pair<__tree_iterator<__value_type<isize, *mut IntPtrConstant>, *mut TreeNodeIntPtrConstant>, bool>;

#[cfg(feature = "shell")]
pub type PairStringPairValueTypeModule = pair<
    __tree_iterator<ValueTypeModuleString, *mut __tree_node<ValueTypeModuleString, PairStringPairConstModule>>,
    bool,
>;

#[cfg(feature = "shell")]
pub type PairStringPairValueTypeObject =
    pair<__tree_iterator<ValueTypeObject, *mut __tree_node<ValueTypeObject, PairStringPairConstObject>>, bool>;

#[cfg(feature = "shell")]
pub type PairStringPairValueTypeCachedData = pair<
    __tree_iterator<ValueTypeCachedData, *mut __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>,
    bool,
>;

#[cfg(feature = "shell")]
pub type PairWorkerValueType =
    pair<__tree_iterator<ValueTypeContext, *mut __tree_node<ValueTypeContext, PairWorkerConst>>, bool>;

#[cfg(feature = "cctest")]
pub type PairStringValueTypeCcTest =
    pair<__tree_iterator<__value_type<string, *mut CcTest>, *mut TreeNodeCcTest>, bool>;

#[cfg(feature = "benchmarks")]
pub type PairStringValueTypeCounterStat =
    pair<__tree_iterator<__value_type<string, CounterStat>, *mut TreeNodeCounterStat>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringValueTypeValue = pair<__tree_iterator<__value_type<string, value::Value>, *mut TreeNodeValue>, bool>;

#[cfg(feature = "benchmarks")]
pub type PairStringValueTypeCounter = pair<__tree_iterator<__value_type<string, Counter>, *mut TreeNodeCounter>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeJsonObject =
    pair<__tree_iterator<__value_type<string, *const JsonObject>, *mut TreeNodeJsonObject>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeAggregateType =
    pair<__tree_iterator<__value_type<string, *const AggregateType>, *mut TreeNodeAggregateType>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeClassType =
    pair<__tree_iterator<__value_type<string, *const ClassType>, *mut TreeNodeClassType>, bool>;

pub type PairStringValueTypeI32 = pair<__tree_iterator<__value_type<string, i32>, *mut TreeNodeI32String>, bool>;

pub type PairStringValueTypeStringMapUsize =
    pair<__tree_iterator<__value_type<string, MapUsizeString>, *mut TreeNodeStringMapUsize>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeStringMapSourcePosition =
    pair<__tree_iterator<__value_type<string, MapSourcePosition>, *mut TreeNodeStringMapSourcePosition>, bool>;

#[cfg(feature = "v8")]
pub type PairStringValueTypeCalendar =
    pair<__tree_iterator<ValueTypeCalendar, *mut __tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>, bool>;

#[cfg(feature = "v8")]
pub type PairStringValueTypeDateTimePatternGenerator = pair<
    __tree_iterator<
        ValueTypeDateTimePatternGenerator,
        *mut __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairStringValueTypeSimpleDateFormat = pair<
    __tree_iterator<
        ValueTypeSimpleDateFormat,
        *mut __tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>,
    >,
    bool,
>;

pub type PairStringValueTypeI32Vector =
    pair<__tree_iterator<__value_type<string, UniquePtrI32VectorDefaultDelete>, *mut TreeNodeI32Vector>, bool>;

pub type PairStringValueTypeSyncPointState = pair<
    __tree_iterator<
        ValueTypeSyncPointState,
        *mut __tree_node<ValueTypeSyncPointState, PairStringBasicStringSyncPointState>,
    >,
    bool,
>;

#[cfg(feature = "unittests")]
pub type PairStringValueTypeGcHistogram = pair<
    __tree_iterator<ValueTypeGcHistogram, *mut __tree_node<ValueTypeGcHistogram, PairStringBasicStringGcHistogram>>,
    bool,
>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeExternMacro = pair<
    __tree_iterator<ValueTypeExternMacro, *mut __tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>>,
    bool,
>;

#[cfg(feature = "redline")]
pub type PairStringValueTypeHit =
    pair<__tree_iterator<ValueTypeHit, *mut __tree_node<ValueTypeHit, PairStringBasicStringHit>>, bool>;

#[cfg(feature = "testing")]
pub type PairStringValueTypeTypeParameterizedTestSuiteInfo = pair<
    __tree_iterator<__value_type<string, TypeParameterizedTestSuiteInfo>, *mut TreeNodeTypeParameterizedTestSuiteInfo>,
    bool,
>;

pub type PairStringValueTypeUsize = pair<__tree_iterator<__value_type<string, usize>, *mut TreeNodeUsizeString>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringValueTypeExportSnapshot =
    pair<__tree_iterator<__value_type<string, ExportSnapshot>, *mut TreeNodeExportSnapshot>, bool>;

pub type PairStringValueTypeTimeTicks =
    pair<__tree_iterator<__value_type<string, TimeTicks>, *mut TreeNodeTimeTicks>, bool>;

#[cfg(feature = "v8")]
pub type PairStringValueTypeOrderedStats =
    pair<__tree_iterator<__value_type<string, OrderedStats>, *mut TreeNodeOrderedStats>, bool>;

#[cfg(feature = "v8")]
pub type PairStringValueTypePhaseStats =
    pair<__tree_iterator<__value_type<string, PhaseStats>, *mut TreeNodePhaseStats>, bool>;

#[cfg(feature = "cctest")]
pub type PairStringValueTypeSymbolInfo =
    pair<__tree_iterator<__value_type<string, SymbolInfo>, *mut TreeNodeSymbolInfo>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringValueTypeCapturedOperation =
    pair<__tree_iterator<__value_type<string, CapturedOperation>, *mut TreeNodeCapturedOperation>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeBitFieldStructDeclaration = pair<
    __tree_iterator<__value_type<string, *mut BitFieldStructDeclaration>, *mut TreeNodeBitFieldStructDeclaration>,
    bool,
>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeLocalValue =
    pair<__tree_iterator<__value_type<string, LocalValue>, *mut TreeNodeLocalValue>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeSourceId =
    pair<__tree_iterator<__value_type<string, SourceId>, *mut TreeNodeSourceIdString>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeSourcePosition =
    pair<__tree_iterator<__value_type<string, SourcePosition>, *mut TreeNodeSourcePosition>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeSymbol =
    pair<__tree_iterator<__value_type<string, Symbol>, *mut TreeNodeSymbolString>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeVisitResult =
    pair<__tree_iterator<__value_type<string, VisitResult>, *mut TreeNodeVisitResult>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeJsonValue =
    pair<__tree_iterator<__value_type<string, json::JsonValue>, *mut TreeNodeJsonValue>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringValueTypeCanonicalTypeIndex =
    pair<__tree_iterator<__value_type<string, CanonicalTypeIndex>, *mut TreeNodeCanonicalTypeIndex>, bool>;

pub type PairStringViewValueType =
    pair<__tree_iterator<__value_type<string_view, i32>, *mut TreeNodeI32StringView>, bool>;

#[cfg(feature = "v8")]
pub type PairSlotKindValueType =
    pair<__tree_iterator<ValueTypeI32, *mut __tree_node<ValueTypeI32, PairSlotKindConst>>, bool>;

#[cfg(feature = "testing")]
pub type PairU16ValueType =
    pair<__tree_iterator<ValueTypeModuleU16, *mut __tree_node<ValueTypeModuleU16, PairU16Const>>, bool>;

pub type PairU8ValueType = pair<__tree_iterator<__value_type<u8, u8>, *mut TreeNodeU8>, bool>;

pub type PairU32ValueTypeBool = pair<__tree_iterator<__value_type<u32, bool>, *mut TreeNodeBoolU32>, bool>;

pub type PairU32ValueTypeI32 = pair<__tree_iterator<__value_type<u32, i32>, *mut TreeNodeI32U32>, bool>;

#[cfg(feature = "mksnapshot")]
pub type PairU32ValueTypeRootIndex =
    pair<__tree_iterator<ValueTypeRootIndex, *mut __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>, bool>;

pub type PairU32ValueTypeString =
    pair<__tree_iterator<__value_type<u32, string>, *mut TreeNodeStringBasicStringU32>, bool>;

pub type PairU32ValueTypeU32PairU8 =
    pair<__tree_iterator<__value_type<u32, VectorU32PairU8>, *mut TreeNodeU32PairU8>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeU32PairCallTargetVector =
    pair<__tree_iterator<__value_type<u32, VectorU32PairCallTargetVector>, *mut TreeNodeU32PairCallTargetVector>, bool>;

pub type PairU32ValueTypeI8 =
    pair<__tree_iterator<__value_type<u32, VectorI8UniqueArray>, *mut TreeNodeI8UniqueArray>, bool>;

pub type PairU32ValueTypeU32 = pair<__tree_iterator<__value_type<u32, u32>, *mut TreeNodeU32U32>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeNodeObservation =
    pair<__tree_iterator<__value_type<u32, *mut NodeObservation>, *mut TreeNodeNodeObservation>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeUint32Constant =
    pair<__tree_iterator<__value_type<u32, *mut Uint32Constant>, *mut TreeNodeUint32Constant>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeMovableLabel =
    pair<__tree_iterator<__value_type<u32, MovableLabel>, *mut TreeNodeMovableLabel>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeNameMap = pair<__tree_iterator<__value_type<u32, NameMap>, *mut TreeNodeNameMap>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeCompilationPriority =
    pair<__tree_iterator<__value_type<u32, CompilationPriority>, *mut TreeNodeCompilationPriority>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeWireBytesRef =
    pair<__tree_iterator<__value_type<u32, WireBytesRef>, *mut TreeNodeWireBytesRef>, bool>;

pub type PairUsizeValueTypeBool =
    pair<__tree_iterator<__value_type<usize, bool>, *mut TreeNodeBoolUsizeValueType>, bool>;

#[cfg(feature = "redline")]
pub type PairUsizeValueTypeSignatureInfo =
    pair<__tree_iterator<__value_type<usize, SignatureInfo>, *mut TreeNodeSignatureInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeAllocationNode = pair<
    __tree_iterator<ValueTypeAllocationNode, *mut __tree_node<ValueTypeAllocationNode, PairUsizeConstAllocationNode>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeWasmCodeUniquePtr =
    pair<__tree_iterator<ValueTypeWasmCode, *mut __tree_node<ValueTypeWasmCode, PairUsizeConstWasmCode>>, bool>;

pub type PairUsizeValueTypeUsizeVector =
    pair<__tree_iterator<ValueTypeUsize, *mut __tree_node<ValueTypeUsize, PairUsizeConstUsize>>, bool>;

pub type PairUsizeValueTypeU32 = pair<__tree_iterator<__value_type<usize, u32>, *mut TreeNodeU32UsizeValueType>, bool>;

pub type PairUsizeValueTypeUsize = pair<__tree_iterator<__value_type<usize, usize>, *mut TreeNodeUsizeUsize>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeRangeStack =
    pair<__tree_iterator<__value_type<usize, RangeStack>, *mut TreeNodeRangeStack>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeUsizeValueType = pair<
    __tree_iterator<__value_type<usize, CodeEntryMapInfo>, *mut TreeNodeCodeEntryMapInfo>,
    __tree_iterator<__value_type<usize, CodeEntryMapInfo>, *mut TreeNodeCodeEntryMapInfo>,
>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeJitAllocation =
    pair<__tree_iterator<__value_type<usize, JitAllocation>, *mut TreeNodeJitAllocation>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeJitPage =
    pair<__tree_iterator<__value_type<usize, *mut JitPage>, *mut TreeNodeJitPage>, bool>;

pub type PairUsizeValueTypeWasmCodePointer =
    pair<__tree_iterator<__value_type<usize, WasmCodePointer>, *mut TreeNodeWasmCodePointer>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeFloat64Constant =
    pair<__tree_iterator<__value_type<usize, *mut Float64Constant>, *mut TreeNodeFloat64Constant>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeHeapConstant =
    pair<__tree_iterator<__value_type<usize, *mut HeapConstant>, *mut TreeNodeHeapConstantUsize>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeHoleyFloat64Constant =
    pair<__tree_iterator<__value_type<usize, *mut HoleyFloat64Constant>, *mut TreeNodeHoleyFloat64Constant>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeWasmCodePtr =
    pair<__tree_iterator<__value_type<usize, *mut WasmCode>, *mut TreeNodeWasmCode>, bool>;

#[cfg(feature = "shell")]
pub type PairIsolateTreeIteratorFunction =
    pair<__tree_iterator<ValueTypeFunction, *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>>, bool>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairIsolateTreeIteratorWasmCompileControls = pair<
    __tree_iterator<__value_type<*mut v8_isolate::Isolate, WasmCompileControls>, *mut TreeNodeWasmCompileControls>,
    bool,
>;

#[cfg(feature = "unittests")]
pub type PairUseCounterFeatureValueType =
    pair<__tree_iterator<__value_type<UseCounterFeature, i32>, *mut TreeNodeI32UseCounterFeature>, bool>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairIsolateTreeIteratorHeadAndTail =
    pair<__tree_iterator<__value_type<*mut Isolate, HeadAndTail>, *mut TreeNodeHeadAndTailIsolate>, bool>;

#[cfg(feature = "v8")]
pub type PairLabelValueType =
    pair<__tree_iterator<ValueTypeI32Vector, *mut __tree_node<ValueTypeI32Vector, PairLabelConst>>, bool>;

#[cfg(feature = "unittests")]
pub type PairMachineRepresentationValueTypeI32 =
    pair<__tree_iterator<__value_type<MachineRepresentation, i32>, *mut TreeNodeI32MachineRepresentation>, bool>;

#[cfg(feature = "unittests")]
pub type PairMachineRepresentationValueTypeAllocatedOperand = pair<
    __tree_iterator<
        ValueTypeAllocatedOperand,
        *mut __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>,
    >,
    bool,
>;

#[cfg(feature = "unittests")]
pub type PairMachineRepresentationValueTypeConstantOperand = pair<
    __tree_iterator<
        ValueTypeConstantOperand,
        *mut __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairRootIndex =
    pair<__tree_iterator<__value_type<RootIndex, *mut RootConstant>, *mut TreeNodeRootConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairSmiValueType = pair<__tree_iterator<__value_type<TaggedSmi, u32>, *mut TreeNodeU32Smi>, bool>;

#[cfg(feature = "v8")]
pub type PairZone = pair<__tree_iterator<__value_type<*mut Zone, usize>, *mut TreeNodeUsizeZone>, bool>;

#[cfg(feature = "v8")]
pub type PairZoneObject = pair<
    __tree_iterator<__value_type<*mut ZoneObject, *mut AstNodeSourceRanges>, *mut TreeNodeAstNodeSourceRanges>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairMoveKeyMigrateMovesDummy =
    pair<__tree_iterator<__value_type<MoveKey, MigrateMovesDummy>, *mut TreeNodeMigrateMovesDummy>, bool>;

#[cfg(feature = "v8")]
pub type PairMoveKeyUsize = pair<__tree_iterator<__value_type<MoveKey, usize>, *mut TreeNodeUsizeMoveKey>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockValueType =
    pair<__tree_iterator<__value_type<*mut schedule::BasicBlock, *mut Node>, *mut TreeNodeNodeBasicBlock>, bool>;

#[cfg(feature = "v8")]
pub type PairCodeAssemblerVariableImplValueTypeVector =
    pair<__tree_iterator<ValueTypeNode, *mut __tree_node<ValueTypeNode, PairCodeAssemblerVariableImplConst>>, bool>;

#[cfg(feature = "v8")]
pub type PairCodeAssemblerVariableImplValueType = pair<
    __tree_iterator<
        __value_type<*mut CodeAssemblerVariableImpl, *mut Node>,
        *mut TreeNodeNodeCodeAssemblerVariableImpl,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairHeapObjectRefHeapConstant =
    pair<__tree_iterator<__value_type<HeapObjectRef, *mut HeapConstant>, *mut TreeNodeHeapConstantHeapObjectRef>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectRefTrustedConstant =
    pair<__tree_iterator<__value_type<HeapObjectRef, *mut TrustedConstant>, *mut TreeNodeTrustedConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairInstructionOperandPtr =
    pair<__tree_iterator<__value_type<*mut InstructionOperand, *mut UsePosition>, *mut TreeNodeUsePosition>, bool>;

#[cfg(feature = "v8")]
pub type PairInstructionOperandValueTypeI32 =
    pair<__tree_iterator<__value_type<InstructionOperand, i32>, *mut TreeNodeI32InstructionOperand>, bool>;

#[cfg(feature = "unittests")]
pub type PairInstructionOperandValueTypeMachineRepresentation = pair<
    __tree_iterator<__value_type<InstructionOperand, MachineRepresentation>, *mut TreeNodeMachineRepresentation>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairInstructionOperandValueTypeAssessment =
    pair<__tree_iterator<__value_type<InstructionOperand, *mut Assessment>, *mut TreeNodeAssessment>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeValueTypeNodeVector =
    pair<__tree_iterator<__value_type<*mut Node, NodeVector>, *mut TreeNodeNodeVector>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeValueTypeFieldInfo =
    pair<__tree_iterator<__value_type<*mut Node, CsaLoadEliminationFieldInfo>, *mut TreeNodeFieldInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeValueTypeFieldInfo_2 =
    pair<__tree_iterator<__value_type<*mut Node, LoadEliminationFieldInfo>, *mut TreeNodeFieldInfo_2>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeValueTypeFieldOrElementValue =
    pair<__tree_iterator<__value_type<*mut Node, FieldOrElementValue>, *mut TreeNodeFieldOrElementValue>, bool>;

#[cfg(feature = "v8")]
pub type PairRpoNumberValueTypeBlockAssessments =
    pair<__tree_iterator<__value_type<RpoNumber, *mut BlockAssessments>, *mut TreeNodeBlockAssessments>, bool>;

#[cfg(feature = "v8")]
pub type PairRpoNumberValueTypeDelayedAssessments =
    pair<__tree_iterator<__value_type<RpoNumber, *mut DelayedAssessments>, *mut TreeNodeDelayedAssessments>, bool>;

#[cfg(feature = "v8")]
pub type PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy = pair<
    __tree_iterator<
        __value_type<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
        *mut TreeNodeChooseOneOfTwoPredecessorStatesDummy,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote = pair<
    __tree_iterator<
        __value_type<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
        *mut TreeNodeComputeStateFromManyPredecessorsVote,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairTopLevelLiveRangeI32 =
    pair<__tree_iterator<__value_type<*mut TopLevelLiveRange, i32>, *mut TreeNodeI32TopLevelLiveRange>, bool>;

#[cfg(feature = "v8")]
pub type PairTopLevelLiveRangeAllocatedOperand = pair<
    __tree_iterator<__value_type<*mut TopLevelLiveRange, *mut AllocatedOperand>, *mut TreeNodeAllocatedOperand>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairVariableValueType =
    pair<__tree_iterator<__value_type<escape_analysis::Variable, *mut Node>, *mut TreeNodeNodeVariable>, bool>;

#[cfg(feature = "unittests")]
pub type PairInterpreterStateKey = pair<
    __tree_iterator<__value_type<InterpreterStateKey, InterpreterStateKey>, *mut TreeNodeInterpreterStateKey>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairOpIndexValueTypeUsize =
    pair<__tree_iterator<__value_type<OpIndex, usize>, *mut TreeNodeUsizeOpIndex>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexValueTypeOpIndexMap =
    pair<__tree_iterator<ValueTypeOpIndex, *mut __tree_node<ValueTypeOpIndex, PairOpIndexConst>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexValueTypeOpIndex =
    pair<__tree_iterator<__value_type<OpIndex, OpIndex>, *mut TreeNodeOpIndex>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodeValueTypeBoundsCheckInfo =
    pair<__tree_iterator<__value_type<*mut ValueNode, BoundsCheckInfo>, *mut TreeNodeBoundsCheckInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodeValueTypeNodeUse = pair<
    __tree_iterator<__value_type<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse>, *mut TreeNodeNodeUse>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairValueNodeValueTypeRange =
    pair<__tree_iterator<__value_type<*mut ValueNode, Range>, *mut TreeNodeRange>, bool>;

#[cfg(feature = "torque_base")]
pub type PairInstanceTypeTreeValueType = pair<
    __tree_iterator<
        ValueTypeInstanceTypeTreeInstanceTypeTree,
        *mut __tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>,
    >,
    bool,
>;

#[cfg(feature = "torque_base")]
pub type PairDefinitionLocation = pair<
    __tree_iterator<__value_type<DefinitionLocation, string>, *mut TreeNodeStringBasicStringDefinitionLocation>,
    bool,
>;

#[cfg(feature = "torque_base")]
pub type PairSourceIdValueTypeSourceId =
    pair<__tree_iterator<__value_type<SourceId, SetSourceId>, *mut TreeNodeSourceIdSet>, bool>;

#[cfg(feature = "torque_base")]
pub type PairSourceIdValueTypeSourcePosition =
    pair<__tree_iterator<__value_type<SourceId, VectorSourcePosition>, *mut TreeNodeSourcePositionPair>, bool>;

#[cfg(feature = "torque_base")]
pub type PairSourceIdValueTypeDeclarable =
    pair<__tree_iterator<ValueTypeDeclarable, *mut __tree_node<ValueTypeDeclarable, PairSourceIdConst>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairSourceIdValueTypePerFileStreams =
    pair<__tree_iterator<__value_type<SourceId, PerFileStreams>, *mut TreeNodePerFileStreams>, bool>;

#[cfg(feature = "torque_base")]
pub type PairSourceIdValueTypePublishDiagnosticsNotification = pair<
    __tree_iterator<
        __value_type<SourceId, PublishDiagnosticsNotification>,
        *mut TreeNodePublishDiagnosticsNotification,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairNativeModuleCacheKeyValueType = pair<
    __tree_iterator<ValueTypeNativeModule, *mut __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>>,
    bool,
>;

#[cfg(feature = "testing")]
pub type PairWasmOpcode =
    pair<__tree_iterator<__value_type<WasmOpcode, MapU32I32Allocator>, *mut TreeNodeI32Map>, bool>;

#[cfg(feature = "v8")]
pub type PairString16ValueTypeDisassemblyCollectorImpl = pair<
    __tree_iterator<
        ValueTypeDisassemblyCollectorImpl,
        *mut __tree_node<ValueTypeDisassemblyCollectorImpl, PairString16ConstDisassemblyCollectorImpl>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairString16ValueTypeLocation =
    pair<__tree_iterator<ValueTypeLocation, *mut __tree_node<ValueTypeLocation, PairString16ConstLocation>>, bool>;

#[cfg(feature = "v8")]
pub type PairString16ValueTypeBreakpointInfo =
    pair<__tree_iterator<__value_type<String16, BreakpointInfo>, *mut TreeNodeBreakpointInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairVoidValueTypeHeadAndTail =
    pair<__tree_iterator<__value_type<*mut rt::c_void, HeadAndTail>, *mut TreeNodeHeadAndTailVoid>, bool>;

#[cfg(feature = "torque_base")]
pub type PairTorqueMacroTreeIterator =
    pair<__tree_iterator<pair<*mut TorqueMacro, SourceId>, *mut TreeNodeSourceIdTorqueMacro>, bool>;

pub type PairStringTreeIterator = pair<__tree_iterator<string, *mut __tree_node<string, string>>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodeTupleTreeIterator =
    pair<__tree_iterator<TupleValueNode, *mut __tree_node<TupleValueNode, TupleValueNode>>, bool>;

#[cfg(feature = "testing")]
pub type PairExpectationTreeIterator =
    pair<__tree_iterator<Expectation, *mut __tree_node<Expectation, Expectation>>, bool>;

#[cfg(feature = "testing")]
pub type PairUntypedFunctionMockerBaseTreeIterator = pair<
    __tree_iterator<
        *mut UntypedFunctionMockerBase,
        *mut __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>,
    >,
    bool,
>;

pub type PairU8TreeIterator = pair<__tree_iterator<u8, *mut __tree_node_2<u8>>, bool>;

pub type PairU32TreeIterator = pair<__tree_iterator<u32, *mut __tree_node_2<u32>>, bool>;

pub type PairU64TreeIterator = pair<__tree_iterator<u64, *mut __tree_node<u64, u64>>, bool>;

pub type PairUsizeTreeIterator = pair<__tree_iterator<usize, *mut __tree_node<usize, usize>>, bool>;

pub type PairAddressRegion = pair<__tree_iterator<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>, bool>;

pub type PairRegionAllocatorRegionTreeIterator = pair<
    __tree_iterator<
        *mut RegionAllocatorRegion,
        *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairElementsKindTreeIterator = pair<__tree_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>, bool>;

#[cfg(feature = "unittests")]
pub type PairNormalPageTreeIterator =
    pair<__tree_iterator<*mut NormalPage, *mut __tree_node<*mut NormalPage, *mut NormalPage>>, bool>;

#[cfg(feature = "unittests")]
pub type PairSmiTreeIterator = pair<__tree_iterator<TaggedSmi, *mut __tree_node<TaggedSmi, TaggedSmi>>, bool>;

#[cfg(feature = "v8")]
pub type PairVariablePtrTreeIterator =
    pair<__tree_iterator<*mut Variable, *mut __tree_node<*mut Variable, *mut Variable>>, bool>;

#[cfg(feature = "v8")]
pub type PairCodeAssemblerVariableImplTreeIterator = pair<
    __tree_iterator<
        *mut CodeAssemblerVariableImpl,
        *mut __tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairInstructionOperandTreeIterator =
    pair<__tree_iterator<InstructionOperand, *mut __tree_node<InstructionOperand, InstructionOperand>>, bool>;

#[cfg(feature = "v8")]
pub type PairJSInliningHeuristicCandidateTreeIterator = pair<
    __tree_iterator<
        JSInliningHeuristicCandidate,
        *mut __tree_node<JSInliningHeuristicCandidate, JSInliningHeuristicCandidate>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairLiveRange = pair<
    __tree_iterator<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>>,
    __tree_iterator<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>>,
>;

#[cfg(feature = "v8")]
pub type PairNodeTreeIterator = pair<__tree_iterator<*mut Node, *mut __tree_node<*mut Node, *mut Node>>, bool>;

#[cfg(feature = "v8")]
pub type PairRpoNumberTreeIterator = pair<__tree_iterator<RpoNumber, *mut __tree_node_2<RpoNumber>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexTreeIterator = pair<__tree_iterator<OpIndex, *mut __tree_node_2<OpIndex>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockTreeIterator =
    pair<__tree_iterator<*mut BasicBlock, *mut __tree_node<*mut BasicBlock, *mut BasicBlock>>, bool>;

#[cfg(feature = "v8")]
pub type PairInlinedAllocationTreeIterator = pair<
    __tree_iterator<*mut InlinedAllocation, *mut __tree_node<*mut InlinedAllocation, *mut InlinedAllocation>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairPropertyKeyTreeIterator =
    pair<__tree_iterator<PropertyKey, *mut __tree_node<PropertyKey, PropertyKey>>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodeTreeIterator =
    pair<__tree_iterator<*mut ValueNode, *mut __tree_node<*mut ValueNode, *mut ValueNode>>, bool>;

#[cfg(feature = "unittests")]
pub type PairNodeTreeIterator_2 = pair<
    __tree_iterator<*mut regexp_nodes::Node, *mut __tree_node<*mut regexp_nodes::Node, *mut regexp_nodes::Node>>,
    bool,
>;

#[cfg(feature = "torque_base")]
pub type PairCppIncludeTreeIterator = pair<__tree_iterator<CppInclude, *mut __tree_node<CppInclude, CppInclude>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairSourceIdTreeIterator = pair<__tree_iterator<SourceId, *mut __tree_node_2<SourceId>>, bool>;

#[cfg(feature = "v8")]
pub type PairString16TreeIterator = pair<__tree_iterator<String16, *mut __tree_node<String16, String16>>, bool>;

pub type PairVoidTreeIterator =
    pair<__tree_iterator<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>>, bool>;

#[cfg(feature = "redline")]
pub type PairBuilderSlotWrapIter =
    pair<__wrap_iter<*mut pair<BuilderSlot, *mut Statement>>, __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>>;

pub type PairUsizePairWrapIter = pair<__wrap_iter<*mut pair<usize, i32>>, __wrap_iter<*mut pair<usize, i32>>>;

#[cfg(feature = "v8")]
pub type PairPooledVirtualMemory =
    pair<move_iterator<__wrap_iter<*mut PooledVirtualMemory>>, move_iterator<__wrap_iter<*mut PooledVirtualMemory>>>;

#[cfg(feature = "v8")]
pub type PairPooledPage =
    pair<move_iterator<__wrap_iter<*mut PooledPage>>, move_iterator<__wrap_iter<*mut PooledPage>>>;

#[cfg(feature = "v8")]
pub type PairDeserializationUnitPtr =
    pair<move_iterator<__wrap_iter<*mut DeserializationUnit>>, move_iterator<__wrap_iter<*mut DeserializationUnit>>>;

#[cfg(feature = "v8")]
pub type PairUnpublishedWasmCode =
    pair<move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>, move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>>;

#[cfg(feature = "torque_base")]
pub type PairUsizePairPtr = pair<*mut *mut pair<pair<usize, *mut Symbol>, SetItem>, bool>;

#[cfg(feature = "v8")]
pub type PairPendingAssessment =
    pair<*mut *mut pair<*const PendingAssessment, i32>, *mut *mut pair<*const PendingAssessment, i32>>;

pub type PairI32Pair_2 = pair<*mut pair<i32, usize>, *mut pair<i32, usize>>;

#[cfg(feature = "v8")]
pub type PairI32Pair_3 = pair<*mut pair<i32, *mut maglev_ir::Node>, *mut pair<i32, *mut maglev_ir::Node>>;

#[cfg(feature = "v8")]
pub type PairI32PairPtr = pair<*mut *mut pair<i32, V8StackTraceId>, *mut *mut pair<i32, V8StackTraceId>>;

#[cfg(feature = "redline")]
pub type PairBuilderSlot = pair<*mut pair<BuilderSlot, *mut Statement>, *mut pair<BuilderSlot, *mut Statement>>;

#[cfg(feature = "v8")]
pub type PairValueNodePair = pair<*mut pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>, bool>;

pub type PairUsizePair_2 = pair<*mut pair<usize, i32>, *mut pair<usize, i32>>;

pub type PairUsizePairPtr_2 = pair<*mut *mut pair<usize, usize>, *mut *mut pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type PairInstanceType = pair<pair<InstanceType, InstanceType>, pair<u32, u32>>;

#[cfg(feature = "v8")]
pub type PairInstanceTypePtr = pair<*mut pair<InstanceType, MapRef>, *mut pair<InstanceType, MapRef>>;

#[cfg(feature = "v8")]
pub type PairStringTagged = pair<*mut *mut pair<Tagged<String>, i32>, *mut *mut pair<Tagged<String>, i32>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairFnPair_2 = pair<
    *mut pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
    *mut pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairFnPtr = pair<
    *mut *mut pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *mut *mut pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairFnPair_3 = pair<
    *mut pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *mut pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

pub type PairStringPtr = pair<reverse_iterator<__wrap_iter<*mut string>>, reverse_iterator<__wrap_iter<*mut string>>>;

#[cfg(feature = "v8")]
pub type PairI32PairReverseIterator = pair<
    reverse_iterator<*mut pair<i32, *mut maglev_ir::Node>>,
    reverse_iterator<*mut pair<i32, *mut maglev_ir::Node>>,
>;

#[cfg(feature = "redline")]
pub type PairBuilderSlotReverseIterator = pair<
    reverse_iterator<*mut pair<BuilderSlot, *mut Statement>>,
    reverse_iterator<*mut pair<BuilderSlot, *mut Statement>>,
>;

pub type PairUsizePairReverseIterator =
    pair<reverse_iterator<*mut pair<usize, i32>>, reverse_iterator<*mut pair<usize, i32>>>;

#[cfg(feature = "v8")]
pub type PairTaskRunner = pair<shared_ptr<TaskRunner>, unique_ptr<LogCodesTask, default_delete<LogCodesTask>>>;

pub type PairU8SpanU8 = pair<span<u8, *const u8>, span<u8, *const u8>>;

#[cfg(feature = "unittests")]
pub type PairU8SpanTestObject = pair<span<u8, *const u8>, unique_ptr<TestObject, default_delete<TestObject>>>;

#[cfg(feature = "v8")]
pub type PairU8SpanDomainDispatcher =
    pair<span<u8, *const u8>, unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>>;

pub type PairIdleTask = pair<
    *mut *mut unique_ptr<IdleTask, default_delete<IdleTask>>,
    *mut *mut unique_ptr<IdleTask, default_delete<IdleTask>>,
>;

#[cfg(feature = "shell")]
pub type PairSerializationData = pair<
    *mut unique_ptr<SerializationData, default_delete<SerializationData>>,
    *mut unique_ptr<SerializationData, default_delete<SerializationData>>,
>;

pub type PairTaskPtr =
    pair<*mut *mut unique_ptr<Task, default_delete<Task>>, *mut *mut unique_ptr<Task, default_delete<Task>>>;

pub type PairTaskUniquePtr =
    pair<*mut unique_ptr<Task, default_delete<Task>>, *mut unique_ptr<Task, default_delete<Task>>>;

pub type PairTask = pair<unique_ptr<Task, default_delete<Task>>, TimeTicks>;

#[cfg(feature = "v8")]
pub type PairBackingStore = pair<unique_ptr<BackingStore, default_delete<BackingStore>>, optional<MessageTemplate>>;

impl<T: Copy, _T2: Copy> pair<unique_ptr<T, default_delete<T>>, _T2> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        unique_ptr::<T, default_delete<T>>::destroy_2::<()>(&raw mut (*this).first);
    }
}

#[cfg(feature = "v8")]
pub type PairCpuProfile = pair<
    *mut unique_ptr<CpuProfile, default_delete<CpuProfile>>,
    *mut unique_ptr<CpuProfile, default_delete<CpuProfile>>,
>;

#[cfg(feature = "v8")]
pub type PairHeapSnapshot = pair<
    *mut unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>,
    *mut unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>,
>;

#[cfg(feature = "v8")]
pub type PairTurbofanCompilationJobUniquePtr = pair<
    *mut *mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    *mut *mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
>;

#[cfg(feature = "unittests")]
pub type PairMaglevCompilationInfo =
    pair<unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>, *mut Graph>;

#[cfg(feature = "v8")]
pub type PairDelayedEventBase = pair<
    *mut *mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>,
    *mut *mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>,
>;

#[cfg(feature = "v8")]
pub type PairCompilationEventCallback = pair<
    *mut unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>,
    *mut unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>,
>;

#[cfg(feature = "v8")]
pub type PairWasmCodePtr = pair<*mut unique_ptr<WasmCode, default_delete<WasmCode>>, bool>;

#[cfg(feature = "v8")]
pub type PairV8ConsoleMessage = pair<
    *mut *mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>,
    *mut *mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>,
>;

#[cfg(feature = "v8")]
pub type PairV8InspectorSessionInspectable = pair<
    *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
>;

pub type PairI32Vector = pair<vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>;

#[cfg(feature = "redline")]
pub type PairArgSpec =
    pair<*mut *mut vector<ArgSpec, allocator<ArgSpec>>, *mut *mut vector<ArgSpec, allocator<ArgSpec>>>;

pub type PairI8Vector = pair<vector<i8, allocator<i8>>, vector<i32, allocator<i32>>>;

pub type PairUsizeVector = pair<*mut vector<usize, allocator<usize>>, bool>;

#[cfg(feature = "v8")]
pub type PairDeserializationUnitVector = pair<
    *mut *mut vector<DeserializationUnit, allocator<DeserializationUnit>>,
    *mut *mut vector<DeserializationUnit, allocator<DeserializationUnit>>,
>;

#[cfg(feature = "v8")]
pub type PairWasmCodeVector =
    pair<vector<*mut WasmCode, allocator<*mut WasmCode>>, vector<WellKnownImport, allocator<WellKnownImport>>>;

#[cfg(not(feature = "libv8.so"))]
pub type PairFn = pair<Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>, *mut rt::c_void>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairFn_2 =
    pair<Option<unsafe fn(*mut v8_isolate::Isolate, *const Local<Value>, u16, *mut rt::c_void) -> u8>, *mut rt::c_void>;

#[cfg(feature = "shell")]
pub type PairIsolateConstFunction = pair<*mut v8_isolate::Isolate, pair<Global<Function>, Global<Context>>>;

#[cfg(feature = "v8")]
pub type PairBasePageConst =
    pair<*mut base_page::BasePage, unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>>;

#[cfg(feature = "v8")]
pub type PairSourceTextModule = pair<
    *mut *mut Handle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >,
    *mut *mut Handle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairIsolatePtrPooledVirtualMemory =
    pair<*mut Isolate, vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairIsolatePtrPooledPage = pair<*mut Isolate, vector<PooledPage, allocator<PooledPage>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairIsolateConstIsolateInfo = pair<*mut Isolate, unique_ptr<IsolateInfo, default_delete<IsolateInfo>>>;

#[cfg(feature = "v8")]
pub type PairLabelConst = pair<*mut Label, vector<i32, allocator<i32>>>;

#[cfg(feature = "v8")]
pub type PairMutablePage = pair<*mut MutablePage, unique_ptr<TypedSlots, default_delete<TypedSlots>>>;

#[cfg(feature = "v8")]
pub type PairSamplingHeapProfilerSampleConst = pair<
    *mut SamplingHeapProfilerSample,
    unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>,
>;

#[cfg(feature = "v8")]
pub type PairSegmentedTableSegment =
    pair<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>, FreelistHead<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type PairSegmentedTableSegment_2 = pair<
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    FreelistHead<ExternalPointerTableEntry, 536870912>,
>;

#[cfg(feature = "v8")]
pub type PairSegmentedTableSegment_3 =
    pair<SegmentedTableSegment<JSDispatchEntry, 536870912>, FreelistHead<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type PairSegmentedTableSegment_4 =
    pair<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>, FreelistHead<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type PairSegmentedTableSegment_5 = pair<
    SegmentedTableSegment<WasmCodePointerTableEntry, 134217728>,
    FreelistHead<WasmCodePointerTableEntry, 134217728>,
>;

#[cfg(feature = "builtins")]
pub type PairObject = pair<TNode<Object>, CodeAssemblerCheckedNode<Object, true>>;

#[cfg(feature = "v8")]
pub type PairMaybeObject = pair<
    TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
>;

#[cfg(feature = "unittests")]
pub type PairVirtualMemory =
    pair<VirtualMemory, unique_ptr<BoundedPageAllocator, default_delete<BoundedPageAllocator>>>;

#[cfg(feature = "v8")]
pub type PairCodeAssemblerVariableImplConst =
    pair<*mut CodeAssemblerVariableImpl, vector<*mut Node, allocator<*mut Node>>>;

#[cfg(feature = "unittests")]
pub type PairSnapshotData = pair<
    *mut *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>,
    *mut *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>,
>;

#[cfg(feature = "unittests")]
pub type PairSnapshotData_2 = pair<
    *mut *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    *mut *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_3 =
    pair<*mut *mut SnapshotTableSnapshotData<OpIndex, KeyData>, *mut *mut SnapshotTableSnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_4 = pair<
    *mut *mut SnapshotTableSnapshotData<OpIndex, VariableData>,
    *mut *mut SnapshotTableSnapshotData<OpIndex, VariableData>,
>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_5 = pair<
    *mut *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *mut *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_6 = pair<
    *mut *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_7 = pair<
    *mut *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
    *mut *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "unittests")]
pub type PairBoolSnapshotTableEntry =
    pair<*mut *mut SnapshotTableEntry<bool, TestBodyKeyData>, *mut *mut SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type PairI32SnapshotTableEntry = pair<
    *mut *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    *mut *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

#[cfg(feature = "v8")]
pub type PairOpIndexSnapshotTableEntry =
    pair<*mut *mut SnapshotTableEntry<OpIndex, KeyData>, *mut *mut SnapshotTableEntry<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type PairOpIndexSnapshotTableEntry_2 =
    pair<*mut *mut SnapshotTableEntry<OpIndex, VariableData>, *mut *mut SnapshotTableEntry<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type PairOpIndexSnapshotTableEntry_3 = pair<
    *mut *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *mut *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type PairStoreObservability = pair<
    *mut *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type PairValueNodeSnapshotTableEntry = pair<
    *mut *mut SnapshotTableEntry<*mut ValueNode, ObjectField>,
    *mut *mut SnapshotTableEntry<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type PairBasicBlock = pair<*mut BasicBlock, *mut ZoneVector<pair<*mut Phi, Key>>>;

#[cfg(feature = "unittests")]
pub type PairKnaMapIterator = pair<KnaMapIterator<i32, i32, 4>, bool>;

#[cfg(feature = "v8")]
pub type PairKnaMapIterator_2 = pair<KnaMapIterator<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>, bool>;

#[cfg(feature = "v8")]
pub type PairPropertyKey = pair<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>;

#[cfg(feature = "v8")]
pub type PairSubgraphBaseVariable = pair<
    *const *mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    *const *mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>,
>;

#[cfg(feature = "torque_base")]
pub type PairInstanceTypeTree =
    pair<*mut InstanceTypeTree, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>;

#[cfg(feature = "v8")]
pub type PairAsyncCompileJobConst =
    pair<*mut AsyncCompileJob, unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>>;

#[cfg(feature = "v8")]
pub type PairNativeModulePtr = pair<*mut NativeModule, unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>>>;

#[cfg(feature = "v8")]
pub type PairNativeModuleConstWeakScriptHandle =
    pair<*mut NativeModule, vector<WeakScriptHandle, allocator<WeakScriptHandle>>>;

#[cfg(feature = "v8")]
pub type PairNativeModuleConstWasmCode = pair<*mut NativeModule, vector<*mut WasmCode, allocator<*mut WasmCode>>>;

#[cfg(feature = "v8")]
pub type PairWasmCode =
    pair<*mut WasmCode, unique_ptr<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>>>;

#[cfg(feature = "v8")]
pub type PairDefaultForegroundTaskRunnerNestability =
    pair<DefaultForegroundTaskRunnerNestability, unique_ptr<Task, default_delete<Task>>>;

#[cfg(feature = "v8")]
pub type PairString16 = pair<String16, unique_ptr<DictionaryValue, default_delete<DictionaryValue>>>;

impl<_T1: Copy, _T2: Copy, T: Copy, const N: u32> Dtor<T, (), (), 0, 0, N> for pair<_T1, _T2>
where
    _T2: Dtor<T, (), (), 0, 0, N>,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { pair::<_T1, _T2>::destroy::<T, N>(this) }
}

impl<_T2: Copy> pair<string, _T2> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        _T2: NewWithZone<*const _T2, (), false, (), (), false>,
    {
        Self {
            first: string::new_copy(&raw const (*other).first),
            second: <_T2 as NewWithZone<*const _T2, (), false, (), (), false>>::new(&raw const (*other).second),
        }
    }

    #[inline]
    pub unsafe fn new_move_string_pair_2(other: *mut Self) -> Self {
        Self { first: string::new_copy(&raw const (*other).first), second: (*other).second }
    }

    #[inline]
    pub unsafe fn new_move_string_pair(other: *mut Self) -> Self
    where
        _T2: NewWithZone<*mut _T2, (), false, (), (), false>,
    {
        Self {
            first: string::new_copy(&raw const (*other).first),
            second: <_T2 as NewWithZone<*mut _T2, (), false, (), (), false>>::new(&raw mut (*other).second),
        }
    }

    #[inline]
    pub unsafe fn with_t1_string(__t1: *const string, __t2: *const _T2) -> Self {
        Self { first: string::new_copy(__t1), second: *__t2 }
    }

    #[inline]
    pub unsafe fn with_u1_move(__u1: *const i8, __u2: *mut _T2) -> Self {
        Self { first: string::with_value(__u1, rt::zeroed!(allocator<i8>)), second: *__u2 }
    }

    #[inline]
    pub unsafe fn with_u1_i8_array_ref<const N: usize>(__u1: *const [i8; N], __u2: *mut _T2) -> Self {
        Self { first: string::with_value(__u1 as *const i8, rt::zeroed!(allocator<i8>)), second: *__u2 }
    }

    #[inline]
    pub unsafe fn from_pair_string(__p: *mut Self) -> Self
    where
        _T2: NewWithZone<*mut _T2, (), false, (), (), false>,
    {
        Self {
            first: string::new_move(&raw mut (*__p).first),
            second: <_T2 as NewWithZone<*mut _T2, (), false, (), (), false>>::new(&raw mut (*__p).second),
        }
    }

    #[inline]
    pub unsafe fn from_pair_string_2(__p: *mut Self) -> Self {
        Self { first: string::new_move(&raw mut (*__p).first), second: (*__p).second }
    }

    #[inline]
    pub unsafe fn construct_with_pc_string_tuple(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const string>,
        __second_args: tuple_0,
    ) where
        _T2: lazy_instance::Construct,
    {
        Self::construct_with_piecewise_construct_t_string_tuple(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn with_pc_tuple_6<_Args10: Copy, T: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: T,
        __second_args: tuple_0,
    ) -> Self
    where
        string: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
        _T2: v8_maybe::New,
    {
        Self::with_piecewise_construct_t_tuple_6::<_Args10, T>(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn construct_with_pc_string_tuple_2(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const string>,
        __second_args: tuple_0,
    ) where
        _T2: Construct,
    {
        Self::construct_with_piecewise_construct_t_string_tuple_2(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn assign_string(this: *mut Self, __p: *const Self) -> *mut Self
    where
        _T2: OpAssign<*const _T2, (), (), ()>,
    {
        string::assign_str_str_2(&raw mut (*this).first, &raw const (*__p).first);
        <_T2 as OpAssign<*const _T2, (), (), ()>>::op_assign(&raw mut (*this).second, &raw const (*__p).second);
        this
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_string_tuple(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const string>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) where
        _T2: lazy_instance::Construct,
    {
        (*this).first = string::new_copy(get_mut_tuple_ref_2(__first_args));
        <_T2 as lazy_instance::Construct>::construct(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple_6<_Args10: Copy, T: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut T,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        string: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
        _T2: v8_maybe::New,
    {
        Self {
            first: <string as NewWithZone<_Args10, (), false, (), (), false>>::new(<*mut T as Get<_Args10>>::get(
                __first_args,
            )),
            second: <_T2 as v8_maybe::New>::new(),
        }
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_string_tuple_2(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const string>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) where
        _T2: Construct,
    {
        (*this).first = string::new_copy(get_mut_tuple_ref_2(__first_args));
        (*this).second = rt::zeroed::<_T2>();
        <_T2 as Construct>::construct(&raw mut (*this).second);
    }
}

impl pair<string, string> {
    #[inline]
    pub unsafe fn new_copy_string(other: *const Self) -> Self {
        Self {
            first: string::new_copy(&raw const (*other).first),
            second: string::new_copy(&raw const (*other).second),
        }
    }

    #[inline]
    pub unsafe fn with_u1_i8_array_i8<const N: usize, const M: usize>(
        __u1: *const [i8; N],
        __u2: *const [i8; M],
    ) -> Self {
        Self {
            first: string::with_value(__u1 as *const i8, rt::zeroed!(allocator<i8>)),
            second: string::with_value(__u2 as *const i8, rt::zeroed!(allocator<i8>)),
        }
    }

    #[inline]
    pub unsafe fn with_u1_i8_array_i8_2<const N: usize, const M: usize>(
        __u1: *const [i8; N],
        __u2: *const [i8; M],
    ) -> Self {
        Self {
            first: string::with_value(__u1 as *const i8, rt::zeroed!(allocator<i8>)),
            second: string::with_value(__u2 as *const i8, rt::zeroed!(allocator<i8>)),
        }
    }

    #[inline]
    pub unsafe fn with_u1_i8_array_str<const N: usize>(__u1: *const [i8; N], __u2: *mut *const i8) -> Self {
        Self {
            first: string::with_value(__u1 as *const i8, rt::zeroed!(allocator<i8>)),
            second: string::with_value(*__u2, rt::zeroed!(allocator<i8>)),
        }
    }

    #[inline]
    pub unsafe fn with_u1_string_i8<T: Copy, const N: usize>(__u1: T, __u2: *const [i8; N]) -> Self
    where
        string: NewWithZone<T, (), false, (), (), false>,
    {
        Self {
            first: <string as NewWithZone<T, (), false, (), (), false>>::new(__u1),
            second: string::with_value(__u2 as *const i8, rt::zeroed!(allocator<i8>)),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> pair<Global<T>, Global<U>> {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn construct_move_global_pair_move(this: *mut Self, other: *mut Self) {
        Global::construct_move(&raw mut (*this).first, &raw mut (*other).first);
        Global::construct_move(&raw mut (*this).second, &raw mut (*other).second);
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn construct_with_u1_global(this: *mut Self, __u1: *mut Global<T>, __u2: *mut Global<U>) {
        Global::construct_move(&raw mut (*this).first, __u1);
        Global::construct_move(&raw mut (*this).second, __u2);
    }
}

impl<T: Copy> pair<*const T, *const i8> {
    #[inline]
    pub unsafe fn new_check_pair_construction() -> Self { Self { first: ptr::null(), second: ptr::null() } }
}

impl pair<usize, usize> {
    #[inline]
    pub unsafe fn new_check_pair_construction() -> Self { Self { first: 0, second: 0 } }
}

impl<T: Copy> pair<*mut T, usize> {
    #[inline]
    pub unsafe fn new_ptr() -> Self { Self { first: ptr::null_mut(), second: 0 } }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> pair<vector<T, allocator<T>>, vector<i32, allocator<i32>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_t1_vector(__t1: *const vector<T, allocator<T>>, __t2: *const vector<i32, allocator<i32>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { first: vector::new_copy(__t1), second: vector::new_copy(__t2) }
    }
}

impl<_T1: Copy> pair<_T1, usize> {
    #[inline]
    pub unsafe fn with_u1_i32(__u1: _T1, __u2: i32) -> Self { Self { first: __u1, second: __u2 as usize } }

    #[inline]
    pub unsafe fn with_pc_tuple_2(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_tuple(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2(__first_args), second: 0 }
    }
}

impl<T: Copy, _T2: Copy> pair<*const T, _T2> {
    #[inline]
    pub unsafe fn with_u1_move<U: Copy>(__u1: *const U, __u2: _T2) -> Self {
        Self { first: __u1 as *const T, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_7<U: Copy>(__u1: *mut T, __u2: U) -> Self
    where
        _T2: NewWithZone<U, (), false, (), (), false>,
    {
        Self { first: __u1, second: <_T2 as NewWithZone<U, (), false, (), (), false>>::new(__u2) }
    }
}

impl<_T1: Copy, T: Copy> pair<_T1, *mut T> {
    #[inline]
    pub unsafe fn with_u1_ref_mutrtcvoid(__u1: _T1, __u2: *mut *mut rt::c_void) -> Self {
        Self { first: __u1, second: ptr::null_mut() }
    }

    #[inline]
    pub unsafe fn with_pc_tuple_2(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_tuple(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_tuple_3(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_tuple_3(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_tuple_7<_Args10: Copy, U: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: U,
        __second_args: tuple_0,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut U: Get<_Args10>,
    {
        Self::with_piecewise_construct_t_tuple_7::<_Args10, U>(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn assign_move_pair_move(this: *mut Self, __p: *mut Self) -> *mut Self
    where
        _T1: OpAssign<*mut _T1, (), (), ()>,
    {
        <_T1 as OpAssign<*mut _T1, (), (), ()>>::op_assign(&raw mut (*this).first, &raw mut (*__p).first);
        (*this).second = (*__p).second;
        this
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2(__first_args), second: ptr::null_mut() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple_3(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3(__first_args), second: ptr::null_mut() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple_7<_Args10: Copy, U: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut U,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut U: Get<_Args10>,
    {
        Self {
            first: <_T1 as NewWithZone<_Args10, (), false, (), (), false>>::new(<*mut U as Get<_Args10>>::get(
                __first_args,
            )),
            second: ptr::null_mut(),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl pair<*const i8, Handle<Object>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_u1_i8_array_handle<const N: usize, T: Copy>(__u1: *const [i8; N], __u2: Handle<T>) -> Self {
        Self { first: __u1 as *const i8, second: Handle::from_handle(__u2) }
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
impl pair<ConstVector<u32>, *mut Tree> {
    #[inline]
    pub unsafe fn with_u1_u32_vector(__u1: Vector<u32>, __u2: *mut Tree) -> Self {
        Self { first: __u1.to_vector(), second: __u2 }
    }
}

impl<_T1: Copy> pair<_T1, u32> {
    #[inline]
    pub unsafe fn with_u1_3(__u1: _T1, __u2: i32) -> Self { Self { first: __u1, second: __u2 as u32 } }

    #[inline]
    pub unsafe fn from_pair_copy(__p: pair<_T1, i32>) -> Self { Self { first: __p.first, second: __p.second as u32 } }

    #[inline]
    pub unsafe fn with_pc_tuple_2(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_tuple(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_tuple_3(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_tuple_3(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2(__first_args), second: 0 }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple_3(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3(__first_args), second: 0 }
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

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl pair<string, Handle<Object>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_u1_string_basic_string<T: Copy>(__u1: *mut string, __u2: *mut Handle<T>) -> Self {
        Self { first: string::new_move(__u1), second: Handle::from_handle(*__u2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl pair<string_view, i32> {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn with_u1_i8_array_gen_intl_ops_enum<const N: usize>(
        __u1: *const [i8; N],
        __u2: GenIntlOpsEnum,
    ) -> Self {
        Self { first: string_view::from_value(__u1 as *const i8), second: __u2 as i32 }
    }
}

impl pair<string_view, string_view> {
    #[inline]
    pub unsafe fn with_u1_i8_array_i8<const N: usize, const M: usize>(
        __u1: *const [i8; N],
        __u2: *const [i8; M],
    ) -> Self {
        Self { first: string_view::from_value(__u1 as *const i8), second: string_view::from_value(__u2 as *const i8) }
    }
}

impl<_T2: Copy> pair<usize, _T2> {
    #[inline]
    pub unsafe fn with_u1_i32_i32(__u1: i32, __u2: _T2) -> Self { Self { first: __u1 as usize, second: __u2 } }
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
    pub unsafe fn with_u1_6(__u1: *mut _T1, __u2: *mut _T1) -> Self { Self { first: *__u1, second: *__u2 } }

    #[inline]
    pub unsafe fn from_pair_4<_U1: Copy>(__p: pair<_U1, _U1>) -> Self
    where
        _T1: New<_U1>,
    {
        Self { first: <_T1 as New<_U1>>::new(__p.first), second: <_T1 as New<_U1>>::new(__p.second) }
    }
}

#[cfg(feature = "v8")]
impl pair<V<Word64>, V<Word64>> {
    #[inline]
    pub unsafe fn with_u1_word64<T: Copy, U: Copy>(
        __u1: *mut ScopedVar<Word64, T>,
        __u2: *mut ScopedVar<Word64, T>,
    ) -> Self {
        Self {
            first: Var::to_v::<EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>(
                __u1 as *const Var<Word64, T>,
            ),
            second: Var::to_v::<
                EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >(__u2 as *const Var<Word64, T>),
        }
    }
}

#[cfg(feature = "v8")]
impl pair<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>> {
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
    pub unsafe fn from_pair_copy<T: Copy>(__p: pair<MachineType, TNode<T>>) -> Self {
        Self { first: __p.first, second: __p.second.to_node_ptr() }
    }
}

#[cfg(feature = "v8")]
impl pair<InstructionOperand, *mut Assessment> {
    #[inline]
    pub unsafe fn from_pair<T: Copy>(__p: pair<InstructionOperand, *mut T>) -> Self {
        Self { first: __p.first, second: __p.second as *mut Assessment }
    }
}

impl<_T1: Copy> pair<_T1, bool> {
    #[inline]
    pub unsafe fn from_pair<_U1: Copy>(__p: pair<_U1, bool>) -> Self
    where
        _T1: New<_U1>,
    {
        Self { first: <_T1 as New<_U1>>::new(__p.first), second: __p.second }
    }

    #[inline]
    pub unsafe fn with_pc_move(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_move(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_tuple_2(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_tuple(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_move(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3(__first_args), second: false }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2(__first_args), second: false }
    }
}

impl<_T1: Copy> pair<_T1, i32> {
    #[inline]
    pub unsafe fn with_pc_tuple_2(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_tuple(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_move(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_move(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_tuple_3<_Args10: Copy, T: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: T,
        __second_args: tuple_0,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
    {
        Self::with_piecewise_construct_t_tuple_3::<_Args10, T>(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2(__first_args), second: 0 }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_move(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3(__first_args), second: 0 }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple_3<_Args10: Copy, T: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut T,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
    {
        Self {
            first: <_T1 as NewWithZone<_Args10, (), false, (), (), false>>::new(<*mut T as Get<_Args10>>::get(
                __first_args,
            )),
            second: 0,
        }
    }
}

#[cfg(feature = "benchmarks")]
impl pair<string, Counter> {
    #[inline]
    pub unsafe fn with_pc_tuple_2<_Args10: Copy, T: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: T,
        __second_args: tuple_0,
    ) -> Self
    where
        string: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
    {
        Self::with_piecewise_construct_t_tuple::<_Args10, T>(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple<_Args10: Copy, T: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut T,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        string: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
    {
        Self {
            first: <string as NewWithZone<_Args10, (), false, (), (), false>>::new(<*mut T as Get<_Args10>>::get(
                __first_args,
            )),
            second: Counter::new(0.0, CounterFlags::Defaults, Counter::IS1000),
        }
    }
}

impl<T: Copy> pair<string, *const T> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn with_pc_string(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const string>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_string(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_string(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const string>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: string::new_copy(get_mut_tuple_ref_2(__first_args)), second: ptr::null() }
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> pair<string, optional<*mut implementation_visitor::Binding<T>>> {
    #[inline]
    pub unsafe fn with_pc_string(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const string>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_string(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_string(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const string>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self {
            first: string::new_copy(get_mut_tuple_ref_2(__first_args)),
            second: optional::<*mut implementation_visitor::Binding<T>>::new_2(),
        }
    }
}

#[cfg(feature = "unittests")]
impl PairStringBasicStringMoveOnlyAny {
    #[inline]
    pub unsafe fn with_pc_string_view(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut string_view>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_string_view(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_string_view(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut string_view>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self {
            first: string::with_string_view(*get_mut_tuple_ref_3(__first_args), rt::zeroed!(allocator<i8>)),
            second: unique_ptr::new(),
        }
    }
}

impl pair<string, usize> {
    #[inline]
    pub unsafe fn with_pc_string(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const string>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_string(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_string(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const string>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: string::new_copy(get_mut_tuple_ref_2(__first_args)), second: 0 }
    }
}

impl pair<u32, SmallVector<u8, 8>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_with_pc_u32(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut u32>,
        __second_args: tuple_0,
    ) {
        Self::construct_with_piecewise_construct_t_u32(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_u32(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut u32>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        (*this).first = *get_mut_tuple_ref_3(__first_args);
        (*this).second = rt::zeroed!(SmallVector<u8, 8>);
        SmallVector::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).second);
    }
}

impl<T: Copy, U: Copy> pair<*const T, *const U> {
    #[inline]
    pub unsafe fn with_pc_ptr_move(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut *const T>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_ptr_move(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_ptr_tuple(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const *const T>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_ptr_tuple(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_ptr_move(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut *const T>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3(__first_args), second: ptr::null() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_ptr_tuple(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const *const T>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2(__first_args), second: ptr::null() }
    }
}

impl<T: Copy, _T2: Copy> pair<*mut T, _T2> {
    #[inline]
    pub unsafe fn construct_with_pc_piecewise_construct_t<U: Copy, const N: usize>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const *mut T>,
        mut __second_args: tuple_1_2<*mut U>,
    ) where
        _T2: Ctor<U, N, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self::construct_with_piecewise_construct_t_0::<U, N>(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence_0),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_0<U: Copy, const N: usize>(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const *mut T>,
        __second_args: *mut tuple_1_2<*mut U>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) where
        _T2: Ctor<U, N, (), (), (), (), (), (), (), (), (), ()>,
    {
        (*this).first = *get_mut_tuple_ref_2(__first_args);
        <_T2 as Ctor<U, N, (), (), (), (), (), (), (), (), (), ()>>::ctor(
            &raw mut (*this).second,
            *get_mut_tuple_ref_3(__second_args),
        );
    }
}

#[cfg(feature = "v8")]
impl pair<*mut InlinedAllocation, CandidateStatus> {
    #[inline]
    pub unsafe fn with_pc_inlined_allocation(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut *mut InlinedAllocation>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_inlined_allocation(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_inlined_allocation(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut *mut InlinedAllocation>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3(__first_args), second: CandidateStatus::CanMaybeElide }
    }
}

#[cfg(feature = "v8")]
impl pair<*mut ValueNode, *mut ValueNode> {
    #[inline]
    pub unsafe fn with_pc_phi(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut *mut Phi>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_phi(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_phi(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut *mut Phi>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3(__first_args) as *mut ValueNode, second: ptr::null_mut() }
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

impl<T: Copy> pair<string, *mut T> {
    #[inline]
    pub unsafe fn swap_string(this: *mut Self, __p: *mut Self) {
        crate::lib::string::swap(&raw mut (*this).first, &raw mut (*__p).first);
        swap_mut(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl pair<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>> {
    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_fn(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut string>,
        __second_args: *mut tuple_2<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_2,
    ) -> Self {
        Self {
            first: string::new_move(get_mut_tuple_ref_3(__first_args)),
            second: pair::<Option<unsafe fn()>, Option<unsafe fn()>>::with_u1(
                *get_mut_0_5(__second_args),
                *get_mut_1_5(__second_args),
            ),
        }
    }
}

impl rt::Destroy for pair<string, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, string>) { pair::destroy_3(this) }
}

impl<_T1: Copy, _T2: Copy> NewWithZone<*const pair<_T1, _T2>, (), false, (), (), false> for pair<_T1, _T2>
where
    _T1: NewWithZone<*const _T1, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { pair::<_T1, _T2>::new_copy_pair_2(other) }
}

impl<_T1: Copy, _T2: Copy, T: Copy, const N: bool, U: Copy, V: Copy, const M: bool>
    NewWithZone<*mut pair<_T1, _T2>, T, N, U, V, M> for pair<_T1, _T2>
where
    _T2: NewWithZone<*mut _T2, T, N, U, V, M>,
{
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { pair::<_T1, _T2>::new_move_pair_move::<T, N, U, V, M>(other) }
}

impl<_T1: Copy, _T2: Copy, const N: usize> Ctor<*mut pair<_T1, _T2>, N, (), (), (), (), (), (), (), (), (), ()>
    for pair<_T1, _T2>
where
    _T2: Ctor<*mut _T2, N, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn ctor(this: *mut Self, other: *mut Self) { pair::<_T1, _T2>::construct_move::<N>(this, other) }
}

#[cfg(feature = "v8")]
rt::forward!(pair<MeasureUnit, MeasureUnit> as Construct_3: construct(this: *mut Self) = Self::construct);
#[cfg(feature = "v8")]
rt::forward!(pair<i32, i32> as v8_maybe::New: new() -> Self = Self::new_i32);

impl v8_maybe::New for pair<usize, usize> {
    #[inline(always)]
    unsafe fn new() -> Self { pair::<usize, usize>::new_check_pair_construction() }
}

#[cfg(feature = "v8")]
rt::forward!(pair<usize, *const i8> as v8_maybe::New: new() -> Self = Self::new_usize);

impl<T: Copy> v8_maybe::New for pair<*mut T, usize> {
    #[inline(always)]
    unsafe fn new() -> Self { pair::<*mut T, usize>::new_ptr() }
}

#[cfg(feature = "v8")]
rt::forward!(pair<*mut crate::src::ast::ast::Call, *mut Scope> as v8_maybe::New: new() -> Self = Self::new_call);
#[cfg(feature = "v8")]
rt::forward!(pair<*mut VariableProxy, i32> as v8_maybe::New: new() -> Self = Self::new_variable_proxy);
#[cfg(feature = "v8")]
rt::forward!(pair<WasmModuleSignatureStorage, *const FunctionSig> as v8_maybe::New: new() -> Self = Self::new_wasm_module_signature_storage);

impl<_T1: Copy, _T2: Copy> compiler::New<_T1, _T2> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn new(__t1: _T1, __t2: _T2) -> Self { pair::<_T1, _T2>::with_t1(__t1, __t2) }
}

impl<_T1: Copy, _T2: Copy, T: Copy, U: Copy> NewWithU1<_T1, _T2, T, U> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn new(__u1: _T1, __u2: _T2) -> Self { pair::<_T1, _T2>::with_u1(__u1, __u2) }
}

pub trait New<T>: Sized {
    unsafe fn new(__i: T) -> Self;
}

impl<_T1: Copy, _T2: Copy> NewWithI32<pair<_T1, _T2>> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn new(__p: pair<_T1, _T2>) -> Self { pair::<_T1, _T2>::from_pair_3(__p) }
}

impl<_T1: Copy, _T2: Copy> NewWithI32<*mut pair<_T1, _T2>> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn new(__p: *mut pair<_T1, _T2>) -> Self { pair::<_T1, _T2>::from_pair_5(__p) }
}

#[cfg(feature = "shell")]
impl<T: Copy> ConstructWithString for pair<pair<string, ModuleType>, Global<T>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut pair<pair<string, ModuleType>, Global<T>>) {
        pair::<pair<string, ModuleType>, Global<T>>::construct_from_pair(this, __p)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(pair<string, value::Value> as ConstructWithString: construct(this: *mut Self, __p: *mut pair<string, value::Value>) = Self::construct_from_pair);
#[cfg(feature = "v8")]
rt::forward!(pair<u32, NameMap> as ConstructWithString: construct(this: *mut Self, __p: *mut pair<u32, NameMap>) = Self::construct_from_pair);
#[cfg(feature = "shell")]
rt::forward!(pair<Global<Module>, string> as ConstructWithString: construct(this: *mut Self, __p: *mut pair<Global<Module>, string>) = Self::construct_from_pair);

pub trait NewPiecewiseConstructT<T, _Args10>: Sized {
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut T,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self;
}

pub trait NewPiecewiseConstructTI32<T, U, _Args10, _Args20>: Sized {
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut T,
        __second_args: *mut U,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self;
}

pub trait ConstructWithPiecewiseConstructT<T, _Args10>: Sized {
    unsafe fn construct(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut T,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    );
}

#[cfg(not(feature = "libv8.so"))]
pub trait NewPiecewiseConstructTString<_T1, T, U, _Args10, _Args20, _Args21>: Sized {
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<_Args10>,
        __second_args: *mut tuple_2<_Args20, _Args21>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_2,
    ) -> Self;
}

impl<T: Copy, U: Copy, _T1: Copy, _T2: Copy, _Args10: Copy, _Args20: Copy>
    NewWith3Values<piecewise_construct_t, T, U, _Args10, _Args20> for pair<_T1, _T2>
where
    Self: NewPiecewiseConstructTI32<T, U, _Args10, _Args20>,
{
    #[inline(always)]
    unsafe fn new(__pc: piecewise_construct_t, __first_args: T, __second_args: U) -> Self {
        pair::<_T1, _T2>::with_pc::<_Args10, _Args20, T, U>(__pc, __first_args, __second_args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(pair<i32, AllocationTrackerScriptData> as ConstructWithPc<tuple_1_2<*mut i32>, TupleScript, 0>: construct(this: *mut Self, __pc: piecewise_construct_t, __first_args: tuple_1_2<*mut i32>, __second_args: TupleScript) = Self::construct_with_pc_isolate);

impl<T: Copy, U: Copy, _T2: Copy, const N: usize> ConstructWithPc<tuple_1<*const *mut T>, tuple_1_2<*mut U>, N>
    for pair<*mut T, _T2>
where
    _T2: Ctor<U, N, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __pc: piecewise_construct_t,
        __first_args: tuple_1<*const *mut T>,
        __second_args: tuple_1_2<*mut U>,
    ) {
        pair::<*mut T, _T2>::construct_with_pc_piecewise_construct_t::<U, N>(this, __pc, __first_args, __second_args)
    }
}

impl<A0: Copy, A1: Copy> OpAssign<*const pair<A0, A1>, (), (), ()> for pair<A0, A1> {
    #[inline(always)]
    unsafe fn op_assign(this: *mut Self, __p: *const Self) -> *mut Self { pair::<A0, A1>::assign(this, __p) }
}

impl<_T1: Copy, _T2: Copy> OpAssign<*mut pair<_T1, _T2>, (), (), ()> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn op_assign(this: *mut Self, __p: *mut Self) -> *mut Self { pair::<_T1, _T2>::assign_move(this, __p) }
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

pub trait NewWithN<T>: Sized {
    unsafe fn new(__n: T) -> Self;
}

pub trait Get<_Tp0>: Sized {
    unsafe fn get(__t: Self) -> _Tp0;
}

impl<_T1: Copy, _T2: Copy> NewPiecewiseConstructT<tuple_1<*const _T1>, *const _T1> for pair<_T1, _T2>
where
    _T2: v8_maybe::New,
{
    #[inline(always)]
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        pair::<_T1, _T2>::with_piecewise_construct_t(p1, __first_args, __second_args, p4, p5)
    }
}

impl<_T1: Copy, _T2: Copy> NewPiecewiseConstructT<tuple_1_2<*mut _T1>, *mut _T1> for pair<_T1, _T2>
where
    _T2: v8_maybe::New,
{
    #[inline(always)]
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        pair::<_T1, _T2>::with_piecewise_construct_t_tuple_2(p1, __first_args, __second_args, p4, p5)
    }
}

impl<_T1: Copy, _T2: Copy> NewPiecewiseConstructTI32<tuple_1<*const _T1>, tuple_1_2<*mut _T2>, *const _T1, *mut _T2>
    for pair<_T1, _T2>
{
    #[inline(always)]
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: *mut tuple_1_2<*mut _T2>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self {
        pair::<_T1, _T2>::with_piecewise_construct_t_0(p1, __first_args, __second_args, p4, p5)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(pair<i32, i32> as NewPiecewiseConstructTI32<tuple_1_2<*mut i32>, tuple_1<*const i32>, *mut i32, *const i32>: new(p1: piecewise_construct_t, __first_args: *mut tuple_1_2<*mut i32>, __second_args: *mut tuple_1<*const i32>, p4: __integer_sequence_0, p5: __integer_sequence_0) -> Self = Self::with_piecewise_construct_t_0_i32);

impl<_T1: Copy, _T2: Copy> ConstructWithPiecewiseConstructT<tuple_1<*const _T1>, *const _T1> for pair<_T1, _T2>
where
    _T2: lazy_instance::Construct,
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        pair::<_T1, _T2>::construct_with_piecewise_construct_t(this, p1, __first_args, __second_args, p4, p5)
    }
}

impl<_T1: Copy, _T2: Copy> ConstructWithPiecewiseConstructT<tuple_1_2<*mut _T1>, *mut _T1> for pair<_T1, _T2>
where
    _T2: lazy_instance::Construct,
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        pair::<_T1, _T2>::construct_with_piecewise_construct_t_move(this, p1, __first_args, __second_args, p4, p5)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl
    NewPiecewiseConstructTString<
        string,
        Option<unsafe fn()>,
        Option<unsafe fn()>,
        *mut string,
        *mut Option<unsafe fn()>,
        *mut Option<unsafe fn()>,
    > for pair<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>
{
    #[inline(always)]
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut string>,
        __second_args: *mut tuple_2<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_2,
    ) -> Self {
        pair::<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>::with_piecewise_construct_t_0_fn(
            p1,
            __first_args,
            __second_args,
            p4,
            p5,
        )
    }
}

#[cfg(feature = "redline")]
rt::forward!(pair<string_view, BindingInfo> as NewPiecewiseConstructTI32<tuple_1_2<*mut string_view>, tuple_1_2<*mut BindingInfo>, *mut string_view, *mut BindingInfo>: new(p1: piecewise_construct_t, __first_args: *mut tuple_1_2<*mut string_view>, __second_args: *mut tuple_1_2<*mut BindingInfo>, p4: __integer_sequence_0, p5: __integer_sequence_0) -> Self = Self::with_piecewise_construct_t_0_binding_info);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(pair<usize, Global<Context>> as NewPiecewiseConstructTString<usize, *mut v8_isolate::Isolate, Local<Context>, *mut usize, *mut *mut v8_isolate::Isolate, *mut Local<Context>>: new(p1: piecewise_construct_t, __first_args: *mut tuple_1_2<*mut usize>, __second_args: *mut tuple_2<*mut *mut v8_isolate::Isolate, *mut Local<Context>>, p4: __integer_sequence_0, p5: __integer_sequence_2) -> Self = Self::with_piecewise_construct_t_0_isolate);

impl<_T1: Copy, _T2: Copy> NewPiecewiseConstructTI32<tuple_1<*const _T1>, tuple_1<*const _T2>, *const _T1, *const _T2>
    for pair<_T1, _T2>
{
    #[inline(always)]
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: *mut tuple_1<*const _T2>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self {
        pair::<_T1, _T2>::with_piecewise_construct_t_0_2(p1, __first_args, __second_args, p4, p5)
    }
}

// [pairs.spec], specialized algorithms

#[inline]
pub unsafe fn eq(__x: pair<i32, i32>, __y: pair<i32, i32>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn eq_fn<T: Copy>(__x: pair<Option<T>, *mut rt::c_void>, __y: pair<Option<T>, *mut rt::c_void>) -> bool {
    rt::fn_address(__x.first) == rt::fn_address(__y.first) && __x.second == __y.second
}

impl EqWithValue<i32, i32> for pair<i32, i32> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq(__x, __y) }
}

#[cfg(feature = "unittests")]
rt::forward!(*const pair<InterpreterStateKey, InterpreterStateKey> as EqWithValue<InterpreterStateKey, InterpreterStateKey>: eq(__x: Self, __y: Self) -> bool = eq_interpreter_state_key);
#[cfg(feature = "v8")]
rt::forward!(pair<i32, i8> as EqWithValue<i32, i8>: eq(__x: Self, __y: Self) -> bool = eq_i32);
#[cfg(feature = "v8")]
rt::forward!(pair<isize, i8> as EqWithValue<isize, i8>: eq(__x: Self, __y: Self) -> bool = eq_isize_i8);
#[cfg(feature = "unittests")]
rt::forward!(pair<u32, u8> as EqWithValueU32: eq(__x: Self, __y: Self) -> bool = eq_u32);
#[cfg(feature = "torque_base")]
rt::forward!(pair<usize, *mut Symbol> as EqWithValue<usize, *mut Symbol>: eq(__x: Self, __y: Self) -> bool = utility::eq);
#[cfg(feature = "v8")]
rt::forward!(pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>> as EqWithValue<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>: eq(__x: Self, __y: Self) -> bool = eq_shared_function_info);
#[cfg(feature = "unittests")]
rt::forward!(pair<VariableAllocationInfo, i32> as EqWithValueU32: eq(__x: Self, __y: Self) -> bool = eq_variable_allocation_info);
#[cfg(feature = "v8")]
rt::forward!(pair<*mut Node, ZoneCompactSet<MapRef>> as EqWithValue<*mut Node, ZoneCompactSet<MapRef>>: eq(__x: Self, __y: Self) -> bool = eq_node_const_map_ref);
#[cfg(feature = "v8")]
rt::forward!(*const pair<*mut Node, LoadEliminationFieldInfo> as EqWithValue<*mut Node, LoadEliminationFieldInfo>: eq(__x: Self, __y: Self) -> bool = eq_node_const_field_info);
#[cfg(feature = "v8")]
rt::forward!(pair<OpIndex, i32> as EqWithValue<OpIndex, i32>: eq(__x: Self, __y: Self) -> bool = eq_op_index);

pub trait CallWithCounter<_Tp>: Sized {
    unsafe fn call(this: *const Closure, __t: _Tp, __u: _Tp) -> strong_ordering;
}

#[inline]
pub unsafe fn cmp<_T1: Copy, _T2: Copy>(__x: pair<_T1, _T2>, __y: pair<_T1, _T2>) -> strong_ordering
where
    Closure: CallWithCounter<_T1> + CallWithCounter<_T2>,
{
    let c = <Closure as CallWithCounter<_T1>>::call(SYNTH_THREE_WAY_STATIC.p(), __x.first, __y.first);
    if !eq_strong_ordering_2(c, CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    <Closure as CallWithCounter<_T2>>::call(SYNTH_THREE_WAY_STATIC.p(), __x.second, __y.second)
}

#[cfg(feature = "shell")]
#[inline]
pub unsafe fn cmp_string<_T2: Copy>(__x: *const pair<string, _T2>, __y: *const pair<string, _T2>) -> strong_ordering
where
    Closure: CallWithCounter<_T2>,
{
    let c = Closure::call_string(SYNTH_THREE_WAY_STATIC.p(), &raw const (*__x).first, &raw const (*__y).first);
    if !eq_strong_ordering_2(c, CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    <Closure as CallWithCounter<_T2>>::call(SYNTH_THREE_WAY_STATIC.p(), (*__x).second, (*__y).second)
}

#[cfg(feature = "v8")]
rt::forward!(*const pair<i32, String16> as CmpWithValue<weak_ordering, i32, String16>: cmp(__x: Self, __y: Self) -> weak_ordering = cmp_i32);

impl<_T1: Copy, _T2: Copy> CmpWithValue<strong_ordering, _T1, _T2> for pair<_T1, _T2>
where
    Closure: CallWithCounter<_T1> + CallWithCounter<_T2>,
{
    #[inline(always)]
    unsafe fn cmp(__x: Self, __y: Self) -> strong_ordering { cmp::<_T1, _T2>(__x, __y) }
}

#[cfg(feature = "shell")]
impl<_T2: Copy> CmpWithValue<strong_ordering, string, _T2> for *const pair<string, _T2>
where
    Closure: CallWithCounter<_T2>,
{
    #[inline(always)]
    unsafe fn cmp(__x: Self, __y: Self) -> strong_ordering { cmp_string::<_T2>(__x, __y) }
}

#[inline]
pub unsafe fn swap<_T1: Copy, _T2: Copy>(__x: *mut pair<_T1, _T2>, __y: *mut pair<_T1, _T2>) { pair::swap(__x, __y); }

#[inline]
pub unsafe fn swap_string<T: Copy>(__x: *mut pair<string, *mut T>, __y: *mut pair<string, *mut T>) {
    pair::swap_string(__x, __y);
}

impl<_T1: Copy, _T2: Copy> SwapVoid<_T1, _T2> for *mut pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn swap(__x: Self, __y: Self) { swap::<_T1, _T2>(__x, __y) }
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn make_pair<T: Copy, U: Copy>(__t1: T, __t2: U) -> pair<T, U> { pair::<T, U>::with_u1(__t1, __t2) }

#[inline]
pub unsafe fn make_pair_2<T: Copy, U: Copy>(__t1: T, __t2: U) -> pair<T, U> { pair::with_t1(__t1, __t2) }

#[inline]
pub unsafe fn make_pair_i8<_T2: Copy, const N: usize>(__t1: *const [i8; N], __t2: _T2) -> pair<*const i8, _T2> {
    pair::<*const i8, _T2>::with_u1_move(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_i8_i8<const N: usize, const M: usize>(
    __t1: *const [i8; N],
    __t2: *const [i8; M],
) -> pair<*const i8, *const i8> {
    pair::with_t1(__t1 as *const i8, __t2 as *const i8)
}

#[inline]
pub unsafe fn make_pair_move<_T2: Copy, T: Copy>(__t1: T, __t2: *mut _T2) -> pair<T, _T2>
where
    _T2: NewWithZone<*mut _T2, (), false, (), (), false>,
{
    pair::<T, _T2>::with_u1_4::<*mut _T2, (), false, (), ()>(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_3<T: Copy, U: Copy, V: Copy>(ret: *mut pair<T, U>, __t1: V, __t2: *mut U)
where
    T: NewWithZone<V, (), false, (), (), false>,
{
    *ret = pair::<T, U>::with_u1_5::<V>(__t1, __t2);
}

#[inline]
pub unsafe fn make_pair_move_2<_T2: Copy, T: Copy, U: Copy>(ret: *mut pair<T, _T2>, __t1: U, __t2: *mut _T2)
where
    T: NewWithZone<U, (), false, (), (), false>,
    _T2: NewWithZone<*mut _T2, (), false, (), (), false>,
{
    *ret = pair::<T, _T2>::with_u1_move_3::<U>(__t1, __t2);
}

#[inline]
pub unsafe fn make_pair_ref<T: Copy, U: Copy>(ret: *mut pair<T, U>, __t1: T, __t2: *const U)
where
    U: NewWithZone<*const U, (), false, (), (), false>,
{
    *ret = pair::<T, U>::with_u1_4::<*const U, (), false, (), ()>(__t1, __t2);
}

#[inline]
pub unsafe fn make_pair_4<T: Copy, U: Copy>(__t1: T, __t2: *mut U) -> pair<T, U> { pair::with_u1_2(__t1, __t2) }

#[cfg(feature = "shell")]
#[inline]
pub unsafe fn make_pair_string_pair<T: Copy>(
    ret: *mut pair<pair<string, ModuleType>, Global<T>>,
    __t1: *mut pair<string, ModuleType>,
    __t2: *mut Global<T>,
) {
    pair::construct_with_u1_string_pair(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_string_ref<T: Copy>(ret: *mut pair<string, T>, __t1: *mut string, __t2: *mut T) {
    *ret = pair::with_u1_ref_2(__t1, __t2);
}

#[inline]
pub unsafe fn make_pair_string_ref_ref<T: Copy>(ret: *mut pair<string, T>, __t1: *mut string, __t2: *mut T)
where
    T: NewWithZone<*const T, (), false, (), (), false>,
{
    *ret = pair::<string, T>::with_u1_ref_ref(__t1, __t2);
}

#[cfg(feature = "shell")]
#[inline]
pub unsafe fn make_pair_global<T: Copy, U: Copy>(
    ret: *mut pair<Global<T>, Global<U>>,
    __t1: *mut Global<T>,
    __t2: *mut Global<U>,
) {
    pair::construct_with_u1_global(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_move_3<_T1: Copy, T: Copy, U: Copy>(ret: *mut pair<_T1, T>, __t1: *mut _T1, __t2: U)
where
    _T1: Ctor<*mut _T1, 0, (), (), (), (), (), (), (), (), (), ()>,
    T: NewWithZone<U, (), false, (), (), false>,
{
    pair::<_T1, T>::construct_with_u1_move_2::<U>(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_move_i8<_T1: Copy, const N: usize>(__t1: _T1, __t2: *const [i8; N]) -> pair<_T1, *const i8> {
    pair::with_u1_i8(__t1, __t2)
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
pub unsafe fn get<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *const _T1 { __get_pair::get(__p) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct piecewise_construct_t {
    pub _empty: u8,
}

pub const PIECEWISE_CONSTRUCT: piecewise_construct_t = piecewise_construct_t { _empty: 0 };

pub static PIECEWISE_CONSTRUCT_STATIC: rt::Const<piecewise_construct_t> = rt::Const::new(PIECEWISE_CONSTRUCT);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __priority_tag_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __priority_tag_0 {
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
    *ret = __scope_guard::new(__func);
}

pub trait AssignMoveWithOther: Sized {
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self;
}

pub trait AssignMoveHeapObjectHeader: Sized {
    unsafe fn assign_move(this: *mut Self, other: Self) -> *mut Self;
}

#[inline]
pub unsafe fn swap_mut<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_mut_4<_Tp: Copy, T: Copy, const N: bool, U: Copy, V: Copy>(__x: *mut _Tp, __y: *mut _Tp)
where
    _Tp: rt::Destroy + NewWithZone<*mut _Tp, T, N, U, V, N> + OpAssign<*mut _Tp, (), (), ()>,
{
    rt::scoped!(_Tp, t = <_Tp as NewWithZone<*mut _Tp, T, N, U, V, N>>::new(__x));
    <_Tp as OpAssign<*mut _Tp, (), (), ()>>::op_assign(__x, __y);
    <_Tp as OpAssign<*mut _Tp, (), (), ()>>::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_mut_3<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp)
where
    _Tp: OpAssign<*mut _Tp, (), (), ()>,
{
    let mut t = *__x;
    <_Tp as OpAssign<*mut _Tp, (), (), ()>>::op_assign(__x, __y);
    <_Tp as OpAssign<*mut _Tp, (), (), ()>>::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_mut_6<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp) {}

#[inline]
pub unsafe fn swap_mut_5<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp)
where
    _Tp: AssignMoveHeapObjectHeader,
{
    let t = *__x;
    <_Tp as AssignMoveHeapObjectHeader>::assign_move(__x, *__y);
    <_Tp as AssignMoveHeapObjectHeader>::assign_move(__y, t);
}

#[inline]
pub unsafe fn swap_mut_2<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp)
where
    _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + AssignMoveWithOther,
{
    rt::local!(_Tp, t = <_Tp as Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(__x));
    <_Tp as AssignMoveWithOther>::assign_move(__x, __y);
    <_Tp as AssignMoveWithOther>::assign_move(__y, t);
}

impl<_Tp: Copy> Swap<_Tp> for *mut _Tp {
    #[inline(always)]
    unsafe fn swap(__x: Self, __y: Self) { swap_mut::<_Tp>(__x, __y) }
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_closure(
    p1: __priority_tag_0,
    p2: impl Fn(*const ConstVector<u32>, *mut Vector<u32>, *mut *mut Tree) -> pair<TreeIteratorTree, bool> + Copy,
    __without_key: impl Fn(*mut Vector<u32>, *mut *mut Tree) -> pair<TreeIteratorTree, bool> + Copy,
    __args: *mut Vector<u32>,
    __args_2: *mut *mut Tree,
) -> pair<TreeIteratorTree, bool> {
    __without_key(__args, __args_2)
}

#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKey<pair<*const i8, *const i8>, __value_type<string, string>, pair<string, string>, PairStringValueTypeStringBasicString, pair<*const i8, *const i8>>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const string, *mut pair<*const i8, *const i8>) -> PairStringValueTypeStringBasicString + Copy, __without_key: impl Fn(*mut pair<*const i8, *const i8>) -> PairStringValueTypeStringBasicString + Copy, __args: *mut pair<*const i8, *const i8>) -> PairStringValueTypeStringBasicString = __try_key_extraction_impl_priority_tag);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*const u8, *mut u8, *mut PageMemoryRegion, *mut PageMemoryRegion, TreeNodePageMemoryRegion, u8, PageMemoryRegion, PairStrValueType, *mut u8, *mut *mut PageMemoryRegion>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *const u8, *mut *mut u8, *mut *mut PageMemoryRegion) -> PairStrValueType + Copy, __without_key: impl Fn(*mut u8, *mut PageMemoryRegion) -> PairStrValueType + Copy, __args: *mut u8, __args_2: *mut PageMemoryRegion) -> PairStrValueType = __try_key_extraction_impl_page_memory_region);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKeyWasmCode<HashValueTypeDebugSideTable, UnorderedMapHasherDebugSideTable, UnorderedMapEqualDebugSideTable, *const WasmCode, unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, *mut *mut WasmCode, unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, *mut *mut WasmCode, *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>, *const WasmCode, PairWasmCodeHashValueType, HashTableEmplaceUniqueClosureDebugSideTable>: __try_key_extraction_impl(p1: Self, p2: HashTableEmplaceUniqueClosureDebugSideTable, __without_key: impl Fn(*mut *mut WasmCode, *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>) -> PairWasmCodeHashValueType + Copy, __args: *mut *mut WasmCode, __args_2: *mut unique_ptr<DebugSideTable, default_delete<DebugSideTable>>) -> PairWasmCodeHashValueType = __try_key_extraction_impl_wasm_code);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<i32, u32, i32, i32, TreeNodeI32I32ValueType, u32, i32, PairI32ValueTypeI32, *mut u32, i32>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const i32, *mut u32, *mut i32) -> PairI32ValueTypeI32 + Copy, __without_key: impl Fn(*mut u32, *mut i32) -> PairI32ValueTypeI32 + Copy, __args: *mut u32, __args_2: *mut i32) -> PairI32ValueTypeI32 = __try_key_extraction_impl_i32_priority_tag);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKeyWasmCode<pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>, EnumerateCompiledFunctionsClosure, EqualToSharedFunctionInfo, Tagged<SharedFunctionInfo>, Tagged<AbstractCode>, *mut Tagged<SharedFunctionInfo>, *mut Tagged<AbstractCode>, Tagged<SharedFunctionInfo>, Tagged<AbstractCode>, pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>, pair<__hash_iterator<*mut HashNodeAbstractCode>, bool>, HashTableEmplaceUniqueClosureAbstractCode>: __try_key_extraction_impl(p1: Self, p2: HashTableEmplaceUniqueClosureAbstractCode, __without_key: impl Fn(Tagged<SharedFunctionInfo>, Tagged<AbstractCode>) -> pair<__hash_iterator<*mut HashNodeAbstractCode>, bool> + Copy, __args: Tagged<SharedFunctionInfo>, __args_2: Tagged<AbstractCode>) -> pair<__hash_iterator<*mut HashNodeAbstractCode>, bool> = __try_key_extraction_impl_shared_function_info);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKey<__hash_value_type<string, bool>, UnorderedMapHasherI8CharTraitsBool, UnorderedMapEqualI8CharTraitsBool, pair<string, bool>, pair<*mut i8, bool>, *mut pair<*mut i8, bool>, string, pair<__hash_iterator<*mut HashNodeBoolString>, bool>, HashTableEmplaceUniqueClosureStringHashValueTypeI8>: __try_key_extraction_impl(p1: Self, p2: HashTableEmplaceUniqueClosureStringHashValueTypeI8, __without_key: impl Fn(*mut pair<*mut i8, bool>) -> pair<__hash_iterator<*mut HashNodeBoolString>, bool> + Copy, __args: *mut pair<*mut i8, bool>) -> pair<__hash_iterator<*mut HashNodeBoolString>, bool> = __try_key_extraction_impl_i8);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKeyWasmCode<HashValueTypeCrashKeyStoreEntry, UnorderedMapHasherI8CharTraitsCrashKeyStoreEntry, UnorderedMapEqualI8CharTraitsCrashKeyStoreEntry, string, unique_ptr<CrashKeyStoreEntry, default_delete<CrashKeyStoreEntry>>, *mut *const i8, *mut rt::c_void, *mut *const i8, *mut *mut rt::c_void, string, PairStringHashValueType, HashTableEmplaceUniqueClosureMutrtcvoid>: __try_key_extraction_impl(p1: Self, p2: HashTableEmplaceUniqueClosureMutrtcvoid, __without_key: impl Fn(*mut *const i8, *mut *mut rt::c_void) -> PairStringHashValueType + Copy, __args: *mut *const i8, __args_2: *mut *mut rt::c_void) -> PairStringHashValueType = __try_key_extraction_impl_str);
#[cfg(feature = "mksnapshot")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<string, *const i8, i32, i32, TreeNodeI32String, *const i8, i32, PairStringValueTypeI32, *mut *const i8, i32>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const string, *mut *const i8, *mut i32) -> PairStringValueTypeI32 + Copy, __without_key: impl Fn(*mut *const i8, *mut i32) -> PairStringValueTypeI32 + Copy, __args: *mut *const i8, __args_2: *mut i32) -> PairStringValueTypeI32 = __try_key_extraction_impl_ref);
#[cfg(feature = "mksnapshot")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKey<pair<*const i8, i32>, __value_type<string, i32>, pair<string, i32>, PairStringValueTypeI32, pair<*const i8, i32>>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const string, *mut pair<*const i8, i32>) -> PairStringValueTypeI32 + Copy, __without_key: impl Fn(*mut pair<*const i8, i32>) -> PairStringValueTypeI32 + Copy, __args: *mut pair<*const i8, i32>) -> PairStringValueTypeI32 = crate::src::snapshot::copies::lib::utility::__try_key_extraction_impl_pair);
#[cfg(feature = "redline")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKey<string_view, string, string, PairStringTreeIterator, *mut string_view>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const string, *mut string_view) -> PairStringTreeIterator + Copy, __without_key: impl Fn(*mut string_view) -> PairStringTreeIterator + Copy, __args: *mut string_view) -> PairStringTreeIterator = crate::experimental::redline::copies::lib::utility::__try_key_extraction_impl);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKeyWasmCode<HashValueTypeU32, UnorderedMapHasherU32Vector, UnorderedMapEqualU32Vector, u32, vector<u32, allocator<u32>>, *const i32, vector<u32, allocator<u32>>, *const i32, *mut vector<u32, allocator<u32>>, u32, PairU32HashValueType, HashTableEmplaceUniqueClosureU32Vector>: __try_key_extraction_impl(p1: Self, p2: HashTableEmplaceUniqueClosureU32Vector, __without_key: impl Fn(*const i32, *mut vector<u32, allocator<u32>>) -> PairU32HashValueType + Copy, __args: *const i32, __args_2: *mut vector<u32, allocator<u32>>) -> PairU32HashValueType = __try_key_extraction_impl_i32_u32);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKeyWasmCode<__hash_value_type<u32, *mut usize>, UnorderedMapHasherUsizePtr, UnorderedMapEqualUsizePtr, u32, *mut usize, i32, *mut *mut usize, i32, *mut usize, u32, pair<__hash_iterator<*mut HashNodeUsizePtr>, bool>, HashTableEmplaceUniqueClosureUsizePtr>: __try_key_extraction_impl(p1: Self, p2: HashTableEmplaceUniqueClosureUsizePtr, __without_key: impl Fn(i32, *mut usize) -> pair<__hash_iterator<*mut HashNodeUsizePtr>, bool> + Copy, __args: i32, __args_2: *mut usize) -> pair<__hash_iterator<*mut HashNodeUsizePtr>, bool> = __try_key_extraction_impl_i32_usize);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKey<u32, functional::hash<u32>, equal_to<u32>, u32, *mut i32, i32, u32, PairU32HashNodeHashIterator, HashTableEmplaceUniqueClosureU32I32>: __try_key_extraction_impl(p1: Self, p2: HashTableEmplaceUniqueClosureU32I32, __without_key: impl Fn(i32) -> PairU32HashNodeHashIterator + Copy, __args: i32) -> PairU32HashNodeHashIterator = __try_key_extraction_impl_i32_ref);

#[cfg(feature = "v8")]
impl<T: Copy>
    TryKeyExtractionImplWithWithoutKeyU32<
        ConstVector<u32>,
        Vector<u32>,
        *mut Tree,
        *mut Tree,
        TreeNodeTree,
        Vector<u32>,
        *mut Tree,
        pair<TreeIteratorTree, bool>,
        Vector<u32>,
        *mut T,
    > for __priority_tag_0
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        p2: impl Fn(*const ConstVector<u32>, *mut Vector<u32>, *mut *mut Tree) -> pair<TreeIteratorTree, bool> + Copy,
        __without_key: impl Fn(*mut Vector<u32>, *mut *mut Tree) -> pair<TreeIteratorTree, bool> + Copy,
        __args: *mut Vector<u32>,
        __args_2: *mut *mut Tree,
    ) -> pair<TreeIteratorTree, bool> {
        __try_key_extraction_impl_closure(p1, p2, __without_key, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKeyWasmCode<__hash_value_type<TaggedHeapObject, NativeContextTagInfo>, UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo, UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo, TaggedHeapObject, NativeContextTagInfo, TaggedUnion<JSPrototype>, NativeContextTagInfo, TaggedUnion<JSPrototype>, NativeContextTagInfo, TaggedHeapObject, pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool>, HashTableEmplaceUniqueClosureNativeContextTagInfoJSPrototype>: __try_key_extraction_impl(p1: Self, p2: HashTableEmplaceUniqueClosureNativeContextTagInfoJSPrototype, __without_key: impl Fn(TaggedUnion<JSPrototype>, NativeContextTagInfo) -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool> + Copy, __args: TaggedUnion<JSPrototype>, __args_2: NativeContextTagInfo) -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool> = __try_key_extraction_impl_js_prototype);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*mut ZoneObject, *mut BinaryOperation, *mut BinaryOperationSourceRanges, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut BinaryOperation, *mut BinaryOperationSourceRanges, PairZoneObject, *mut *mut BinaryOperation, *mut *mut BinaryOperationSourceRanges>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *mut ZoneObject, *mut *mut BinaryOperation, *mut *mut BinaryOperationSourceRanges) -> PairZoneObject + Copy, __without_key: impl Fn(*mut *mut BinaryOperation, *mut *mut BinaryOperationSourceRanges) -> PairZoneObject + Copy, __args: *mut *mut BinaryOperation, __args_2: *mut *mut BinaryOperationSourceRanges) -> PairZoneObject = __try_key_extraction_impl_binary_operation_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*mut ZoneObject, *mut crate::src::ast::ast::Block, *mut BlockSourceRanges, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut crate::src::ast::ast::Block, *mut BlockSourceRanges, PairZoneObject, *mut *mut crate::src::ast::ast::Block, *mut *mut BlockSourceRanges>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *mut ZoneObject, *mut *mut crate::src::ast::ast::Block, *mut *mut BlockSourceRanges) -> PairZoneObject + Copy, __without_key: impl Fn(*mut *mut crate::src::ast::ast::Block, *mut *mut BlockSourceRanges) -> PairZoneObject + Copy, __args: *mut *mut crate::src::ast::ast::Block, __args_2: *mut *mut BlockSourceRanges) -> PairZoneObject = __try_key_extraction_impl_block_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*mut ZoneObject, *mut CaseClause, *mut CaseClauseSourceRanges, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut CaseClause, *mut CaseClauseSourceRanges, PairZoneObject, *mut *mut CaseClause, *mut *mut CaseClauseSourceRanges>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *mut ZoneObject, *mut *mut CaseClause, *mut *mut CaseClauseSourceRanges) -> PairZoneObject + Copy, __without_key: impl Fn(*mut *mut CaseClause, *mut *mut CaseClauseSourceRanges) -> PairZoneObject + Copy, __args: *mut *mut CaseClause, __args_2: *mut *mut CaseClauseSourceRanges) -> PairZoneObject = __try_key_extraction_impl_case_clause_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*mut ZoneObject, *mut Conditional, *mut ConditionalSourceRanges, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut Conditional, *mut ConditionalSourceRanges, PairZoneObject, *mut *mut Conditional, *mut *mut ConditionalSourceRanges>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *mut ZoneObject, *mut *mut Conditional, *mut *mut ConditionalSourceRanges) -> PairZoneObject + Copy, __without_key: impl Fn(*mut *mut Conditional, *mut *mut ConditionalSourceRanges) -> PairZoneObject + Copy, __args: *mut *mut Conditional, __args_2: *mut *mut ConditionalSourceRanges) -> PairZoneObject = __try_key_extraction_impl_conditional_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*mut ZoneObject, *mut ConditionalChain, *mut ConditionalChainSourceRanges, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut ConditionalChain, *mut ConditionalChainSourceRanges, PairZoneObject, *mut *mut ConditionalChain, *mut *mut ConditionalChainSourceRanges>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *mut ZoneObject, *mut *mut ConditionalChain, *mut *mut ConditionalChainSourceRanges) -> PairZoneObject + Copy, __without_key: impl Fn(*mut *mut ConditionalChain, *mut *mut ConditionalChainSourceRanges) -> PairZoneObject + Copy, __args: *mut *mut ConditionalChain, __args_2: *mut *mut ConditionalChainSourceRanges) -> PairZoneObject = __try_key_extraction_impl_conditional_chain_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*mut ZoneObject, *mut Expression, *mut ExpressionSourceRanges, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut Expression, *mut ExpressionSourceRanges, PairZoneObject, *mut *mut Expression, *mut *mut ExpressionSourceRanges>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *mut ZoneObject, *mut *mut Expression, *mut *mut ExpressionSourceRanges) -> PairZoneObject + Copy, __without_key: impl Fn(*mut *mut Expression, *mut *mut ExpressionSourceRanges) -> PairZoneObject + Copy, __args: *mut *mut Expression, __args_2: *mut *mut ExpressionSourceRanges) -> PairZoneObject = __try_key_extraction_impl_expression_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*mut ZoneObject, *mut FunctionLiteral, *mut FunctionLiteralSourceRanges, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut FunctionLiteral, *mut FunctionLiteralSourceRanges, PairZoneObject, *mut *mut FunctionLiteral, *mut *mut FunctionLiteralSourceRanges>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *mut ZoneObject, *mut *mut FunctionLiteral, *mut *mut FunctionLiteralSourceRanges) -> PairZoneObject + Copy, __without_key: impl Fn(*mut *mut FunctionLiteral, *mut *mut FunctionLiteralSourceRanges) -> PairZoneObject + Copy, __args: *mut *mut FunctionLiteral, __args_2: *mut *mut FunctionLiteralSourceRanges) -> PairZoneObject = __try_key_extraction_impl_function_literal_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*mut ZoneObject, *mut IfStatement, *mut IfStatementSourceRanges, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut IfStatement, *mut IfStatementSourceRanges, PairZoneObject, *mut *mut IfStatement, *mut *mut IfStatementSourceRanges>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *mut ZoneObject, *mut *mut IfStatement, *mut *mut IfStatementSourceRanges) -> PairZoneObject + Copy, __without_key: impl Fn(*mut *mut IfStatement, *mut *mut IfStatementSourceRanges) -> PairZoneObject + Copy, __args: *mut *mut IfStatement, __args_2: *mut *mut IfStatementSourceRanges) -> PairZoneObject = __try_key_extraction_impl_if_statement_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*mut ZoneObject, *mut IterationStatement, *mut IterationStatementSourceRanges, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut IterationStatement, *mut IterationStatementSourceRanges, PairZoneObject, *mut *mut IterationStatement, *mut *mut IterationStatementSourceRanges>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *mut ZoneObject, *mut *mut IterationStatement, *mut *mut IterationStatementSourceRanges) -> PairZoneObject + Copy, __without_key: impl Fn(*mut *mut IterationStatement, *mut *mut IterationStatementSourceRanges) -> PairZoneObject + Copy, __args: *mut *mut IterationStatement, __args_2: *mut *mut IterationStatementSourceRanges) -> PairZoneObject = __try_key_extraction_impl_iteration_statement_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*mut ZoneObject, *mut JumpStatement, *mut JumpStatementSourceRanges, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut JumpStatement, *mut JumpStatementSourceRanges, PairZoneObject, *mut *mut JumpStatement, *mut *mut JumpStatementSourceRanges>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *mut ZoneObject, *mut *mut JumpStatement, *mut *mut JumpStatementSourceRanges) -> PairZoneObject + Copy, __without_key: impl Fn(*mut *mut JumpStatement, *mut *mut JumpStatementSourceRanges) -> PairZoneObject + Copy, __args: *mut *mut JumpStatement, __args_2: *mut *mut JumpStatementSourceRanges) -> PairZoneObject = __try_key_extraction_impl_jump_statement_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*mut ZoneObject, *mut NaryOperation, *mut NaryOperationSourceRanges, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut NaryOperation, *mut NaryOperationSourceRanges, PairZoneObject, *mut *mut NaryOperation, *mut *mut NaryOperationSourceRanges>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *mut ZoneObject, *mut *mut NaryOperation, *mut *mut NaryOperationSourceRanges) -> PairZoneObject + Copy, __without_key: impl Fn(*mut *mut NaryOperation, *mut *mut NaryOperationSourceRanges) -> PairZoneObject + Copy, __args: *mut *mut NaryOperation, __args_2: *mut *mut NaryOperationSourceRanges) -> PairZoneObject = __try_key_extraction_impl_nary_operation_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*mut ZoneObject, *mut Suspend, *mut SuspendSourceRanges, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut Suspend, *mut SuspendSourceRanges, PairZoneObject, *mut *mut Suspend, *mut *mut SuspendSourceRanges>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *mut ZoneObject, *mut *mut Suspend, *mut *mut SuspendSourceRanges) -> PairZoneObject + Copy, __without_key: impl Fn(*mut *mut Suspend, *mut *mut SuspendSourceRanges) -> PairZoneObject + Copy, __args: *mut *mut Suspend, __args_2: *mut *mut SuspendSourceRanges) -> PairZoneObject = __try_key_extraction_impl_suspend_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*mut ZoneObject, *mut SwitchStatement, *mut SwitchStatementSourceRanges, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut SwitchStatement, *mut SwitchStatementSourceRanges, PairZoneObject, *mut *mut SwitchStatement, *mut *mut SwitchStatementSourceRanges>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *mut ZoneObject, *mut *mut SwitchStatement, *mut *mut SwitchStatementSourceRanges) -> PairZoneObject + Copy, __without_key: impl Fn(*mut *mut SwitchStatement, *mut *mut SwitchStatementSourceRanges) -> PairZoneObject + Copy, __args: *mut *mut SwitchStatement, __args_2: *mut *mut SwitchStatementSourceRanges) -> PairZoneObject = __try_key_extraction_impl_switch_statement_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*mut ZoneObject, *mut crate::src::ast::ast::Throw, *mut ThrowSourceRanges, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut crate::src::ast::ast::Throw, *mut ThrowSourceRanges, PairZoneObject, *mut *mut crate::src::ast::ast::Throw, *mut *mut ThrowSourceRanges>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *mut ZoneObject, *mut *mut crate::src::ast::ast::Throw, *mut *mut ThrowSourceRanges) -> PairZoneObject + Copy, __without_key: impl Fn(*mut *mut crate::src::ast::ast::Throw, *mut *mut ThrowSourceRanges) -> PairZoneObject + Copy, __args: *mut *mut crate::src::ast::ast::Throw, __args_2: *mut *mut ThrowSourceRanges) -> PairZoneObject = __try_key_extraction_impl_throw_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*mut ZoneObject, *mut TryCatchStatement, *mut TryCatchStatementSourceRanges, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut TryCatchStatement, *mut TryCatchStatementSourceRanges, PairZoneObject, *mut *mut TryCatchStatement, *mut *mut TryCatchStatementSourceRanges>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *mut ZoneObject, *mut *mut TryCatchStatement, *mut *mut TryCatchStatementSourceRanges) -> PairZoneObject + Copy, __without_key: impl Fn(*mut *mut TryCatchStatement, *mut *mut TryCatchStatementSourceRanges) -> PairZoneObject + Copy, __args: *mut *mut TryCatchStatement, __args_2: *mut *mut TryCatchStatementSourceRanges) -> PairZoneObject = __try_key_extraction_impl_try_catch_statement_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<*mut ZoneObject, *mut TryFinallyStatement, *mut TryFinallyStatementSourceRanges, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut TryFinallyStatement, *mut TryFinallyStatementSourceRanges, PairZoneObject, *mut *mut TryFinallyStatement, *mut *mut TryFinallyStatementSourceRanges>: __try_key_extraction_impl(p1: Self, p2: impl Fn(*const *mut ZoneObject, *mut *mut TryFinallyStatement, *mut *mut TryFinallyStatementSourceRanges) -> PairZoneObject + Copy, __without_key: impl Fn(*mut *mut TryFinallyStatement, *mut *mut TryFinallyStatementSourceRanges) -> PairZoneObject + Copy, __args: *mut *mut TryFinallyStatement, __args_2: *mut *mut TryFinallyStatementSourceRanges) -> PairZoneObject = __try_key_extraction_impl_try_finally_statement_source_ranges);

pub trait CallWithKeyIdentifier<T, U, _Tp, V>: Sized {
    unsafe fn call(
        this: *const Self,
        __key: *const T,
        __args2: U,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, V>>, bool>;
}

pub trait CallWithKey<T, U, V, W>: Sized {
    unsafe fn call(this: *const Self, __key: *const T, __args2: U) -> pair<V, bool>;
}

pub trait CallWithKeyType<_Tp>: Sized {
    unsafe fn call(this: *const Self, __key: *const _Tp, __val: *const _Tp);
}

pub unsafe fn __try_key_extraction_impl_u16(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u16, *mut u16) -> PairU16TreeIterator + Copy,
    p3: impl Fn(u16) -> PairU16TreeIterator + Copy,
    __arg: *mut u16,
) -> PairU16TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_hash_node_move<_KeyT: Copy, T: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<
        _KeyT,
        T,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        _KeyT,
        __hash_table<_KeyT, T, equal_to<_KeyT>>,
    >,
    p3: impl Fn(_KeyT) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool> + Copy,
    __arg: *mut _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    unique_ptr_2<__hash_node<_KeyT, _KeyT>, __hash_node_destructor<allocator<__hash_node<_KeyT, _KeyT>>>>: rt::Destroy,
    T: hashing::Call<_KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
{
    HashTableEmplaceUniqueClosure::<
        _KeyT,
        T,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        _KeyT,
        __hash_table<_KeyT, T, equal_to<_KeyT>>,
    >::call_move::<_KeyT>(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<_KeyT, T, U, V, *const _KeyT, W>,
    p3: impl Fn(X) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool> + Copy,
    __arg: *const _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    HashTableEmplaceUniqueClosure<_KeyT, T, U, V, *const _KeyT, W>:
        CallWithKeyIdentifier<_KeyT, *const _KeyT, _KeyT, _KeyT>,
{
    <HashTableEmplaceUniqueClosure<_KeyT, T, U, V, *const _KeyT, W> as CallWithKeyIdentifier<
        _KeyT,
        *const _KeyT,
        _KeyT,
        _KeyT,
    >>::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_pair_move<_KeyT: Copy, _WithKey: Copy, _WithoutKey: Copy, T: Copy>(
    p1: __priority_tag_1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __arg: *mut _KeyT,
) -> pair<T, bool>
where
    _WithKey: CallWithKey<_KeyT, *mut _KeyT, T, ()>,
{
    <_WithKey as CallWithKey<_KeyT, *mut _KeyT, T, ()>>::call(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_tree_iterator_move<_KeyT: Copy, T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosure<_KeyT, T, allocator<_KeyT>, _KeyT>,
    p3: TreeEmplaceUniqueClosure_4<_KeyT, T, allocator<_KeyT>, _KeyT>,
    __arg: *mut _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut U>, bool>
where
    unique_ptr_2<U, __tree_node_destructor<allocator<U>>>: rt::Destroy,
    __tree<_KeyT, T, allocator<_KeyT>>: FindEqual<_KeyT, (), ()>
        + ConstructNodeI32<_KeyT, unique_ptr_2<U, __tree_node_destructor<allocator<U>>>, _KeyT>,
{
    TreeEmplaceUniqueClosure::<_KeyT, T, allocator<_KeyT>, _KeyT>::call_move::<U>(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_pair<_KeyT: Copy, _WithKey: Copy, _WithoutKey: Copy, T: Copy>(
    p1: __priority_tag_1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __arg: *const _KeyT,
) -> pair<T, bool>
where
    _WithKey: CallWithKey<_KeyT, *const _KeyT, T, ()>,
{
    <_WithKey as CallWithKey<_KeyT, *const _KeyT, T, ()>>::call(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_tree_iterator<_KeyT: Copy, T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosure<_KeyT, T, allocator<_KeyT>, *const _KeyT>,
    p3: TreeEmplaceUniqueClosure_4<_KeyT, T, allocator<_KeyT>, *const _KeyT>,
    __arg: *const _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut U>, bool>
where
    unique_ptr_2<U, __tree_node_destructor<allocator<U>>>: rt::Destroy,
    __tree<_KeyT, T, allocator<_KeyT>>: FindEqual<_KeyT, (), ()>
        + ConstructNodeI32<_KeyT, unique_ptr_2<U, __tree_node_destructor<allocator<U>>>, *const _KeyT>,
{
    TreeEmplaceUniqueClosure::<_KeyT, T, allocator<_KeyT>, *const _KeyT>::call_2::<U>(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_void<_KeyT: Copy, T: Copy>(
    p1: __priority_tag_1,
    __with_key: TreeInsertRangeUniqueClosure<_KeyT, T>,
    p3: TreeInsertRangeUniqueClosure_2<_KeyT, T>,
    __arg: *const _KeyT,
) where
    TreeInsertRangeUniqueClosure<_KeyT, T>: CallWithKeyType<_KeyT>,
{
    <TreeInsertRangeUniqueClosure<_KeyT, T> as CallWithKeyType<_KeyT>>::call(&raw const __with_key, __arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_hash_node<_KeyT: Copy, T: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<
        _KeyT,
        functional::hash<_KeyT>,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        *const _KeyT,
        __hash_table<_KeyT, functional::hash<_KeyT>, equal_to<_KeyT>>,
    >,
    p3: impl Fn(_KeyT) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool> + Copy,
    __arg: *const _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    unique_ptr_2<__hash_node<_KeyT, _KeyT>, __hash_node_destructor<allocator<__hash_node<_KeyT, _KeyT>>>>: rt::Destroy,
    T: functional::Call<_KeyT>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
{
    HashTableEmplaceUniqueClosure::<
        _KeyT,
        functional::hash<_KeyT>,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        *const _KeyT,
        __hash_table<_KeyT, functional::hash<_KeyT>, equal_to<_KeyT>>,
    >::call_5::<T>(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_hash_node_2<_KeyT: Copy, _Arg: Copy, T: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<
        _KeyT,
        functional::hash<_KeyT>,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        _Arg,
        __hash_table<_KeyT, functional::hash<_KeyT>, equal_to<_KeyT>>,
    >,
    p3: impl Fn(_KeyT) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool> + Copy,
    __arg: *mut _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    unique_ptr_2<__hash_node<_KeyT, _KeyT>, __hash_node_destructor<allocator<__hash_node<_KeyT, _KeyT>>>>: rt::Destroy,
    T: functional::Call<_KeyT>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
{
    HashTableEmplaceUniqueClosure::<
        _KeyT,
        functional::hash<_KeyT>,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        _Arg,
        __hash_table<_KeyT, functional::hash<_KeyT>, equal_to<_KeyT>>,
    >::call_6::<T>(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_i32<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *const i32) -> PairI32TreeIterator + Copy,
    p3: impl Fn(T) -> PairI32TreeIterator + Copy,
    __arg: *const i32,
) -> PairI32TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_i32_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut i32) -> PairI32TreeIterator + Copy,
    p3: impl Fn(i32) -> PairI32TreeIterator + Copy,
    __arg: *mut i32,
) -> PairI32TreeIterator {
    __with_key(__arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_shared_ptr<T: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<
        shared_ptr<T>,
        HashSharedPtr<shared_ptr<T>>,
        equal_to<shared_ptr<T>>,
        allocator<shared_ptr<T>>,
        *const shared_ptr<T>,
        __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>,
    >,
    p3: impl Fn(*const shared_ptr<T>) -> pair<__hash_iterator<*mut __hash_node<shared_ptr<T>, shared_ptr<T>>>, bool> + Copy,
    __arg: *const shared_ptr<T>,
) -> pair<__hash_iterator<*mut __hash_node<shared_ptr<T>, shared_ptr<T>>>, bool>
where
    unique_ptr_2<
        __hash_node<shared_ptr<T>, shared_ptr<T>>,
        __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
    >: rt::Destroy,
{
    HashTableEmplaceUniqueClosure::<
        shared_ptr<T>,
        HashSharedPtr<shared_ptr<T>>,
        equal_to<shared_ptr<T>>,
        allocator<shared_ptr<T>>,
        *const shared_ptr<T>,
        __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>,
    >::call::<shared_ptr<T>, *const shared_ptr<T>>(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut string) -> PairStringTreeIterator + Copy,
    p3: impl Fn(*mut string) -> PairStringTreeIterator + Copy,
    __arg: *mut string,
) -> PairStringTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_void_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *const string) + Copy,
    p3: impl Fn(*const string) + Copy,
    __arg: *const string,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_u32<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, *const u32) -> PairU32TreeIterator + Copy,
    p3: impl Fn(T) -> PairU32TreeIterator + Copy,
    __arg: *const u32,
) -> PairU32TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_u32_move<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, *mut u32) -> PairU32TreeIterator + Copy,
    p3: impl Fn(T) -> PairU32TreeIterator + Copy,
    __arg: *mut u32,
) -> PairU32TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_usize(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *mut usize) -> PairUsizeTreeIterator + Copy,
    p3: impl Fn(usize) -> PairUsizeTreeIterator + Copy,
    __arg: *mut usize,
) -> PairUsizeTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_region_allocator_region(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut RegionAllocatorRegion,
        *const *mut RegionAllocatorRegion,
    ) -> PairRegionAllocatorRegionTreeIterator
    + Copy,
    p3: impl Fn(*mut RegionAllocatorRegion) -> PairRegionAllocatorRegionTreeIterator + Copy,
    __arg: *const *mut RegionAllocatorRegion,
) -> PairRegionAllocatorRegionTreeIterator {
    __with_key(__arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_handle<T: Copy, U: Copy, V: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<
        Handle<T>,
        U,
        V,
        ZoneAllocator<Handle<T>>,
        *const Handle<T>,
        HashTableZoneAllocator<Handle<T>, U, V, Handle<T>>,
    >,
    p3: impl Fn(*const Handle<T>) -> pair<__hash_iterator<*mut __hash_node<Handle<T>, Handle<T>>>, bool> + Copy,
    __arg: *const Handle<T>,
) -> pair<__hash_iterator<*mut __hash_node<Handle<T>, Handle<T>>>, bool>
where
    unique_ptr_2<
        __hash_node<Handle<T>, Handle<T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<Handle<T>, Handle<T>>>>,
    >: rt::Destroy,
    U: hash_table::Call<DirectHandle<T>>,
    V: hash_table::CallWithLhs<T>,
{
    HashTableEmplaceUniqueClosure::<
        Handle<T>,
        U,
        V,
        ZoneAllocator<Handle<T>>,
        *const Handle<T>,
        HashTableZoneAllocator<Handle<T>, U, V, Handle<T>>,
    >::call_handle::<*const Handle<T>>(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_instruction_operand<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const InstructionOperand, *const InstructionOperand) -> PairInstructionOperandTreeIterator + Copy,
    p3: impl Fn(T) -> PairInstructionOperandTreeIterator + Copy,
    __arg: *const InstructionOperand,
) -> PairInstructionOperandTreeIterator {
    __with_key(__arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_ptr<T: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<
        *mut T,
        hash<*mut T>,
        equal_to<*mut T>,
        ZoneAllocator<*mut T>,
        *const *mut T,
        HashTableZoneAllocator<*mut T, hash<*mut T>, equal_to<*mut T>, *mut T>,
    >,
    p3: impl Fn(*const *mut T) -> pair<__hash_iterator<*mut __hash_node<*mut T, *mut T>>, bool> + Copy,
    __arg: *const *mut T,
) -> pair<__hash_iterator<*mut __hash_node<*mut T, *mut T>>, bool>
where
    unique_ptr_2<__hash_node<*mut T, *mut T>, __hash_node_destructor<ZoneAllocator<__hash_node<*mut T, *mut T>>>>:
        rt::Destroy,
{
    HashTableEmplaceUniqueClosure::<
        *mut T,
        hash<*mut T>,
        equal_to<*mut T>,
        ZoneAllocator<*mut T>,
        *const *mut T,
        HashTableZoneAllocator<*mut T, hash<*mut T>, equal_to<*mut T>, *mut T>,
    >::call::<*const *mut T, T>(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_node<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut Node, *const *mut Node) -> PairNodeTreeIterator + Copy,
    p3: impl Fn(T) -> PairNodeTreeIterator + Copy,
    __arg: *const *mut Node,
) -> PairNodeTreeIterator {
    __with_key(__arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_op_index<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const OpIndex, *const OpIndex) -> PairOpIndexTreeIterator + Copy,
    p3: impl Fn(T) -> PairOpIndexTreeIterator + Copy,
    __arg: *const OpIndex,
) -> PairOpIndexTreeIterator {
    __with_key(__arg, __arg)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_hash_node_emplace_unique_closure<_KeyT: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<
        _KeyT,
        hash<_KeyT>,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        _KeyT,
        __hash_table<_KeyT, hash<_KeyT>, equal_to<_KeyT>>,
    >,
    p3: HashTableEmplaceUniqueClosureAllocator<_KeyT, hash<_KeyT>, equal_to<_KeyT>, _KeyT>,
    __arg: *mut _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    unique_ptr_2<__hash_node<_KeyT, _KeyT>, __hash_node_destructor<allocator<__hash_node<_KeyT, _KeyT>>>>: rt::Destroy,
    hash<_KeyT>: hashing::Call<*const _KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<*const _KeyT, *const _KeyT>,
    __hash_node<_KeyT, _KeyT>: ConstructWithHash<*mut _KeyT, allocator<__hash_node<_KeyT, _KeyT>>, _KeyT>,
{
    HashTableEmplaceUniqueClosure::<
        _KeyT,
        hash<_KeyT>,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        _KeyT,
        __hash_table<_KeyT, hash<_KeyT>, equal_to<_KeyT>>,
    >::call_3::<_KeyT, *mut _KeyT>(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_hash_node_ref<_KeyT: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<
        _KeyT,
        hash<_KeyT>,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        *mut _KeyT,
        __hash_table<_KeyT, hash<_KeyT>, equal_to<_KeyT>>,
    >,
    p3: impl Fn(*mut _KeyT) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool> + Copy,
    __arg: *mut _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    unique_ptr_2<__hash_node<_KeyT, _KeyT>, __hash_node_destructor<allocator<__hash_node<_KeyT, _KeyT>>>>: rt::Destroy,
    _KeyT: HashValue + Eq,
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

impl<T: Copy> TryKeyExtractionImpl<u16, *mut u16, u16, __tree_node_2<u16>, u16, PairU16TreeIterator, T>
    for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(*const u16, *mut u16) -> PairU16TreeIterator + Copy,
        p3: impl Fn(u16) -> PairU16TreeIterator + Copy,
        __arg: *mut u16,
    ) -> PairU16TreeIterator {
        __try_key_extraction_impl_u16(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<u16, *const u16, u16>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u16, *const u16) + Copy, p3: impl Fn(u16) + Copy, __arg: *const u16) = crate::src::copies::lib::utility::__try_key_extraction_impl_u16);

impl<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    TryKeyExtractionImplEmplaceUniqueClosureClosure<
        _KeyT,
        T,
        U,
        V,
        *const _KeyT,
        W,
        X,
        _KeyT,
        *const _KeyT,
        _KeyT,
        pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>,
        HashTableEmplaceUniqueClosure<_KeyT, T, U, V, *const _KeyT, W>,
    > for __priority_tag_1
where
    HashTableEmplaceUniqueClosure<_KeyT, T, U, V, *const _KeyT, W>:
        CallWithKeyIdentifier<_KeyT, *const _KeyT, _KeyT, _KeyT>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: HashTableEmplaceUniqueClosure<_KeyT, T, U, V, *const _KeyT, W>,
        p3: impl Fn(X) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool> + Copy,
        __arg: *const _KeyT,
    ) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool> {
        __try_key_extraction_impl::<_KeyT, T, U, V, W, X>(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*const CopyAssignable, *const *const CopyAssignable, *const CopyAssignable, __tree_node<*const CopyAssignable, *const CopyAssignable>, *const CopyAssignable, PairCopyAssignableTreeIterator, *const *const CopyAssignable>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *const CopyAssignable, *const *const CopyAssignable) -> PairCopyAssignableTreeIterator + Copy, p3: impl Fn(*const CopyAssignable) -> PairCopyAssignableTreeIterator + Copy, __arg: *const *const CopyAssignable) -> PairCopyAssignableTreeIterator = __try_key_extraction_impl_with_key_copy_assignable);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*const MemoryChunk, *mut *const MemoryChunk, *const MemoryChunk, __tree_node<*const MemoryChunk, *const MemoryChunk>, *const MemoryChunk, PairMemoryChunkTreeIterator, *const MemoryChunk>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *const MemoryChunk, *mut *const MemoryChunk) -> PairMemoryChunkTreeIterator + Copy, p3: impl Fn(*const MemoryChunk) -> PairMemoryChunkTreeIterator + Copy, __arg: *mut *const MemoryChunk) -> PairMemoryChunkTreeIterator = __try_key_extraction_impl_memory_chunk);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*const MoveAssignable, *const *const MoveAssignable, *const MoveAssignable, __tree_node<*const MoveAssignable, *const MoveAssignable>, *const MoveAssignable, PairMoveAssignableTreeIterator, *const *const MoveAssignable>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *const MoveAssignable, *const *const MoveAssignable) -> PairMoveAssignableTreeIterator + Copy, p3: impl Fn(*const MoveAssignable) -> PairMoveAssignableTreeIterator + Copy, __arg: *const *const MoveAssignable) -> PairMoveAssignableTreeIterator = __try_key_extraction_impl_with_key_move_assignable);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*const NotAssignable, *const *const NotAssignable, *const NotAssignable, __tree_node<*const NotAssignable, *const NotAssignable>, *const NotAssignable, PairNotAssignableTreeIterator, *const *const NotAssignable>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *const NotAssignable, *const *const NotAssignable) -> PairNotAssignableTreeIterator + Copy, p3: impl Fn(*const NotAssignable) -> PairNotAssignableTreeIterator + Copy, __arg: *const *const NotAssignable) -> PairNotAssignableTreeIterator = __try_key_extraction_impl_with_key_not_assignable);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*const AstModuleRequest, *mut *const AstModuleRequest, *const AstModuleRequest, __tree_node<*const AstModuleRequest, *const AstModuleRequest>, *mut *const AstModuleRequest, PairAstModuleRequestTreeIterator, *const AstModuleRequest>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *const AstModuleRequest, *mut *const AstModuleRequest) -> PairAstModuleRequestTreeIterator + Copy, p3: impl Fn(*mut *const AstModuleRequest) -> PairAstModuleRequestTreeIterator + Copy, __arg: *mut *const AstModuleRequest) -> PairAstModuleRequestTreeIterator = __try_key_extraction_impl_ast_module_request);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*const Block, *const *const Block, *const Block, __tree_node<*const Block, *const Block>, *const *const Block, PairBlockTreeIterator, *const *const Block>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *const Block, *const *const Block) -> PairBlockTreeIterator + Copy, p3: impl Fn(*const *const Block) -> PairBlockTreeIterator + Copy, __arg: *const *const Block) -> PairBlockTreeIterator = __try_key_extraction_impl_block);

impl<_WithKey: Copy, _WithoutKey: Copy, _KeyT: Copy, T: Copy>
    TryKeyExtractionImplEmplaceUniqueClosure<
        _WithKey,
        _WithoutKey,
        *const _KeyT,
        T,
        _KeyT,
        pair<T, bool>,
        *const _KeyT,
        (),
    > for __priority_tag_1
where
    _WithKey: CallWithKey<_KeyT, *const _KeyT, T, ()>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __arg: *const _KeyT,
    ) -> pair<T, bool> {
        __try_key_extraction_impl_pair::<_KeyT, _WithKey, _WithoutKey, T>(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut BasePage, *const *mut BasePage, *mut BasePage, __tree_node<*mut BasePage, *mut BasePage>, *mut BasePage, PairBasePageTreeIterator, *const *mut BasePage>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut BasePage, *const *mut BasePage) -> PairBasePageTreeIterator + Copy, p3: impl Fn(*mut BasePage) -> PairBasePageTreeIterator + Copy, __arg: *const *mut BasePage) -> PairBasePageTreeIterator = __try_key_extraction_impl_with_key_base_page);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut HeapObjectHeader, *mut *mut HeapObjectHeader, *mut HeapObjectHeader, __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>, *mut HeapObjectHeader, PairHeapObjectHeaderTreeIterator, *mut HeapObjectHeader>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut HeapObjectHeader, *mut *mut HeapObjectHeader) -> PairHeapObjectHeaderTreeIterator + Copy, p3: impl Fn(*mut HeapObjectHeader) -> PairHeapObjectHeaderTreeIterator + Copy, __arg: *mut *mut HeapObjectHeader) -> PairHeapObjectHeaderTreeIterator = __try_key_extraction_impl_heap_object_header_move);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut HeapObjectHeader, *const *mut HeapObjectHeader, *mut HeapObjectHeader, __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>, *mut HeapObjectHeader, PairHeapObjectHeaderTreeIterator, *const *mut HeapObjectHeader>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut HeapObjectHeader, *const *mut HeapObjectHeader) -> PairHeapObjectHeaderTreeIterator + Copy, p3: impl Fn(*mut HeapObjectHeader) -> PairHeapObjectHeaderTreeIterator + Copy, __arg: *const *mut HeapObjectHeader) -> PairHeapObjectHeaderTreeIterator = __try_key_extraction_impl_heap_object_header);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<WeakCallbackItem, *const WeakCallbackItem, WeakCallbackItem, __tree_node<WeakCallbackItem, WeakCallbackItem>, WeakCallbackItem, PairWeakCallbackItemTreeIterator, *const WeakCallbackItem>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const WeakCallbackItem, *const WeakCallbackItem) -> PairWeakCallbackItemTreeIterator + Copy, p3: impl Fn(WeakCallbackItem) -> PairWeakCallbackItemTreeIterator + Copy, __arg: *const WeakCallbackItem) -> PairWeakCallbackItemTreeIterator = __try_key_extraction_impl_weak_callback_item);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<f64, *const f64, f64, __tree_node<f64, f64>, f64, PairF64TreeIterator, *const f64>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const f64, *const f64) -> PairF64TreeIterator + Copy, p3: impl Fn(f64) -> PairF64TreeIterator + Copy, __arg: *const f64) -> PairF64TreeIterator = __try_key_extraction_impl_with_key_f64);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<f32, *const f32, f32, __tree_node_2<f32>, f32, PairF32TreeIterator, *const f32>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const f32, *const f32) -> PairF32TreeIterator + Copy, p3: impl Fn(f32) -> PairF32TreeIterator + Copy, __arg: *const f32) -> PairF32TreeIterator = __try_key_extraction_impl_with_key_f32);

impl<T: Copy> TryKeyExtractionImpl<i32, *const i32, i32, __tree_node_2<i32>, T, PairI32TreeIterator, *const i32>
    for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(*const i32, *const i32) -> PairI32TreeIterator + Copy,
        p3: impl Fn(T) -> PairI32TreeIterator + Copy,
        __arg: *const i32,
    ) -> PairI32TreeIterator {
        __try_key_extraction_impl_i32::<T>(p1, __with_key, p3, __arg)
    }
}

impl TryKeyExtractionImpl<i32, *mut i32, i32, __tree_node_2<i32>, i32, PairI32TreeIterator, i32> for __priority_tag_1 {
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(*const i32, *mut i32) -> PairI32TreeIterator + Copy,
        p3: impl Fn(i32) -> PairI32TreeIterator + Copy,
        __arg: *mut i32,
    ) -> PairI32TreeIterator {
        __try_key_extraction_impl_i32_move(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<i32, *const i32, i32>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const i32) + Copy, p3: impl Fn(i32) + Copy, __arg: *const i32) = __try_key_extraction_impl_with_key_i32);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<i64, *const i64, i64, __tree_node<i64, i64>, i64, PairI64TreeIterator, *const i64>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i64, *const i64) -> PairI64TreeIterator + Copy, p3: impl Fn(i64) -> PairI64TreeIterator + Copy, __arg: *const i64) -> PairI64TreeIterator = __try_key_extraction_impl_with_key_i64);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<isize, *const isize, isize, __tree_node<isize, isize>, isize, PairIsizeTreeIterator, *const isize>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const isize, *const isize) -> PairIsizeTreeIterator + Copy, p3: impl Fn(isize) -> PairIsizeTreeIterator + Copy, __arg: *const isize) -> PairIsizeTreeIterator = __try_key_extraction_impl_with_key_isize);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<isize, *mut isize, isize, __tree_node<isize, isize>, isize, PairIsizeTreeIterator, isize>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const isize, *mut isize) -> PairIsizeTreeIterator + Copy, p3: impl Fn(isize) -> PairIsizeTreeIterator + Copy, __arg: *mut isize) -> PairIsizeTreeIterator = __try_key_extraction_impl_with_key_isize_move);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<RuneRange, *const RuneRange, RuneRange, __tree_node_2<RuneRange>, RuneRange, PairRuneRangeTreeIterator, *const RuneRange>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const RuneRange, *const RuneRange) -> PairRuneRangeTreeIterator + Copy, p3: impl Fn(RuneRange) -> PairRuneRangeTreeIterator + Copy, __arg: *const RuneRange) -> PairRuneRangeTreeIterator = __try_key_extraction_impl_with_key_rune_range);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<RuneRange, *mut RuneRange, RuneRange, __tree_node_2<RuneRange>, RuneRange, PairRuneRangeTreeIterator, RuneRange>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const RuneRange, *mut RuneRange) -> PairRuneRangeTreeIterator + Copy, p3: impl Fn(RuneRange) -> PairRuneRangeTreeIterator + Copy, __arg: *mut RuneRange) -> PairRuneRangeTreeIterator = __try_key_extraction_impl_with_key_rune_range_move);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<i16, *const i16, i16, __tree_node_2<i16>, i16, PairI16TreeIterator, *const i16>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i16, *const i16) -> PairI16TreeIterator + Copy, p3: impl Fn(i16) -> PairI16TreeIterator + Copy, __arg: *const i16) -> PairI16TreeIterator = __try_key_extraction_impl_with_key_i16);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<i8, *const i8, i8, __tree_node_2<i8>, i8, PairI8TreeIterator, *const i8>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i8, *const i8) -> PairI8TreeIterator + Copy, p3: impl Fn(i8) -> PairI8TreeIterator + Copy, __arg: *const i8) -> PairI8TreeIterator = __try_key_extraction_impl_with_key_i8);
#[cfg(feature = "shell")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<shared_ptr<Worker>, *mut shared_ptr<Worker>, shared_ptr<Worker>, __tree_node<shared_ptr<Worker>, shared_ptr<Worker>>, *mut shared_ptr<Worker>, pair<TreeIteratorWorker, bool>, shared_ptr<Worker>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const shared_ptr<Worker>, *mut shared_ptr<Worker>) -> pair<TreeIteratorWorker, bool> + Copy, p3: impl Fn(*mut shared_ptr<Worker>) -> pair<TreeIteratorWorker, bool> + Copy, __arg: *mut shared_ptr<Worker>) -> pair<TreeIteratorWorker, bool> = crate::src::d8::copies::lib::utility::__try_key_extraction_impl);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<shared_ptr<NativeModule>, *mut shared_ptr<NativeModule>, shared_ptr<NativeModule>, __tree_node<shared_ptr<NativeModule>, shared_ptr<NativeModule>>, *mut shared_ptr<NativeModule>, pair<TreeIteratorNativeModule, bool>, shared_ptr<NativeModule>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const shared_ptr<NativeModule>, *mut shared_ptr<NativeModule>) -> pair<TreeIteratorNativeModule, bool> + Copy, p3: impl Fn(*mut shared_ptr<NativeModule>) -> pair<TreeIteratorNativeModule, bool> + Copy, __arg: *mut shared_ptr<NativeModule>) -> pair<TreeIteratorNativeModule, bool> = __try_key_extraction_impl_native_module);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<string, *const string, string, __tree_node<string, string>, *const string, PairStringTreeIterator, *const string>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const string) -> PairStringTreeIterator + Copy, p3: impl Fn(*const string) -> PairStringTreeIterator + Copy, __arg: *const string) -> PairStringTreeIterator = __try_key_extraction_impl_string_2);

impl
    TryKeyExtractionImpl<
        string,
        *mut string,
        string,
        __tree_node<string, string>,
        *mut string,
        PairStringTreeIterator,
        string,
    > for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(*const string, *mut string) -> PairStringTreeIterator + Copy,
        p3: impl Fn(*mut string) -> PairStringTreeIterator + Copy,
        __arg: *mut string,
    ) -> PairStringTreeIterator {
        __try_key_extraction_impl_string(p1, __with_key, p3, __arg)
    }
}

impl TryKeyExtractionImplString<string, *const string, *const string> for __priority_tag_1 {
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(*const string, *const string) + Copy,
        p3: impl Fn(*const string) + Copy,
        __arg: *const string,
    ) {
        __try_key_extraction_impl_void_string(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<string_view, *const string_view, string_view>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string_view, *const string_view) + Copy, p3: impl Fn(string_view) + Copy, __arg: *const string_view) = __try_key_extraction_impl_string_view);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<TupleValueNode, *const TupleValueNode, TupleValueNode, __tree_node<TupleValueNode, TupleValueNode>, *const TupleValueNode, PairValueNodeTupleTreeIterator, *const TupleValueNode>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const TupleValueNode, *const TupleValueNode) -> PairValueNodeTupleTreeIterator + Copy, p3: impl Fn(*const TupleValueNode) -> PairValueNodeTupleTreeIterator + Copy, __arg: *const TupleValueNode) -> PairValueNodeTupleTreeIterator = __try_key_extraction_impl_value_node_tuple_value_node);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<TupleValueNode, *const TupleValueNode, *const TupleValueNode>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const TupleValueNode, *const TupleValueNode) + Copy, p3: impl Fn(*const TupleValueNode) + Copy, __arg: *const TupleValueNode) = __try_key_extraction_impl_value_node_tuple_void);
#[cfg(feature = "testing")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<Expectation, *const Expectation, Expectation, __tree_node<Expectation, Expectation>, *const Expectation, PairExpectationTreeIterator, *const Expectation>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const Expectation, *const Expectation) -> PairExpectationTreeIterator + Copy, p3: impl Fn(*const Expectation) -> PairExpectationTreeIterator + Copy, __arg: *const Expectation) -> PairExpectationTreeIterator = __try_key_extraction_impl_expectation);
#[cfg(feature = "testing")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut UntypedFunctionMockerBase, *const *mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase, __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>, *mut UntypedFunctionMockerBase, PairUntypedFunctionMockerBaseTreeIterator, *const *mut UntypedFunctionMockerBase>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut UntypedFunctionMockerBase, *const *mut UntypedFunctionMockerBase) -> PairUntypedFunctionMockerBaseTreeIterator + Copy, p3: impl Fn(*mut UntypedFunctionMockerBase) -> PairUntypedFunctionMockerBaseTreeIterator + Copy, __arg: *const *mut UntypedFunctionMockerBase) -> PairUntypedFunctionMockerBaseTreeIterator = __try_key_extraction_impl_untyped_function_mocker_base);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<u8, *const u8, u8, __tree_node_2<u8>, u8, PairU8TreeIterator, *const u8>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u8, *const u8) -> PairU8TreeIterator + Copy, p3: impl Fn(u8) -> PairU8TreeIterator + Copy, __arg: *const u8) -> PairU8TreeIterator = __try_key_extraction_impl_with_key_u8);

impl<T: Copy> TryKeyExtractionImpl<u32, *const u32, u32, __tree_node_2<u32>, T, PairU32TreeIterator, *const u32>
    for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(*const u32, *const u32) -> PairU32TreeIterator + Copy,
        p3: impl Fn(T) -> PairU32TreeIterator + Copy,
        __arg: *const u32,
    ) -> PairU32TreeIterator {
        __try_key_extraction_impl_u32::<T>(p1, __with_key, p3, __arg)
    }
}

impl<T: Copy> TryKeyExtractionImpl<u32, *mut u32, u32, __tree_node_2<u32>, T, PairU32TreeIterator, u32>
    for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(*const u32, *mut u32) -> PairU32TreeIterator + Copy,
        p3: impl Fn(T) -> PairU32TreeIterator + Copy,
        __arg: *mut u32,
    ) -> PairU32TreeIterator {
        __try_key_extraction_impl_u32_move::<T>(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "redline")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<u32, *mut u32, u32>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *mut u32) + Copy, p3: impl Fn(u32) + Copy, __arg: *mut u32) = crate::experimental::redline::copies::lib::utility::__try_key_extraction_impl_u32);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<u64, *const u64, u64, __tree_node<u64, u64>, u64, PairU64TreeIterator, *const u64>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u64, *const u64) -> PairU64TreeIterator + Copy, p3: impl Fn(u64) -> PairU64TreeIterator + Copy, __arg: *const u64) -> PairU64TreeIterator = __try_key_extraction_impl_with_key_u64);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<usize, *const usize, usize, __tree_node<usize, usize>, usize, PairUsizeTreeIterator, *const usize>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *const usize) -> PairUsizeTreeIterator + Copy, p3: impl Fn(usize) -> PairUsizeTreeIterator + Copy, __arg: *const usize) -> PairUsizeTreeIterator = crate::src::copies::lib::utility::__try_key_extraction_impl_usize);

impl TryKeyExtractionImpl<usize, *mut usize, usize, __tree_node<usize, usize>, usize, PairUsizeTreeIterator, usize>
    for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(*const usize, *mut usize) -> PairUsizeTreeIterator + Copy,
        p3: impl Fn(usize) -> PairUsizeTreeIterator + Copy,
        __arg: *mut usize,
    ) -> PairUsizeTreeIterator {
        __try_key_extraction_impl_usize(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<usize, *const usize, usize>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *const usize) + Copy, p3: impl Fn(usize) + Copy, __arg: *const usize) = __try_key_extraction_impl_with_key_usize);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<u16, *const u16, u16, __tree_node_2<u16>, u16, PairU16TreeIterator, *const u16>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u16, *const u16) -> PairU16TreeIterator + Copy, p3: impl Fn(u16) -> PairU16TreeIterator + Copy, __arg: *const u16) -> PairU16TreeIterator = __try_key_extraction_impl_with_key_u16);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<AddressRegion, *const AddressRegion, AddressRegion, __tree_node<AddressRegion, AddressRegion>, AddressRegion, PairAddressRegion, *const AddressRegion>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const AddressRegion, *const AddressRegion) -> PairAddressRegion + Copy, p3: impl Fn(AddressRegion) -> PairAddressRegion + Copy, __arg: *const AddressRegion) -> PairAddressRegion = __try_key_extraction_impl_address_region);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<AddressRegion, *mut AddressRegion, AddressRegion, __tree_node<AddressRegion, AddressRegion>, AddressRegion, PairAddressRegion, AddressRegion>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const AddressRegion, *mut AddressRegion) -> PairAddressRegion + Copy, p3: impl Fn(AddressRegion) -> PairAddressRegion + Copy, __arg: *mut AddressRegion) -> PairAddressRegion = __try_key_extraction_impl_address_region_move);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<AddressRegion, *const AddressRegion, AddressRegion>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const AddressRegion, *const AddressRegion) + Copy, p3: impl Fn(AddressRegion) + Copy, __arg: *const AddressRegion) = __try_key_extraction_impl_with_key_address_region);

impl
    TryKeyExtractionImpl<
        *mut RegionAllocatorRegion,
        *const *mut RegionAllocatorRegion,
        *mut RegionAllocatorRegion,
        __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        *mut RegionAllocatorRegion,
        PairRegionAllocatorRegionTreeIterator,
        *const *mut RegionAllocatorRegion,
    > for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(
            *const *mut RegionAllocatorRegion,
            *const *mut RegionAllocatorRegion,
        ) -> PairRegionAllocatorRegionTreeIterator
        + Copy,
        p3: impl Fn(*mut RegionAllocatorRegion) -> PairRegionAllocatorRegionTreeIterator + Copy,
        __arg: *const *mut RegionAllocatorRegion,
    ) -> PairRegionAllocatorRegionTreeIterator {
        __try_key_extraction_impl_region_allocator_region(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<Builtin, *mut Builtin, Builtin, __tree_node_2<i32>, Builtin, PairI32TreeIterator, *mut Builtin>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const Builtin, *mut Builtin) -> PairI32TreeIterator + Copy, p3: impl Fn(Builtin) -> PairI32TreeIterator + Copy, __arg: *mut Builtin) -> PairI32TreeIterator = __try_key_extraction_impl_builtin);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<ElementsKind, *const ElementsKind, ElementsKind, __tree_node_2<ElementsKind>, ElementsKind, PairElementsKindTreeIterator, *const ElementsKind>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const ElementsKind, *const ElementsKind) -> PairElementsKindTreeIterator + Copy, p3: impl Fn(ElementsKind) -> PairElementsKindTreeIterator + Copy, __arg: *const ElementsKind) -> PairElementsKindTreeIterator = __try_key_extraction_impl_elements_kind_elements_kind);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<ElementsKind, *mut ElementsKind, ElementsKind, __tree_node_2<ElementsKind>, ElementsKind, PairElementsKindTreeIterator, ElementsKind>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const ElementsKind, *mut ElementsKind) -> PairElementsKindTreeIterator + Copy, p3: impl Fn(ElementsKind) -> PairElementsKindTreeIterator + Copy, __arg: *mut ElementsKind) -> PairElementsKindTreeIterator = __try_key_extraction_impl_elements_kind_move);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<ElementsKind, *const ElementsKind, ElementsKind>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const ElementsKind, *const ElementsKind) + Copy, p3: impl Fn(ElementsKind) + Copy, __arg: *const ElementsKind) = __try_key_extraction_impl_elements_kind_void);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<Handle<SourceTextModule>, *mut Handle<SourceTextModule>, Handle<SourceTextModule>, __tree_node<Handle<SourceTextModule>, Handle<SourceTextModule>>, *mut Handle<SourceTextModule>, pair<TreeIteratorSourceTextModule, bool>, Handle<SourceTextModule>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const Handle<SourceTextModule>, *mut Handle<SourceTextModule>) -> pair<TreeIteratorSourceTextModule, bool> + Copy, p3: impl Fn(*mut Handle<SourceTextModule>) -> pair<TreeIteratorSourceTextModule, bool> + Copy, __arg: *mut Handle<SourceTextModule>) -> pair<TreeIteratorSourceTextModule, bool> = __try_key_extraction_impl_source_text_module);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut NormalPage, *mut *mut NormalPage, *mut NormalPage, __tree_node<*mut NormalPage, *mut NormalPage>, *mut NormalPage, PairNormalPageTreeIterator, *mut NormalPage>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut NormalPage, *mut *mut NormalPage) -> PairNormalPageTreeIterator + Copy, p3: impl Fn(*mut NormalPage) -> PairNormalPageTreeIterator + Copy, __arg: *mut *mut NormalPage) -> PairNormalPageTreeIterator = __try_key_extraction_impl_with_key_normal_page);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<PositionTableEntry, *const PositionTableEntry, PositionTableEntry>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const PositionTableEntry, *const PositionTableEntry) + Copy, p3: impl Fn(PositionTableEntry) + Copy, __arg: *const PositionTableEntry) = __try_key_extraction_impl_with_key_position_table_entry);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>, *const SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>, SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>, __tree_node_2<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>, SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>, pair<TreeIteratorSegmentedTableSegment, bool>, *const SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>, *const SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>) -> pair<TreeIteratorSegmentedTableSegment, bool> + Copy, p3: impl Fn(SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>) -> pair<TreeIteratorSegmentedTableSegment, bool> + Copy, __arg: *const SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>) -> pair<TreeIteratorSegmentedTableSegment, bool> = __try_key_extraction_impl_segmented_table_segment);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, *const SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, __tree_node_2<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>, SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, pair<TreeIteratorSegmentedTableSegment_2, bool>, *const SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, *const SegmentedTableSegment<ExternalPointerTableEntry, 536870912>) -> pair<TreeIteratorSegmentedTableSegment_2, bool> + Copy, p3: impl Fn(SegmentedTableSegment<ExternalPointerTableEntry, 536870912>) -> pair<TreeIteratorSegmentedTableSegment_2, bool> + Copy, __arg: *const SegmentedTableSegment<ExternalPointerTableEntry, 536870912>) -> pair<TreeIteratorSegmentedTableSegment_2, bool> = __try_key_extraction_impl_segmented_table_segment_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<SegmentedTableSegment<JSDispatchEntry, 536870912>, *const SegmentedTableSegment<JSDispatchEntry, 536870912>, SegmentedTableSegment<JSDispatchEntry, 536870912>, __tree_node_2<SegmentedTableSegment<JSDispatchEntry, 536870912>>, SegmentedTableSegment<JSDispatchEntry, 536870912>, pair<TreeIteratorSegmentedTableSegment_3, bool>, *const SegmentedTableSegment<JSDispatchEntry, 536870912>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const SegmentedTableSegment<JSDispatchEntry, 536870912>, *const SegmentedTableSegment<JSDispatchEntry, 536870912>) -> pair<TreeIteratorSegmentedTableSegment_3, bool> + Copy, p3: impl Fn(SegmentedTableSegment<JSDispatchEntry, 536870912>) -> pair<TreeIteratorSegmentedTableSegment_3, bool> + Copy, __arg: *const SegmentedTableSegment<JSDispatchEntry, 536870912>) -> pair<TreeIteratorSegmentedTableSegment_3, bool> = __try_key_extraction_impl_segmented_table_segment_3);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>, *const SegmentedTableSegment<TrustedPointerTableEntry, 67108864>, SegmentedTableSegment<TrustedPointerTableEntry, 67108864>, __tree_node_2<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>, SegmentedTableSegment<TrustedPointerTableEntry, 67108864>, pair<TreeIteratorSegmentedTableSegment_4, bool>, *const SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const SegmentedTableSegment<TrustedPointerTableEntry, 67108864>, *const SegmentedTableSegment<TrustedPointerTableEntry, 67108864>) -> pair<TreeIteratorSegmentedTableSegment_4, bool> + Copy, p3: impl Fn(SegmentedTableSegment<TrustedPointerTableEntry, 67108864>) -> pair<TreeIteratorSegmentedTableSegment_4, bool> + Copy, __arg: *const SegmentedTableSegment<TrustedPointerTableEntry, 67108864>) -> pair<TreeIteratorSegmentedTableSegment_4, bool> = __try_key_extraction_impl_segmented_table_segment_4);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<Tagged<AccessorPair>, *const Tagged<AccessorPair>, Tagged<AccessorPair>, __tree_node<Tagged<AccessorPair>, Tagged<AccessorPair>>, Tagged<AccessorPair>, pair<TreeIteratorAccessorPair, bool>, *const Tagged<AccessorPair>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const Tagged<AccessorPair>, *const Tagged<AccessorPair>) -> pair<TreeIteratorAccessorPair, bool> + Copy, p3: impl Fn(Tagged<AccessorPair>) -> pair<TreeIteratorAccessorPair, bool> + Copy, __arg: *const Tagged<AccessorPair>) -> pair<TreeIteratorAccessorPair, bool> = __try_key_extraction_impl_accessor_pair);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<TaggedSmi, *mut TaggedSmi, TaggedSmi, __tree_node<TaggedSmi, TaggedSmi>, TaggedSmi, PairSmiTreeIterator, TaggedSmi>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const TaggedSmi, *mut TaggedSmi) -> PairSmiTreeIterator + Copy, p3: impl Fn(TaggedSmi) -> PairSmiTreeIterator + Copy, __arg: *mut TaggedSmi) -> PairSmiTreeIterator = __try_key_extraction_impl_with_key_smi);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut Variable, *mut *mut Variable, *mut Variable, __tree_node<*mut Variable, *mut Variable>, *mut Variable, PairVariablePtrTreeIterator, *mut Variable>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Variable, *mut *mut Variable) -> PairVariablePtrTreeIterator + Copy, p3: impl Fn(*mut Variable) -> PairVariablePtrTreeIterator + Copy, __arg: *mut *mut Variable) -> PairVariablePtrTreeIterator = __try_key_extraction_impl_variable);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut CodeAssemblerVariableImpl, *const *mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl, __tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>, *const *mut CodeAssemblerVariableImpl, PairCodeAssemblerVariableImplTreeIterator, *const *mut CodeAssemblerVariableImpl>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut CodeAssemblerVariableImpl, *const *mut CodeAssemblerVariableImpl) -> PairCodeAssemblerVariableImplTreeIterator + Copy, p3: impl Fn(*const *mut CodeAssemblerVariableImpl) -> PairCodeAssemblerVariableImplTreeIterator + Copy, __arg: *const *mut CodeAssemblerVariableImpl) -> PairCodeAssemblerVariableImplTreeIterator = __try_key_extraction_impl_code_assembler_variable_impl);

#[cfg(feature = "v8")]
impl<T: Copy>
    TryKeyExtractionImpl<
        InstructionOperand,
        *const InstructionOperand,
        InstructionOperand,
        __tree_node<InstructionOperand, InstructionOperand>,
        T,
        PairInstructionOperandTreeIterator,
        *const InstructionOperand,
    > for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(*const InstructionOperand, *const InstructionOperand) -> PairInstructionOperandTreeIterator
        + Copy,
        p3: impl Fn(T) -> PairInstructionOperandTreeIterator + Copy,
        __arg: *const InstructionOperand,
    ) -> PairInstructionOperandTreeIterator {
        __try_key_extraction_impl_instruction_operand::<T>(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<InstructionOperand, *const InstructionOperand, *const InstructionOperand>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const InstructionOperand, *const InstructionOperand) + Copy, p3: impl Fn(*const InstructionOperand) + Copy, __arg: *const InstructionOperand) = crate::src::copies::lib::utility::__try_key_extraction_impl_instruction_operand);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<JSInliningHeuristicCandidate, *const JSInliningHeuristicCandidate, JSInliningHeuristicCandidate, __tree_node<JSInliningHeuristicCandidate, JSInliningHeuristicCandidate>, *const JSInliningHeuristicCandidate, PairJSInliningHeuristicCandidateTreeIterator, *const JSInliningHeuristicCandidate>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const JSInliningHeuristicCandidate, *const JSInliningHeuristicCandidate) -> PairJSInliningHeuristicCandidateTreeIterator + Copy, p3: impl Fn(*const JSInliningHeuristicCandidate) -> PairJSInliningHeuristicCandidateTreeIterator + Copy, __arg: *const JSInliningHeuristicCandidate) -> PairJSInliningHeuristicCandidateTreeIterator = __try_key_extraction_impl_js_inlining_heuristic_candidate);

#[cfg(feature = "v8")]
impl<T: Copy>
    TryKeyExtractionImpl<
        *mut Node,
        *const *mut Node,
        *mut Node,
        __tree_node<*mut Node, *mut Node>,
        T,
        PairNodeTreeIterator,
        *const *mut Node,
    > for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(*const *mut Node, *const *mut Node) -> PairNodeTreeIterator + Copy,
        p3: impl Fn(T) -> PairNodeTreeIterator + Copy,
        __arg: *const *mut Node,
    ) -> PairNodeTreeIterator {
        __try_key_extraction_impl_node::<T>(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<RpoNumber, *const RpoNumber, RpoNumber, __tree_node_2<RpoNumber>, *const RpoNumber, PairRpoNumberTreeIterator, *const RpoNumber>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const RpoNumber, *const RpoNumber) -> PairRpoNumberTreeIterator + Copy, p3: impl Fn(*const RpoNumber) -> PairRpoNumberTreeIterator + Copy, __arg: *const RpoNumber) -> PairRpoNumberTreeIterator = __try_key_extraction_impl_rpo_number);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<RpoNumber, *mut RpoNumber, RpoNumber, __tree_node_2<RpoNumber>, RpoNumber, PairRpoNumberTreeIterator, RpoNumber>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const RpoNumber, *mut RpoNumber) -> PairRpoNumberTreeIterator + Copy, p3: impl Fn(RpoNumber) -> PairRpoNumberTreeIterator + Copy, __arg: *mut RpoNumber) -> PairRpoNumberTreeIterator = __try_key_extraction_impl_rpo_number_move);

#[cfg(feature = "v8")]
impl<T: Copy>
    TryKeyExtractionImpl<
        OpIndex,
        *const OpIndex,
        OpIndex,
        __tree_node_2<OpIndex>,
        T,
        PairOpIndexTreeIterator,
        *const OpIndex,
    > for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(*const OpIndex, *const OpIndex) -> PairOpIndexTreeIterator + Copy,
        p3: impl Fn(T) -> PairOpIndexTreeIterator + Copy,
        __arg: *const OpIndex,
    ) -> PairOpIndexTreeIterator {
        __try_key_extraction_impl_op_index::<T>(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<OpIndex, *const OpIndex, OpIndex>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const OpIndex, *const OpIndex) + Copy, p3: impl Fn(OpIndex) + Copy, __arg: *const OpIndex) = __try_key_extraction_impl_with_key_op_index);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<StoreLoadInfo<StoreOp>, *const StoreLoadInfo<StoreOp>, StoreLoadInfo<StoreOp>, __tree_node<StoreLoadInfo<StoreOp>, StoreLoadInfo<StoreOp>>, *const StoreLoadInfo<StoreOp>, pair<TreeIteratorStoreOp, bool>, *const StoreLoadInfo<StoreOp>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const StoreLoadInfo<StoreOp>, *const StoreLoadInfo<StoreOp>) -> pair<TreeIteratorStoreOp, bool> + Copy, p3: impl Fn(*const StoreLoadInfo<StoreOp>) -> pair<TreeIteratorStoreOp, bool> + Copy, __arg: *const StoreLoadInfo<StoreOp>) -> pair<TreeIteratorStoreOp, bool> = __try_key_extraction_impl_store_op);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut BasicBlock, *mut *mut BasicBlock, *mut BasicBlock, __tree_node<*mut BasicBlock, *mut BasicBlock>, *mut BasicBlock, PairBasicBlockTreeIterator, *mut BasicBlock>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut BasicBlock, *mut *mut BasicBlock) -> PairBasicBlockTreeIterator + Copy, p3: impl Fn(*mut BasicBlock) -> PairBasicBlockTreeIterator + Copy, __arg: *mut *mut BasicBlock) -> PairBasicBlockTreeIterator = __try_key_extraction_impl_basic_block_move);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<*mut BasicBlock, *const *mut BasicBlock, *mut BasicBlock>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut BasicBlock, *const *mut BasicBlock) + Copy, p3: impl Fn(*mut BasicBlock) + Copy, __arg: *const *mut BasicBlock) = __try_key_extraction_impl_basic_block);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut InlinedAllocation, *const *mut InlinedAllocation, *mut InlinedAllocation, __tree_node<*mut InlinedAllocation, *mut InlinedAllocation>, *const *mut InlinedAllocation, PairInlinedAllocationTreeIterator, *const *mut InlinedAllocation>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut InlinedAllocation, *const *mut InlinedAllocation) -> PairInlinedAllocationTreeIterator + Copy, p3: impl Fn(*const *mut InlinedAllocation) -> PairInlinedAllocationTreeIterator + Copy, __arg: *const *mut InlinedAllocation) -> PairInlinedAllocationTreeIterator = __try_key_extraction_impl_inlined_allocation_inlined_allocation);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<*mut InlinedAllocation, *const *mut InlinedAllocation, *const *mut InlinedAllocation>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut InlinedAllocation, *const *mut InlinedAllocation) + Copy, p3: impl Fn(*const *mut InlinedAllocation) + Copy, __arg: *const *mut InlinedAllocation) = __try_key_extraction_impl_inlined_allocation_void);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<PropertyKey, *const PropertyKey, PropertyKey, __tree_node<PropertyKey, PropertyKey>, *const PropertyKey, PairPropertyKeyTreeIterator, *const PropertyKey>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const PropertyKey, *const PropertyKey) -> PairPropertyKeyTreeIterator + Copy, p3: impl Fn(*const PropertyKey) -> PairPropertyKeyTreeIterator + Copy, __arg: *const PropertyKey) -> PairPropertyKeyTreeIterator = __try_key_extraction_impl_property_key_property_key);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<PropertyKey, *mut PropertyKey, PropertyKey, __tree_node<PropertyKey, PropertyKey>, *mut PropertyKey, PairPropertyKeyTreeIterator, PropertyKey>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const PropertyKey, *mut PropertyKey) -> PairPropertyKeyTreeIterator + Copy, p3: impl Fn(*mut PropertyKey) -> PairPropertyKeyTreeIterator + Copy, __arg: *mut PropertyKey) -> PairPropertyKeyTreeIterator = __try_key_extraction_impl_property_key_move);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<PropertyKey, *const PropertyKey, *const PropertyKey>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const PropertyKey, *const PropertyKey) + Copy, p3: impl Fn(*const PropertyKey) + Copy, __arg: *const PropertyKey) = __try_key_extraction_impl_property_key_void);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut ValueNode, *mut *mut ValueNode, *mut ValueNode, __tree_node<*mut ValueNode, *mut ValueNode>, *mut *mut ValueNode, PairValueNodeTreeIterator, *mut ValueNode>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut ValueNode, *mut *mut ValueNode) -> PairValueNodeTreeIterator + Copy, p3: impl Fn(*mut *mut ValueNode) -> PairValueNodeTreeIterator + Copy, __arg: *mut *mut ValueNode) -> PairValueNodeTreeIterator = __try_key_extraction_impl_value_node_move);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut ValueNode, *const *mut ValueNode, *mut ValueNode, __tree_node<*mut ValueNode, *mut ValueNode>, *const *mut ValueNode, PairValueNodeTreeIterator, *const *mut ValueNode>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut ValueNode, *const *mut ValueNode) -> PairValueNodeTreeIterator + Copy, p3: impl Fn(*const *mut ValueNode) -> PairValueNodeTreeIterator + Copy, __arg: *const *mut ValueNode) -> PairValueNodeTreeIterator = __try_key_extraction_impl_value_node_value_node);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<*mut ValueNode, *const *mut ValueNode, *const *mut ValueNode>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut ValueNode, *const *mut ValueNode) + Copy, p3: impl Fn(*const *mut ValueNode) + Copy, __arg: *const *mut ValueNode) = __try_key_extraction_impl_value_node_void);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut regexp_nodes::Node, *const *mut regexp_nodes::Node, *mut regexp_nodes::Node, __tree_node<*mut regexp_nodes::Node, *mut regexp_nodes::Node>, *mut regexp_nodes::Node, PairNodeTreeIterator_2, *const *mut regexp_nodes::Node>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut regexp_nodes::Node, *const *mut regexp_nodes::Node) -> PairNodeTreeIterator_2 + Copy, p3: impl Fn(*mut regexp_nodes::Node) -> PairNodeTreeIterator_2 + Copy, __arg: *const *mut regexp_nodes::Node) -> PairNodeTreeIterator_2 = __try_key_extraction_impl_with_key_node);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<String16, *const String16, String16, __tree_node<String16, String16>, *const String16, PairString16TreeIterator, *const String16>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const String16, *const String16) -> PairString16TreeIterator + Copy, p3: impl Fn(*const String16) -> PairString16TreeIterator + Copy, __arg: *const String16) -> PairString16TreeIterator = __try_key_extraction_impl_string16);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut rt::c_void, *mut *mut rt::c_void, *mut rt::c_void, __tree_node<*mut rt::c_void, *mut rt::c_void>, *mut rt::c_void, PairVoidTreeIterator, *mut rt::c_void>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut rt::c_void, *mut *mut rt::c_void) -> PairVoidTreeIterator + Copy, p3: impl Fn(*mut rt::c_void) -> PairVoidTreeIterator + Copy, __arg: *mut *mut rt::c_void) -> PairVoidTreeIterator = __try_key_extraction_impl_with_key_void_move);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut rt::c_void, *const *mut rt::c_void, *mut rt::c_void, __tree_node<*mut rt::c_void, *mut rt::c_void>, *mut rt::c_void, PairVoidTreeIterator, *const *mut rt::c_void>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut rt::c_void, *const *mut rt::c_void) -> PairVoidTreeIterator + Copy, p3: impl Fn(*mut rt::c_void) -> PairVoidTreeIterator + Copy, __arg: *const *mut rt::c_void) -> PairVoidTreeIterator = crate::src::copies::lib::utility::__try_key_extraction_impl_void);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<*mut rt::c_void, *const *mut rt::c_void, *mut rt::c_void>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut rt::c_void, *const *mut rt::c_void) + Copy, p3: impl Fn(*mut rt::c_void) + Copy, __arg: *const *mut rt::c_void) = __try_key_extraction_impl_with_key_void);

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_pair_hash_value_type<_KeyT: Copy, T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        ZoneAllocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        HashTableZoneAllocator<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >,
    p3: impl Fn(
        *mut pair<_KeyT, T>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __arg: *mut pair<_KeyT, T>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<_KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
    HashTableZoneAllocator<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        pair<_KeyT, T>,
    >: ConstructNodeHashBlock<_KeyT, T, pair<_KeyT, T>>,
{
    HashTableEmplaceUniqueClosure::<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        ZoneAllocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        HashTableZoneAllocator<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >::call(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_pair_pair<
    _KeyT: Copy,
    _WithKey: Copy,
    _WithoutKey: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
>(
    p1: __priority_tag_1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __arg: *mut pair<_KeyT, T>,
) -> pair<U, bool>
where
    _WithKey: CallWithKey<_KeyT, *mut pair<_KeyT, T>, U, V>,
{
    <_WithKey as CallWithKey<_KeyT, *mut pair<_KeyT, T>, U, V>>::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_pair_hash_value_type_2<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    const N: bool,
    W: Copy,
    X: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >,
    p3: impl Fn(
        *mut pair<_KeyT, T>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __arg: *mut pair<_KeyT, T>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<_KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
    T: NewWithZone<*mut T, V, N, W, X, N>,
{
    HashTableEmplaceUniqueClosure::<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >::call_pair::<V, N, W, X>(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_pair_2<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        U,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, W>,
        X,
        pair<_KeyT, Y>,
        Z,
    >,
    p3: impl Fn(T2) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool> + Copy,
    __arg: *mut pair<_KeyT, Y>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        U,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, W>,
        X,
        pair<_KeyT, Y>,
        Z,
    >: CallWithKeyIdentifier<_KeyT, *mut pair<_KeyT, Y>, __hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
{
    <HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        U,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, W>,
        X,
        pair<_KeyT, Y>,
        Z,
    > as CallWithKeyIdentifier<_KeyT, *mut pair<_KeyT, Y>, __hash_value_type<_KeyT, T>, pair<_KeyT, T>>>::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_pair_hash_value_type_3<_KeyT: Copy, T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >,
    p3: impl Fn(
        pair<_KeyT, T>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __arg: *mut pair<_KeyT, T>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<_KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
{
    HashTableEmplaceUniqueClosure::<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >::call_pair_2(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_pair_hash_value_type_4<_KeyT: Copy, T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >,
    p3: impl Fn(
        *mut pair<_KeyT, T>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __arg: *mut pair<_KeyT, T>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<_KeyT, ()>,
    __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>: small_map::Call<pair<_KeyT, T>, _KeyT>,
    __hash_table<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        pair<_KeyT, T>,
    >: ConstructNodeHash<*mut pair<_KeyT, T>, __hash_value_type<_KeyT, T>, pair<_KeyT, T>, pair<_KeyT, T>>,
{
    HashTableEmplaceUniqueClosure::<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >::call::<_KeyT, *mut pair<_KeyT, T>>(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_pair_i32<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut pair<i32, i32>) -> PairI32ValueTypeI32 + Copy,
    p3: impl Fn(T) -> PairI32ValueTypeI32 + Copy,
    __arg: *mut pair<i32, i32>,
) -> PairI32ValueTypeI32 {
    __with_key(&raw const (*__arg).first, __arg)
}

#[cfg(feature = "unittests")]
pub unsafe fn __try_key_extraction_impl_pair_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut pair<string, value::Value>) -> PairStringValueTypeValue + Copy,
    p3: impl Fn(*mut pair<string, value::Value>) -> PairStringValueTypeValue + Copy,
    __arg: *mut pair<string, value::Value>,
) -> PairStringValueTypeValue {
    __with_key(&raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_pair_hash_value_type_5<_KeyT: Copy, T: Copy, U: Copy, V: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        ZoneAllocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        HashTableZoneAllocator<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            pair<_KeyT, T>,
        >,
    >,
    p3: impl Fn(
        *mut pair<_KeyT, T>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __arg: *mut pair<_KeyT, T>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>: hashing::Call<*const _KeyT, ()>,
    __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>: hash_table::CallWithValue<_KeyT, T>,
{
    HashTableEmplaceUniqueClosure::<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        ZoneAllocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        HashTableZoneAllocator<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            pair<_KeyT, T>,
        >,
    >::call_pair(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_pair_value_type<_KeyT: Copy, T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosure<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
    >,
    p3: TreeEmplaceUniqueClosure_4<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
    >,
    __arg: *mut pair<_KeyT, T>,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, U>, allocator<pair<_KeyT, T>>>:
        FindEqual<_KeyT, (), ()>
            + ConstructNodeI32<
                *mut pair<_KeyT, T>,
                unique_ptr_2<
                    __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
                >,
                pair<_KeyT, T>,
            >,
{
    TreeEmplaceUniqueClosure::<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
    >::call::<_KeyT>(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*const AstRawString, *mut pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>, __value_type<*const AstRawString, *const SourceTextModuleDescriptorEntry>, TreeNodeSourceTextModuleDescriptorEntry, *mut pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>, PairAstRawStringTreeIterator, pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *const AstRawString, *mut pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>) -> PairAstRawStringTreeIterator + Copy, p3: impl Fn(*mut pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>) -> PairAstRawStringTreeIterator + Copy, __arg: *mut pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>) -> PairAstRawStringTreeIterator = __try_key_extraction_impl_ast_raw_string);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*const AstRawString, *mut pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>, __value_type<*const AstRawString, pair<*const AstRawString, ScannerLocation>>, TreeNodeAstRawString, *mut pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>, pair<TreeIteratorAstRawString, bool>, pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *const AstRawString, *mut pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>) -> pair<TreeIteratorAstRawString, bool> + Copy, p3: impl Fn(*mut pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>) -> pair<TreeIteratorAstRawString, bool> + Copy, __arg: *mut pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>) -> pair<TreeIteratorAstRawString, bool> = __try_key_extraction_impl_ast_raw_string_2);

impl<_WithKey: Copy, _WithoutKey: Copy, _KeyT: Copy, T: Copy, U: Copy, V: Copy>
    TryKeyExtractionImplEmplaceUniqueClosure<
        _WithKey,
        _WithoutKey,
        *mut pair<_KeyT, T>,
        U,
        _KeyT,
        pair<U, bool>,
        pair<_KeyT, T>,
        V,
    > for __priority_tag_1
where
    _WithKey: CallWithKey<_KeyT, *mut pair<_KeyT, T>, U, V>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __arg: *mut pair<_KeyT, T>,
    ) -> pair<U, bool> {
        __try_key_extraction_impl_pair_pair::<_KeyT, _WithKey, _WithoutKey, T, U, V>(p1, __with_key, p3, __arg)
    }
}

impl<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    TryKeyExtractionImplEmplaceUniqueClosureClosure<
        __hash_value_type<_KeyT, T>,
        U,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, W>,
        X,
        pair<_KeyT, Y>,
        Z,
        T2,
        pair<_KeyT, T>,
        *mut pair<_KeyT, Y>,
        _KeyT,
        pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>,
        HashTableEmplaceUniqueClosure<
            __hash_value_type<_KeyT, T>,
            U,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, W>,
            X,
            pair<_KeyT, Y>,
            Z,
        >,
    > for __priority_tag_1
where
    HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        U,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, W>,
        X,
        pair<_KeyT, Y>,
        Z,
    >: CallWithKeyIdentifier<_KeyT, *mut pair<_KeyT, Y>, __hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: HashTableEmplaceUniqueClosure<
            __hash_value_type<_KeyT, T>,
            U,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, W>,
            X,
            pair<_KeyT, Y>,
            Z,
        >,
        p3: impl Fn(T2) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool> + Copy,
        __arg: *mut pair<_KeyT, Y>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool> {
        __try_key_extraction_impl_pair_2::<_KeyT, T, U, V, W, X, Y, Z, T2>(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "cctest")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*const rt::c_void, *mut pair<*const rt::c_void, CodeEventEntry>, __value_type<*const rt::c_void, CodeEventEntry>, TreeNodeCodeEventEntry, *mut pair<*const rt::c_void, CodeEventEntry>, PairVoidValueTypeCodeEventEntry, pair<*const rt::c_void, CodeEventEntry>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *const rt::c_void, *mut pair<*const rt::c_void, CodeEventEntry>) -> PairVoidValueTypeCodeEventEntry + Copy, p3: impl Fn(*mut pair<*const rt::c_void, CodeEventEntry>) -> PairVoidValueTypeCodeEventEntry + Copy, __arg: *mut pair<*const rt::c_void, CodeEventEntry>) -> PairVoidValueTypeCodeEventEntry = crate::test_::cctest::copies::lib::utility::__try_key_extraction_impl_void);

impl<T: Copy>
    TryKeyExtractionImpl<
        i32,
        *mut pair<i32, i32>,
        __value_type<i32, i32>,
        TreeNodeI32I32ValueType,
        T,
        PairI32ValueTypeI32,
        pair<i32, i32>,
    > for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(*const i32, *mut pair<i32, i32>) -> PairI32ValueTypeI32 + Copy,
        p3: impl Fn(T) -> PairI32ValueTypeI32 + Copy,
        __arg: *mut pair<i32, i32>,
    ) -> PairI32ValueTypeI32 {
        __try_key_extraction_impl_pair_i32::<T>(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "cctest")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<i32, *mut pair<i32, usize>, __value_type<i32, usize>, TreeNodeUsizeI32, pair<i32, usize>, PairI32ValueTypeUsize, pair<i32, usize>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *mut pair<i32, usize>) -> PairI32ValueTypeUsize + Copy, p3: impl Fn(pair<i32, usize>) -> PairI32ValueTypeUsize + Copy, __arg: *mut pair<i32, usize>) -> PairI32ValueTypeUsize = crate::test_::cctest::copies::lib::utility::__try_key_extraction_impl_i32);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<i32, *mut pair<i32, MoveOnlyType<i32>>, __value_type<i32, MoveOnlyType<i32>>, TreeNodeI32MoveOnlyType, *mut pair<i32, MoveOnlyType<i32>>, pair<TreeIteratorI32MoveOnlyType, bool>, pair<i32, MoveOnlyType<i32>>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *mut pair<i32, MoveOnlyType<i32>>) -> pair<TreeIteratorI32MoveOnlyType, bool> + Copy, p3: impl Fn(*mut pair<i32, MoveOnlyType<i32>>) -> pair<TreeIteratorI32MoveOnlyType, bool> + Copy, __arg: *mut pair<i32, MoveOnlyType<i32>>) -> pair<TreeIteratorI32MoveOnlyType, bool> = __try_key_extraction_impl_with_key_i32_move);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<i32, *mut pair<i32, *mut CaseClause>, __value_type<i32, *mut CaseClause>, TreeNodeCaseClause, pair<i32, *mut CaseClause>, PairI32ValueTypeCaseClause, pair<i32, *mut CaseClause>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *mut pair<i32, *mut CaseClause>) -> PairI32ValueTypeCaseClause + Copy, p3: impl Fn(pair<i32, *mut CaseClause>) -> PairI32ValueTypeCaseClause + Copy, __arg: *mut pair<i32, *mut CaseClause>) -> PairI32ValueTypeCaseClause = crate::src::copies::lib::utility::__try_key_extraction_impl_i32);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<i32, *mut pair<i32, *mut schedule::BasicBlock>, __value_type<i32, *mut schedule::BasicBlock>, TreeNodeBasicBlock, *mut pair<i32, *mut schedule::BasicBlock>, PairI32ValueTypeBasicBlock, pair<i32, *mut schedule::BasicBlock>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *mut pair<i32, *mut schedule::BasicBlock>) -> PairI32ValueTypeBasicBlock + Copy, p3: impl Fn(*mut pair<i32, *mut schedule::BasicBlock>) -> PairI32ValueTypeBasicBlock + Copy, __arg: *mut pair<i32, *mut schedule::BasicBlock>) -> PairI32ValueTypeBasicBlock = __try_key_extraction_impl_i32_2);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<i32, *mut pair<i32, Constant>, __value_type<i32, Constant>, TreeNodeConstant, *mut pair<i32, Constant>, PairI32ValueTypeConstant, pair<i32, Constant>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *mut pair<i32, Constant>) -> PairI32ValueTypeConstant + Copy, p3: impl Fn(*mut pair<i32, Constant>) -> PairI32ValueTypeConstant + Copy, __arg: *mut pair<i32, Constant>) -> PairI32ValueTypeConstant = __try_key_extraction_impl_with_key_i32_move_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<i32, *mut pair<i32, *mut PhiMapValue>, __value_type<i32, *mut PhiMapValue>, TreeNodePhiMapValue, *mut pair<i32, *mut PhiMapValue>, PairI32ValueTypePhiMapValue, pair<i32, *mut PhiMapValue>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *mut pair<i32, *mut PhiMapValue>) -> PairI32ValueTypePhiMapValue + Copy, p3: impl Fn(*mut pair<i32, *mut PhiMapValue>) -> PairI32ValueTypePhiMapValue + Copy, __arg: *mut pair<i32, *mut PhiMapValue>) -> PairI32ValueTypePhiMapValue = __try_key_extraction_impl_i32_3);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<i32, *mut pair<i32, *mut Block>, __value_type<i32, *mut Block>, TreeNodeBlock, pair<i32, *mut Block>, PairI32ValueTypeBlock, pair<i32, *mut Block>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *mut pair<i32, *mut Block>) -> PairI32ValueTypeBlock + Copy, p3: impl Fn(pair<i32, *mut Block>) -> PairI32ValueTypeBlock + Copy, __arg: *mut pair<i32, *mut Block>) -> PairI32ValueTypeBlock = __try_key_extraction_impl_with_key_i32_move_3);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<i32, *mut pair<i32, ContextScopeInfo>, __value_type<i32, ContextScopeInfo>, TreeNodeContextScopeInfo, *mut pair<i32, ContextScopeInfo>, PairI32ValueTypeContextScopeInfo, pair<i32, ContextScopeInfo>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *mut pair<i32, ContextScopeInfo>) -> PairI32ValueTypeContextScopeInfo + Copy, p3: impl Fn(*mut pair<i32, ContextScopeInfo>) -> PairI32ValueTypeContextScopeInfo + Copy, __arg: *mut pair<i32, ContextScopeInfo>) -> PairI32ValueTypeContextScopeInfo = __try_key_extraction_impl_i32_4);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<i32, *const pair<i32, i32>, pair<i32, i32>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const pair<i32, i32>) + Copy, p3: impl Fn(pair<i32, i32>) + Copy, __arg: *const pair<i32, i32>) = __try_key_extraction_impl_with_key_i32_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<pair<isize, isize>, *mut pair<pair<isize, isize>, i32>, __value_type<pair<isize, isize>, i32>, TreeNodeI32Isize, *mut pair<pair<isize, isize>, i32>, pair<TreeIteratorI32Isize, bool>, pair<pair<isize, isize>, i32>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const pair<isize, isize>, *mut pair<pair<isize, isize>, i32>) -> pair<TreeIteratorI32Isize, bool> + Copy, p3: impl Fn(*mut pair<pair<isize, isize>, i32>) -> pair<TreeIteratorI32Isize, bool> + Copy, __arg: *mut pair<pair<isize, isize>, i32>) -> pair<TreeIteratorI32Isize, bool> = __try_key_extraction_impl_isize);
#[cfg(feature = "shell")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<pair<string, ModuleType>, *mut PairStringPairConstModule, ValueTypeModuleString, __tree_node<ValueTypeModuleString, PairStringPairConstModule>, *mut PairStringPairConstModule, PairStringPairValueTypeModule, PairStringPairConstModule>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const pair<string, ModuleType>, *mut PairStringPairConstModule) -> PairStringPairValueTypeModule + Copy, p3: impl Fn(*mut PairStringPairConstModule) -> PairStringPairValueTypeModule + Copy, __arg: *mut PairStringPairConstModule) -> PairStringPairValueTypeModule = crate::src::d8::copies::lib::utility::__try_key_extraction_impl_string);
#[cfg(feature = "shell")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<pair<string, ModuleType>, *mut PairStringPairConstObject, ValueTypeObject, __tree_node<ValueTypeObject, PairStringPairConstObject>, *mut PairStringPairConstObject, PairStringPairValueTypeObject, PairStringPairConstObject>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const pair<string, ModuleType>, *mut PairStringPairConstObject) -> PairStringPairValueTypeObject + Copy, p3: impl Fn(*mut PairStringPairConstObject) -> PairStringPairValueTypeObject + Copy, __arg: *mut PairStringPairConstObject) -> PairStringPairValueTypeObject = crate::src::d8::copies::lib::utility::__try_key_extraction_impl_string_2);
#[cfg(feature = "builtins")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<pair<usize, usize>, *mut pair<pair<usize, usize>, bool>, __value_type<pair<usize, usize>, bool>, TreeNodeBoolUsizePair, *mut pair<pair<usize, usize>, bool>, pair<TreeIteratorBool, bool>, pair<pair<usize, usize>, bool>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const pair<usize, usize>, *mut pair<pair<usize, usize>, bool>) -> pair<TreeIteratorBool, bool> + Copy, p3: impl Fn(*mut pair<pair<usize, usize>, bool>) -> pair<TreeIteratorBool, bool> + Copy, __arg: *mut pair<pair<usize, usize>, bool>) -> pair<TreeIteratorBool, bool> = crate::src::builtins::copies::lib::utility::__try_key_extraction_impl);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<pair<*mut ParallelMove, InstructionOperand>, *mut pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>, __value_type<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>, TreeNodeInstructionOperand, *mut pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>, pair<TreeIteratorInstructionOperand, bool>, pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const pair<*mut ParallelMove, InstructionOperand>, *mut pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>) -> pair<TreeIteratorInstructionOperand, bool> + Copy, p3: impl Fn(*mut pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>) -> pair<TreeIteratorInstructionOperand, bool> + Copy, __arg: *mut pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>) -> pair<TreeIteratorInstructionOperand, bool> = __try_key_extraction_impl_parallel_move);

#[cfg(feature = "unittests")]
impl
    TryKeyExtractionImpl<
        string,
        *mut pair<string, value::Value>,
        __value_type<string, value::Value>,
        TreeNodeValue,
        *mut pair<string, value::Value>,
        PairStringValueTypeValue,
        pair<string, value::Value>,
    > for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(*const string, *mut pair<string, value::Value>) -> PairStringValueTypeValue + Copy,
        p3: impl Fn(*mut pair<string, value::Value>) -> PairStringValueTypeValue + Copy,
        __arg: *mut pair<string, value::Value>,
    ) -> PairStringValueTypeValue {
        __try_key_extraction_impl_pair_string(p1, __with_key, p3, __arg)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<string, *mut pair<string, i32>, __value_type<string, i32>, TreeNodeI32String, *mut pair<string, i32>, PairStringValueTypeI32, pair<string, i32>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut pair<string, i32>) -> PairStringValueTypeI32 + Copy, p3: impl Fn(*mut pair<string, i32>) -> PairStringValueTypeI32 + Copy, __arg: *mut pair<string, i32>) -> PairStringValueTypeI32 = __try_key_extraction_impl_with_key_string);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<string, *mut pair<string, string>, __value_type<string, string>, TreeNodeStringConst, *mut pair<string, string>, PairStringValueTypeStringBasicString, pair<string, string>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut pair<string, string>) -> PairStringValueTypeStringBasicString + Copy, p3: impl Fn(*mut pair<string, string>) -> PairStringValueTypeStringBasicString + Copy, __arg: *mut pair<string, string>) -> PairStringValueTypeStringBasicString = __try_key_extraction_impl_string_3);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<string, *mut PairStringBasicStringCalendar, ValueTypeCalendar, __tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>, *mut PairStringBasicStringCalendar, PairStringValueTypeCalendar, PairStringBasicStringCalendar>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut PairStringBasicStringCalendar) -> PairStringValueTypeCalendar + Copy, p3: impl Fn(*mut PairStringBasicStringCalendar) -> PairStringValueTypeCalendar + Copy, __arg: *mut PairStringBasicStringCalendar) -> PairStringValueTypeCalendar = __try_key_extraction_impl_string_5);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<string, *mut PairStringBasicStringDateTimePatternGenerator, ValueTypeDateTimePatternGenerator, __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>, *mut PairStringBasicStringDateTimePatternGenerator, PairStringValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut PairStringBasicStringDateTimePatternGenerator) -> PairStringValueTypeDateTimePatternGenerator + Copy, p3: impl Fn(*mut PairStringBasicStringDateTimePatternGenerator) -> PairStringValueTypeDateTimePatternGenerator + Copy, __arg: *mut PairStringBasicStringDateTimePatternGenerator) -> PairStringValueTypeDateTimePatternGenerator = __try_key_extraction_impl_string_6);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<string, *mut PairStringBasicStringSimpleDateFormat, ValueTypeSimpleDateFormat, __tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>, *mut PairStringBasicStringSimpleDateFormat, PairStringValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut PairStringBasicStringSimpleDateFormat) -> PairStringValueTypeSimpleDateFormat + Copy, p3: impl Fn(*mut PairStringBasicStringSimpleDateFormat) -> PairStringValueTypeSimpleDateFormat + Copy, __arg: *mut PairStringBasicStringSimpleDateFormat) -> PairStringValueTypeSimpleDateFormat = __try_key_extraction_impl_string_7);
#[cfg(feature = "cctest")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<string, *mut pair<string, usize>, __value_type<string, usize>, TreeNodeUsizeString, *mut pair<string, usize>, PairStringValueTypeUsize, pair<string, usize>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut pair<string, usize>) -> PairStringValueTypeUsize + Copy, p3: impl Fn(*mut pair<string, usize>) -> PairStringValueTypeUsize + Copy, __arg: *mut pair<string, usize>) -> PairStringValueTypeUsize = crate::test_::cctest::copies::lib::utility::__try_key_extraction_impl_string);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<string, *mut pair<string, OrderedStats>, __value_type<string, OrderedStats>, TreeNodeOrderedStats, *mut pair<string, OrderedStats>, PairStringValueTypeOrderedStats, pair<string, OrderedStats>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut pair<string, OrderedStats>) -> PairStringValueTypeOrderedStats + Copy, p3: impl Fn(*mut pair<string, OrderedStats>) -> PairStringValueTypeOrderedStats + Copy, __arg: *mut pair<string, OrderedStats>) -> PairStringValueTypeOrderedStats = __try_key_extraction_impl_string_8);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<string, *mut pair<string, PhaseStats>, __value_type<string, PhaseStats>, TreeNodePhaseStats, *mut pair<string, PhaseStats>, PairStringValueTypePhaseStats, pair<string, PhaseStats>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut pair<string, PhaseStats>) -> PairStringValueTypePhaseStats + Copy, p3: impl Fn(*mut pair<string, PhaseStats>) -> PairStringValueTypePhaseStats + Copy, __arg: *mut pair<string, PhaseStats>) -> PairStringValueTypePhaseStats = __try_key_extraction_impl_string_9);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<string, *mut pair<string, CapturedOperation>, __value_type<string, CapturedOperation>, TreeNodeCapturedOperation, *mut pair<string, CapturedOperation>, PairStringValueTypeCapturedOperation, pair<string, CapturedOperation>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut pair<string, CapturedOperation>) -> PairStringValueTypeCapturedOperation + Copy, p3: impl Fn(*mut pair<string, CapturedOperation>) -> PairStringValueTypeCapturedOperation + Copy, __arg: *mut pair<string, CapturedOperation>) -> PairStringValueTypeCapturedOperation = __try_key_extraction_impl_with_key_string_2);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<string, *mut pair<string, CanonicalTypeIndex>, __value_type<string, CanonicalTypeIndex>, TreeNodeCanonicalTypeIndex, *mut pair<string, CanonicalTypeIndex>, PairStringValueTypeCanonicalTypeIndex, pair<string, CanonicalTypeIndex>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut pair<string, CanonicalTypeIndex>) -> PairStringValueTypeCanonicalTypeIndex + Copy, p3: impl Fn(*mut pair<string, CanonicalTypeIndex>) -> PairStringValueTypeCanonicalTypeIndex + Copy, __arg: *mut pair<string, CanonicalTypeIndex>) -> PairStringValueTypeCanonicalTypeIndex = __try_key_extraction_impl_with_key_string_3);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<tuple<SlotKind, i32, *const rt::c_void>, *mut PairSlotKindConst, ValueTypeI32, __tree_node<ValueTypeI32, PairSlotKindConst>, *mut PairSlotKindConst, PairSlotKindValueType, *mut PairSlotKindConst>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const tuple<SlotKind, i32, *const rt::c_void>, *mut PairSlotKindConst) -> PairSlotKindValueType + Copy, p3: impl Fn(*mut PairSlotKindConst) -> PairSlotKindValueType + Copy, __arg: *mut PairSlotKindConst) -> PairSlotKindValueType = __try_key_extraction_impl_slot_kind);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<u32, *mut pair<u32, i32>, __value_type<u32, i32>, TreeNodeI32U32, pair<u32, i32>, PairU32ValueTypeI32, pair<u32, i32>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *mut pair<u32, i32>) -> PairU32ValueTypeI32 + Copy, p3: impl Fn(pair<u32, i32>) -> PairU32ValueTypeI32 + Copy, __arg: *mut pair<u32, i32>) -> PairU32ValueTypeI32 = __try_key_extraction_impl_u32_pair);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<u32, *mut pair<u32, u32>, __value_type<u32, u32>, TreeNodeU32U32, pair<u32, u32>, PairU32ValueTypeU32, pair<u32, u32>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *mut pair<u32, u32>) -> PairU32ValueTypeU32 + Copy, p3: impl Fn(pair<u32, u32>) -> PairU32ValueTypeU32 + Copy, __arg: *mut pair<u32, u32>) -> PairU32ValueTypeU32 = __try_key_extraction_impl_u32_pair_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<u32, *mut pair<u32, NameMap>, __value_type<u32, NameMap>, TreeNodeNameMap, *mut pair<u32, NameMap>, PairU32ValueTypeNameMap, pair<u32, NameMap>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *mut pair<u32, NameMap>) -> PairU32ValueTypeNameMap + Copy, p3: impl Fn(*mut pair<u32, NameMap>) -> PairU32ValueTypeNameMap + Copy, __arg: *mut pair<u32, NameMap>) -> PairU32ValueTypeNameMap = __try_key_extraction_impl_u32_pair_3);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<u32, *mut pair<u32, WireBytesRef>, __value_type<u32, WireBytesRef>, TreeNodeWireBytesRef, pair<u32, WireBytesRef>, PairU32ValueTypeWireBytesRef, pair<u32, WireBytesRef>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *mut pair<u32, WireBytesRef>) -> PairU32ValueTypeWireBytesRef + Copy, p3: impl Fn(pair<u32, WireBytesRef>) -> PairU32ValueTypeWireBytesRef + Copy, __arg: *mut pair<u32, WireBytesRef>) -> PairU32ValueTypeWireBytesRef = __try_key_extraction_impl_u32_pair_4);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<usize, *mut pair<usize, pair<usize, *mut NativeModule>>, __value_type<usize, pair<usize, *mut NativeModule>>, TreeNodeUsizePairUsize, *mut pair<usize, pair<usize, *mut NativeModule>>, pair<TreeIteratorUsizePairUsize, bool>, pair<usize, pair<usize, *mut NativeModule>>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *mut pair<usize, pair<usize, *mut NativeModule>>) -> pair<TreeIteratorUsizePairUsize, bool> + Copy, p3: impl Fn(*mut pair<usize, pair<usize, *mut NativeModule>>) -> pair<TreeIteratorUsizePairUsize, bool> + Copy, __arg: *mut pair<usize, pair<usize, *mut NativeModule>>) -> pair<TreeIteratorUsizePairUsize, bool> = __try_key_extraction_impl_usize_move);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<usize, *mut pair<usize, MoveOnlyType<usize>>, __value_type<usize, MoveOnlyType<usize>>, TreeNodeUsizeMoveOnlyType, *mut pair<usize, MoveOnlyType<usize>>, pair<TreeIteratorUsizeMoveOnlyType, bool>, pair<usize, MoveOnlyType<usize>>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *mut pair<usize, MoveOnlyType<usize>>) -> pair<TreeIteratorUsizeMoveOnlyType, bool> + Copy, p3: impl Fn(*mut pair<usize, MoveOnlyType<usize>>) -> pair<TreeIteratorUsizeMoveOnlyType, bool> + Copy, __arg: *mut pair<usize, MoveOnlyType<usize>>) -> pair<TreeIteratorUsizeMoveOnlyType, bool> = __try_key_extraction_impl_with_key_usize_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<usize, *mut pair<usize, RangeStack>, __value_type<usize, RangeStack>, TreeNodeRangeStack, *mut pair<usize, RangeStack>, PairUsizeValueTypeRangeStack, pair<usize, RangeStack>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *mut pair<usize, RangeStack>) -> PairUsizeValueTypeRangeStack + Copy, p3: impl Fn(*mut pair<usize, RangeStack>) -> PairUsizeValueTypeRangeStack + Copy, __arg: *mut pair<usize, RangeStack>) -> PairUsizeValueTypeRangeStack = __try_key_extraction_impl_usize_move_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<usize, *mut pair<usize, WasmCodePointer>, __value_type<usize, WasmCodePointer>, TreeNodeWasmCodePointer, pair<usize, WasmCodePointer>, PairUsizeValueTypeWasmCodePointer, pair<usize, WasmCodePointer>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *mut pair<usize, WasmCodePointer>) -> PairUsizeValueTypeWasmCodePointer + Copy, p3: impl Fn(pair<usize, WasmCodePointer>) -> PairUsizeValueTypeWasmCodePointer + Copy, __arg: *mut pair<usize, WasmCodePointer>) -> PairUsizeValueTypeWasmCodePointer = __try_key_extraction_impl_usize_move_3);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<usize, *mut pair<usize, JitAllocation>, *mut pair<usize, JitAllocation>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *mut pair<usize, JitAllocation>) + Copy, p3: impl Fn(*mut pair<usize, JitAllocation>) + Copy, __arg: *mut pair<usize, JitAllocation>) = __try_key_extraction_impl_usize_ref);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut v8_isolate::Isolate, *mut pair<*mut v8_isolate::Isolate, shared_ptr<DefaultForegroundTaskRunner>>, __value_type<*mut v8_isolate::Isolate, shared_ptr<DefaultForegroundTaskRunner>>, TreeNodeDefaultForegroundTaskRunner, *mut pair<*mut v8_isolate::Isolate, shared_ptr<DefaultForegroundTaskRunner>>, pair<TreeIteratorDefaultForegroundTaskRunner, bool>, pair<*mut v8_isolate::Isolate, shared_ptr<DefaultForegroundTaskRunner>>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut v8_isolate::Isolate, *mut pair<*mut v8_isolate::Isolate, shared_ptr<DefaultForegroundTaskRunner>>) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool> + Copy, p3: impl Fn(*mut pair<*mut v8_isolate::Isolate, shared_ptr<DefaultForegroundTaskRunner>>) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool> + Copy, __arg: *mut pair<*mut v8_isolate::Isolate, shared_ptr<DefaultForegroundTaskRunner>>) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool> = __try_key_extraction_impl_isolate_move);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<ConstVector<u32>, *mut pair<ConstVector<u32>, *mut Tree>, *mut pair<ConstVector<u32>, *mut Tree>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const ConstVector<u32>, *mut pair<ConstVector<u32>, *mut Tree>) + Copy, p3: impl Fn(*mut pair<ConstVector<u32>, *mut Tree>) + Copy, __arg: *mut pair<ConstVector<u32>, *mut Tree>) = __try_key_extraction_impl_u32_vector);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut Isolate, *const pair<*mut Isolate, HeadAndTail>, __value_type<*mut Isolate, HeadAndTail>, TreeNodeHeadAndTailIsolate, *const pair<*mut Isolate, HeadAndTail>, PairIsolateTreeIteratorHeadAndTail, *const pair<*mut Isolate, HeadAndTail>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Isolate, *const pair<*mut Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail + Copy, p3: impl Fn(*const pair<*mut Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail + Copy, __arg: *const pair<*mut Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail = __try_key_extraction_impl_isolate);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut Isolate, *mut pair<*mut Isolate, HeadAndTail>, __value_type<*mut Isolate, HeadAndTail>, TreeNodeHeadAndTailIsolate, *mut pair<*mut Isolate, HeadAndTail>, PairIsolateTreeIteratorHeadAndTail, pair<*mut Isolate, HeadAndTail>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Isolate, *mut pair<*mut Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail + Copy, p3: impl Fn(*mut pair<*mut Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail + Copy, __arg: *mut pair<*mut Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail = __try_key_extraction_impl_isolate_move_2);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<MachineRepresentation, *const pair<MachineRepresentation, i32>, pair<MachineRepresentation, i32>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const MachineRepresentation, *const pair<MachineRepresentation, i32>) + Copy, p3: impl Fn(pair<MachineRepresentation, i32>) + Copy, __arg: *const pair<MachineRepresentation, i32>) = __try_key_extraction_impl_with_key_machine_representation);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut Zone, *mut pair<*mut Zone, usize>, __value_type<*mut Zone, usize>, TreeNodeUsizeZone, pair<*mut Zone, usize>, PairZone, pair<*mut Zone, usize>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Zone, *mut pair<*mut Zone, usize>) -> PairZone + Copy, p3: impl Fn(pair<*mut Zone, usize>) -> PairZone + Copy, __arg: *mut pair<*mut Zone, usize>) -> PairZone = __try_key_extraction_impl_zone);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<MoveKey, *mut pair<MoveKey, MigrateMovesDummy>, __value_type<MoveKey, MigrateMovesDummy>, TreeNodeMigrateMovesDummy, *mut pair<MoveKey, MigrateMovesDummy>, PairMoveKeyMigrateMovesDummy, pair<MoveKey, MigrateMovesDummy>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const MoveKey, *mut pair<MoveKey, MigrateMovesDummy>) -> PairMoveKeyMigrateMovesDummy + Copy, p3: impl Fn(*mut pair<MoveKey, MigrateMovesDummy>) -> PairMoveKeyMigrateMovesDummy + Copy, __arg: *mut pair<MoveKey, MigrateMovesDummy>) -> PairMoveKeyMigrateMovesDummy = __try_key_extraction_impl_move_key);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<MoveKey, *mut pair<MoveKey, usize>, __value_type<MoveKey, usize>, TreeNodeUsizeMoveKey, *mut pair<MoveKey, usize>, PairMoveKeyUsize, pair<MoveKey, usize>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const MoveKey, *mut pair<MoveKey, usize>) -> PairMoveKeyUsize + Copy, p3: impl Fn(*mut pair<MoveKey, usize>) -> PairMoveKeyUsize + Copy, __arg: *mut pair<MoveKey, usize>) -> PairMoveKeyUsize = __try_key_extraction_impl_move_key_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut InstructionOperand, *mut pair<*mut InstructionOperand, *mut UsePosition>, __value_type<*mut InstructionOperand, *mut UsePosition>, TreeNodeUsePosition, *mut pair<*mut InstructionOperand, *mut UsePosition>, PairInstructionOperandPtr, pair<*mut InstructionOperand, *mut UsePosition>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut InstructionOperand, *mut pair<*mut InstructionOperand, *mut UsePosition>) -> PairInstructionOperandPtr + Copy, p3: impl Fn(*mut pair<*mut InstructionOperand, *mut UsePosition>) -> PairInstructionOperandPtr + Copy, __arg: *mut pair<*mut InstructionOperand, *mut UsePosition>) -> PairInstructionOperandPtr = __try_key_extraction_impl_instruction_operand_pair);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<InstructionOperand, *mut pair<InstructionOperand, i32>, __value_type<InstructionOperand, i32>, TreeNodeI32InstructionOperand, *mut pair<InstructionOperand, i32>, PairInstructionOperandValueTypeI32, pair<InstructionOperand, i32>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const InstructionOperand, *mut pair<InstructionOperand, i32>) -> PairInstructionOperandValueTypeI32 + Copy, p3: impl Fn(*mut pair<InstructionOperand, i32>) -> PairInstructionOperandValueTypeI32 + Copy, __arg: *mut pair<InstructionOperand, i32>) -> PairInstructionOperandValueTypeI32 = __try_key_extraction_impl_instruction_operand_move);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<InstructionOperand, *mut pair<InstructionOperand, MachineRepresentation>, __value_type<InstructionOperand, MachineRepresentation>, TreeNodeMachineRepresentation, pair<InstructionOperand, MachineRepresentation>, PairInstructionOperandValueTypeMachineRepresentation, pair<InstructionOperand, MachineRepresentation>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const InstructionOperand, *mut pair<InstructionOperand, MachineRepresentation>) -> PairInstructionOperandValueTypeMachineRepresentation + Copy, p3: impl Fn(pair<InstructionOperand, MachineRepresentation>) -> PairInstructionOperandValueTypeMachineRepresentation + Copy, __arg: *mut pair<InstructionOperand, MachineRepresentation>) -> PairInstructionOperandValueTypeMachineRepresentation = __try_key_extraction_impl_with_key_instruction_operand);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<InstructionOperand, *const pair<InstructionOperand, *mut Assessment>, __value_type<InstructionOperand, *mut Assessment>, TreeNodeAssessment, *const pair<InstructionOperand, *mut Assessment>, PairInstructionOperandValueTypeAssessment, *const pair<InstructionOperand, *mut Assessment>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const InstructionOperand, *const pair<InstructionOperand, *mut Assessment>) -> PairInstructionOperandValueTypeAssessment + Copy, p3: impl Fn(*const pair<InstructionOperand, *mut Assessment>) -> PairInstructionOperandValueTypeAssessment + Copy, __arg: *const pair<InstructionOperand, *mut Assessment>) -> PairInstructionOperandValueTypeAssessment = __try_key_extraction_impl_instruction_operand_instruction_operand);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<InstructionOperand, *mut pair<InstructionOperand, *mut Assessment>, __value_type<InstructionOperand, *mut Assessment>, TreeNodeAssessment, *mut pair<InstructionOperand, *mut Assessment>, PairInstructionOperandValueTypeAssessment, pair<InstructionOperand, *mut Assessment>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const InstructionOperand, *mut pair<InstructionOperand, *mut Assessment>) -> PairInstructionOperandValueTypeAssessment + Copy, p3: impl Fn(*mut pair<InstructionOperand, *mut Assessment>) -> PairInstructionOperandValueTypeAssessment + Copy, __arg: *mut pair<InstructionOperand, *mut Assessment>) -> PairInstructionOperandValueTypeAssessment = __try_key_extraction_impl_instruction_operand_move_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<InstructionOperand, *mut pair<InstructionOperand, *mut FinalAssessment>, __value_type<InstructionOperand, *mut Assessment>, TreeNodeAssessment, *mut pair<InstructionOperand, *mut FinalAssessment>, PairInstructionOperandValueTypeAssessment, pair<InstructionOperand, *mut FinalAssessment>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const InstructionOperand, *mut pair<InstructionOperand, *mut FinalAssessment>) -> PairInstructionOperandValueTypeAssessment + Copy, p3: impl Fn(*mut pair<InstructionOperand, *mut FinalAssessment>) -> PairInstructionOperandValueTypeAssessment + Copy, __arg: *mut pair<InstructionOperand, *mut FinalAssessment>) -> PairInstructionOperandValueTypeAssessment = __try_key_extraction_impl_instruction_operand_move_3);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<InstructionOperand, *mut pair<InstructionOperand, *mut PendingAssessment>, __value_type<InstructionOperand, *mut Assessment>, TreeNodeAssessment, *mut pair<InstructionOperand, *mut PendingAssessment>, PairInstructionOperandValueTypeAssessment, pair<InstructionOperand, *mut PendingAssessment>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const InstructionOperand, *mut pair<InstructionOperand, *mut PendingAssessment>) -> PairInstructionOperandValueTypeAssessment + Copy, p3: impl Fn(*mut pair<InstructionOperand, *mut PendingAssessment>) -> PairInstructionOperandValueTypeAssessment + Copy, __arg: *mut pair<InstructionOperand, *mut PendingAssessment>) -> PairInstructionOperandValueTypeAssessment = __try_key_extraction_impl_instruction_operand_move_4);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<InstructionOperand, *const pair<InstructionOperand, *mut Assessment>, *const pair<InstructionOperand, *mut Assessment>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const InstructionOperand, *const pair<InstructionOperand, *mut Assessment>) + Copy, p3: impl Fn(*const pair<InstructionOperand, *mut Assessment>) + Copy, __arg: *const pair<InstructionOperand, *mut Assessment>) = __try_key_extraction_impl_instruction_operand_void);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<MapRef, *mut pair<MapRef, ZoneVector<MapRef>>, __value_type<MapRef, ZoneVector<MapRef>>, TreeNodeMapRefZoneVector, *mut pair<MapRef, ZoneVector<MapRef>>, pair<TreeIteratorMapRefZoneVector, bool>, pair<MapRef, ZoneVector<MapRef>>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const MapRef, *mut pair<MapRef, ZoneVector<MapRef>>) -> pair<TreeIteratorMapRefZoneVector, bool> + Copy, p3: impl Fn(*mut pair<MapRef, ZoneVector<MapRef>>) -> pair<TreeIteratorMapRefZoneVector, bool> + Copy, __arg: *mut pair<MapRef, ZoneVector<MapRef>>) -> pair<TreeIteratorMapRefZoneVector, bool> = __try_key_extraction_impl_map_ref);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut Node, *mut pair<*mut Node, ZoneCompactSet<MapRef>>, __value_type<*mut Node, ZoneCompactSet<MapRef>>, TreeNodeMapRefZoneCompactSet, *mut pair<*mut Node, ZoneCompactSet<MapRef>>, pair<TreeIteratorMapRefZoneCompactSet, bool>, pair<*mut Node, ZoneCompactSet<MapRef>>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Node, *mut pair<*mut Node, ZoneCompactSet<MapRef>>) -> pair<TreeIteratorMapRefZoneCompactSet, bool> + Copy, p3: impl Fn(*mut pair<*mut Node, ZoneCompactSet<MapRef>>) -> pair<TreeIteratorMapRefZoneCompactSet, bool> + Copy, __arg: *mut pair<*mut Node, ZoneCompactSet<MapRef>>) -> pair<TreeIteratorMapRefZoneCompactSet, bool> = __try_key_extraction_impl_node_move);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut Node, *mut pair<*mut Node, ZoneCompactSet<MapRef>>, __value_type<*mut Node, ZoneCompactSet<MapRef>>, TreeNodeMapRefZoneCompactSet, *mut pair<*mut Node, ZoneCompactSet<MapRef>>, pair<TreeIteratorMapRefZoneCompactSet, bool>, *mut pair<*mut Node, ZoneCompactSet<MapRef>>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Node, *mut pair<*mut Node, ZoneCompactSet<MapRef>>) -> pair<TreeIteratorMapRefZoneCompactSet, bool> + Copy, p3: impl Fn(*mut pair<*mut Node, ZoneCompactSet<MapRef>>) -> pair<TreeIteratorMapRefZoneCompactSet, bool> + Copy, __arg: *mut pair<*mut Node, ZoneCompactSet<MapRef>>) -> pair<TreeIteratorMapRefZoneCompactSet, bool> = __try_key_extraction_impl_node_ref);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut Node, *mut pair<*mut Node, NodeVector>, __value_type<*mut Node, NodeVector>, TreeNodeNodeVector, *mut pair<*mut Node, NodeVector>, PairNodeValueTypeNodeVector, pair<*mut Node, NodeVector>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Node, *mut pair<*mut Node, NodeVector>) -> PairNodeValueTypeNodeVector + Copy, p3: impl Fn(*mut pair<*mut Node, NodeVector>) -> PairNodeValueTypeNodeVector + Copy, __arg: *mut pair<*mut Node, NodeVector>) -> PairNodeValueTypeNodeVector = __try_key_extraction_impl_node_move_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut Node, *mut pair<*mut Node, LoadEliminationFieldInfo>, __value_type<*mut Node, LoadEliminationFieldInfo>, TreeNodeFieldInfo_2, *mut pair<*mut Node, LoadEliminationFieldInfo>, PairNodeValueTypeFieldInfo_2, pair<*mut Node, LoadEliminationFieldInfo>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Node, *mut pair<*mut Node, LoadEliminationFieldInfo>) -> PairNodeValueTypeFieldInfo_2 + Copy, p3: impl Fn(*mut pair<*mut Node, LoadEliminationFieldInfo>) -> PairNodeValueTypeFieldInfo_2 + Copy, __arg: *mut pair<*mut Node, LoadEliminationFieldInfo>) -> PairNodeValueTypeFieldInfo_2 = __try_key_extraction_impl_node_move_3);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut Node, *mut pair<*mut Node, LoadEliminationFieldInfo>, __value_type<*mut Node, LoadEliminationFieldInfo>, TreeNodeFieldInfo_2, *mut pair<*mut Node, LoadEliminationFieldInfo>, PairNodeValueTypeFieldInfo_2, *mut pair<*mut Node, LoadEliminationFieldInfo>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Node, *mut pair<*mut Node, LoadEliminationFieldInfo>) -> PairNodeValueTypeFieldInfo_2 + Copy, p3: impl Fn(*mut pair<*mut Node, LoadEliminationFieldInfo>) -> PairNodeValueTypeFieldInfo_2 + Copy, __arg: *mut pair<*mut Node, LoadEliminationFieldInfo>) -> PairNodeValueTypeFieldInfo_2 = __try_key_extraction_impl_node_ref_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut TopLevelLiveRange, *mut pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>, __value_type<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>, TreeNodeChooseOneOfTwoPredecessorStatesDummy, *mut pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>, PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy, pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut TopLevelLiveRange, *mut pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy + Copy, p3: impl Fn(*mut pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy + Copy, __arg: *mut pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy = __try_key_extraction_impl_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut TopLevelLiveRange, *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>, __value_type<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>, TreeNodeComputeStateFromManyPredecessorsVote, *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>, PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote, pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut TopLevelLiveRange, *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote + Copy, p3: impl Fn(*mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote + Copy, __arg: *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote = __try_key_extraction_impl_top_level_live_range_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut TopLevelLiveRange, *mut pair<*mut TopLevelLiveRange, i32>, __value_type<*mut TopLevelLiveRange, i32>, TreeNodeI32TopLevelLiveRange, *mut pair<*mut TopLevelLiveRange, i32>, PairTopLevelLiveRangeI32, pair<*mut TopLevelLiveRange, i32>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut TopLevelLiveRange, *mut pair<*mut TopLevelLiveRange, i32>) -> PairTopLevelLiveRangeI32 + Copy, p3: impl Fn(*mut pair<*mut TopLevelLiveRange, i32>) -> PairTopLevelLiveRangeI32 + Copy, __arg: *mut pair<*mut TopLevelLiveRange, i32>) -> PairTopLevelLiveRangeI32 = __try_key_extraction_impl_top_level_live_range_3);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<OpIndex, *mut pair<OpIndex, usize>, __value_type<OpIndex, usize>, TreeNodeUsizeOpIndex, *mut pair<OpIndex, usize>, PairOpIndexValueTypeUsize, pair<OpIndex, usize>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const OpIndex, *mut pair<OpIndex, usize>) -> PairOpIndexValueTypeUsize + Copy, p3: impl Fn(*mut pair<OpIndex, usize>) -> PairOpIndexValueTypeUsize + Copy, __arg: *mut pair<OpIndex, usize>) -> PairOpIndexValueTypeUsize = __try_key_extraction_impl_op_index_move);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<OpIndex, *const pair<OpIndex, OpIndex>, __value_type<OpIndex, OpIndex>, TreeNodeOpIndex, pair<OpIndex, OpIndex>, PairOpIndexValueTypeOpIndex, *const pair<OpIndex, OpIndex>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const OpIndex, *const pair<OpIndex, OpIndex>) -> PairOpIndexValueTypeOpIndex + Copy, p3: impl Fn(pair<OpIndex, OpIndex>) -> PairOpIndexValueTypeOpIndex + Copy, __arg: *const pair<OpIndex, OpIndex>) -> PairOpIndexValueTypeOpIndex = crate::src::copies::lib::utility::__try_key_extraction_impl_op_index);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<OpIndex, *mut pair<OpIndex, OpIndex>, __value_type<OpIndex, OpIndex>, TreeNodeOpIndex, pair<OpIndex, OpIndex>, PairOpIndexValueTypeOpIndex, pair<OpIndex, OpIndex>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const OpIndex, *mut pair<OpIndex, OpIndex>) -> PairOpIndexValueTypeOpIndex + Copy, p3: impl Fn(pair<OpIndex, OpIndex>) -> PairOpIndexValueTypeOpIndex + Copy, __arg: *mut pair<OpIndex, OpIndex>) -> PairOpIndexValueTypeOpIndex = __try_key_extraction_impl_op_index_move_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut ValueNode, *mut pair<*mut ValueNode, BoundsCheckInfo>, __value_type<*mut ValueNode, BoundsCheckInfo>, TreeNodeBoundsCheckInfo, *mut pair<*mut ValueNode, BoundsCheckInfo>, PairValueNodeValueTypeBoundsCheckInfo, pair<*mut ValueNode, BoundsCheckInfo>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut ValueNode, *mut pair<*mut ValueNode, BoundsCheckInfo>) -> PairValueNodeValueTypeBoundsCheckInfo + Copy, p3: impl Fn(*mut pair<*mut ValueNode, BoundsCheckInfo>) -> PairValueNodeValueTypeBoundsCheckInfo + Copy, __arg: *mut pair<*mut ValueNode, BoundsCheckInfo>) -> PairValueNodeValueTypeBoundsCheckInfo = __try_key_extraction_impl_value_node);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplString<ShuffleKey, *const pair<ShuffleKey, array<i8, 16>>, *const pair<ShuffleKey, array<i8, 16>>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const ShuffleKey, *const pair<ShuffleKey, array<i8, 16>>) + Copy, p3: impl Fn(*const pair<ShuffleKey, array<i8, 16>>) + Copy, __arg: *const pair<ShuffleKey, array<i8, 16>>) = __try_key_extraction_impl_with_key_shuffle_key);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut rt::c_void, *const pair<*mut rt::c_void, HeadAndTail>, __value_type<*mut rt::c_void, HeadAndTail>, TreeNodeHeadAndTailVoid, *const pair<*mut rt::c_void, HeadAndTail>, PairVoidValueTypeHeadAndTail, *const pair<*mut rt::c_void, HeadAndTail>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut rt::c_void, *const pair<*mut rt::c_void, HeadAndTail>) -> PairVoidValueTypeHeadAndTail + Copy, p3: impl Fn(*const pair<*mut rt::c_void, HeadAndTail>) -> PairVoidValueTypeHeadAndTail + Copy, __arg: *const pair<*mut rt::c_void, HeadAndTail>) -> PairVoidValueTypeHeadAndTail = __try_key_extraction_impl_void_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImpl<*mut rt::c_void, *mut pair<*mut rt::c_void, HeadAndTail>, __value_type<*mut rt::c_void, HeadAndTail>, TreeNodeHeadAndTailVoid, *mut pair<*mut rt::c_void, HeadAndTail>, PairVoidValueTypeHeadAndTail, pair<*mut rt::c_void, HeadAndTail>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut rt::c_void, *mut pair<*mut rt::c_void, HeadAndTail>) -> PairVoidValueTypeHeadAndTail + Copy, p3: impl Fn(*mut pair<*mut rt::c_void, HeadAndTail>) -> PairVoidValueTypeHeadAndTail + Copy, __arg: *mut pair<*mut rt::c_void, HeadAndTail>) -> PairVoidValueTypeHeadAndTail = __try_key_extraction_impl_void_move);

pub trait CallWithKeyWasmCode<T, _Args0, U, V>: Sized {
    unsafe fn call(
        this: *const Self,
        __key: *const T,
        __args2: _Args0,
        __args2_2: U,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, V>, pair<T, V>>>, bool>;
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_arg2_hash_value_type_3<_KeyT: Copy, T: Copy, U: Copy, V: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, hash<_KeyT>, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, hash<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        *const _KeyT,
        *mut U,
        HashTableZoneAllocator<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, hash<_KeyT>, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, hash<_KeyT>>,
            pair<_KeyT, T>,
        >,
    >,
    p3: impl Fn(
        *const _KeyT,
        *mut V,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __arg1: *const _KeyT,
    __arg2: *mut V,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, hash<_KeyT>, equal_to<_KeyT>>: hashing::Call<_KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
    *mut pair<_KeyT, T>: ConstructAt<_KeyT, V, *const _KeyT, *mut U>,
{
    HashTableEmplaceUniqueClosure_2::<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, hash<_KeyT>, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, hash<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        *const _KeyT,
        *mut U,
        HashTableZoneAllocator<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, hash<_KeyT>, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, hash<_KeyT>>,
            pair<_KeyT, T>,
        >,
    >::call_2::<V>(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2<
    _KeyT: Copy,
    _Arg2: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        *mut _KeyT,
        _Arg2,
        X,
    >,
    p3: impl Fn(
        *mut _KeyT,
        *mut Y,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __arg1: *mut _KeyT,
    __arg2: *mut Y,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        *mut _KeyT,
        _Arg2,
        X,
    >: CallWithKeyWasmCode<_KeyT, *mut _KeyT, *mut Y, T>,
{
    <HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        *mut _KeyT,
        _Arg2,
        X,
    > as CallWithKeyWasmCode<_KeyT, *mut _KeyT, *mut Y, T>>::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_arg2_hash_value_type<
    _KeyT: Copy,
    _Arg1: Copy,
    _Arg2: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        allocator<pair<_KeyT, T>>,
        _Arg1,
        _Arg2,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            pair<_KeyT, T>,
        >,
    >,
    p3: impl Fn(_KeyT, W) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __arg1: *mut _KeyT,
    __arg2: *mut W,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>: hashing::Call<_KeyT, ()>,
    __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>: small_map::Call<pair<_KeyT, T>, _KeyT>,
    *mut pair<_KeyT, T>: ConstructAt<_KeyT, W, _Arg1, _Arg2>,
{
    HashTableEmplaceUniqueClosure_2::<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        allocator<pair<_KeyT, T>>,
        _Arg1,
        _Arg2,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            pair<_KeyT, T>,
        >,
    >::call_2::<W>(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_arg2_ptr<T: Copy, U: Copy, V: Copy, W: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, V, equal_to<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, equal_to<*mut T>, V>,
        allocator<pair<*mut T, unique_ptr<U, default_delete<U>>>>,
        *mut W,
        unique_ptr<U, default_delete<U>>,
        __hash_table<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, V, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, equal_to<*mut T>, V>,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
    >,
    p3: impl Fn(
        *mut *mut T,
        *mut unique_ptr<U, default_delete<U>>,
    ) -> pair<
        __hash_iterator<
            *mut __hash_node<
                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
            >,
        >,
        bool,
    > + Copy,
    __arg1: *mut *mut T,
    __arg2: *mut unique_ptr<U, default_delete<U>>,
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
    __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, V, equal_to<*mut T>>:
        hashing::Call<*mut T, ()>,
{
    HashTableEmplaceUniqueClosure_2::<
        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, V, equal_to<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, equal_to<*mut T>, V>,
        allocator<pair<*mut T, unique_ptr<U, default_delete<U>>>>,
        *mut W,
        unique_ptr<U, default_delete<U>>,
        __hash_table<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, V, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, equal_to<*mut T>, V>,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
    >::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_i32_i32<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *const i32, *const i32) -> PairI32ValueTypeI32 + Copy,
    p3: impl Fn(T, T) -> PairI32ValueTypeI32 + Copy,
    __arg1: *const i32,
    __arg2: *const i32,
) -> PairI32ValueTypeI32 {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_i32<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut i32, *mut i32) -> PairI32ValueTypeI32 + Copy,
    p3: impl Fn(T, T) -> PairI32ValueTypeI32 + Copy,
    __arg1: *mut i32,
    __arg2: *mut i32,
) -> PairI32ValueTypeI32 {
    __with_key(__arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_arg2_string_hash_value_type_string<T: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<string, T>,
        __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
        __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
        allocator<pair<string, T>>,
        *const string,
        *const T,
        __hash_table<
            __hash_value_type<string, T>,
            __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
            __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
            pair<string, T>,
        >,
    >,
    p3: impl Fn(
        *const string,
        *const T,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>, bool>
    + Copy,
    __arg1: *const string,
    __arg2: *const T,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<string, T>, pair<string, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>,
    >: rt::Destroy,
    *mut pair<string, T>: ConstructAt<*const string, *const T, *const string, *const T>,
{
    HashTableEmplaceUniqueClosure_2::<
        __hash_value_type<string, T>,
        __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
        __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
        allocator<pair<string, T>>,
        *const string,
        *const T,
        __hash_table<
            __hash_value_type<string, T>,
            __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
            __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
            pair<string, T>,
        >,
    >::call::<*const string, *const T>(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_arg2_string_hash_value_type<_Arg1: Copy, _Arg2: Copy, T: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<string, T>,
        __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
        __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
        allocator<pair<string, T>>,
        _Arg1,
        _Arg2,
        __hash_table<
            __hash_value_type<string, T>,
            __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
            __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
            pair<string, T>,
        >,
    >,
    p3: impl Fn(
        *mut string,
        *mut T,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>, bool>
    + Copy,
    __arg1: *mut string,
    __arg2: *mut T,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<string, T>, pair<string, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>,
    >: rt::Destroy,
    *mut pair<string, T>: ConstructAt<*mut string, *mut T, _Arg1, _Arg2>,
{
    HashTableEmplaceUniqueClosure_2::<
        __hash_value_type<string, T>,
        __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
        __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
        allocator<pair<string, T>>,
        _Arg1,
        _Arg2,
        __hash_table<
            __hash_value_type<string, T>,
            __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
            __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
            pair<string, T>,
        >,
    >::call::<*mut string, *mut T>(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_with_arg2_string_value_type<_Arg2: Copy, T: Copy>(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureStringPair<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        *const string,
        _Arg2,
    >,
    p3: TreeEmplaceUniqueClosureStringPair_2<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        *const string,
        _Arg2,
    >,
    __arg1: *const string,
    __arg2: *mut T,
) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
    >: rt::Destroy,
{
    TreeEmplaceUniqueClosureStringPair::call::<
        _,
        unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >,
    >(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_with_arg2_string_value_type_ref<_Arg2: Copy, T: Copy, U: Copy, V: Copy>(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureStringPair<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        *mut string,
        _Arg2,
    >,
    p3: TreeEmplaceUniqueClosureStringPair_2<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        *mut string,
        _Arg2,
    >,
    __arg1: *mut string,
    __arg2: U,
) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
where
    V: rt::Destroy
        + NewWithValue<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        > + Deref<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            *mut __tree_node<__value_type<string, T>, pair<string, T>>,
        > + GetDeleter<__tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>>
        + tree::Get<__tree_node<__value_type<string, T>, pair<string, T>>>
        + Release<__tree_node<__value_type<string, T>, pair<string, T>>>,
    __tree_node<__value_type<string, T>, pair<string, T>>:
        ConstructWithNaString<*mut string, U, allocator<__tree_node<__value_type<string, T>, pair<string, T>>>, _Arg2>,
{
    TreeEmplaceUniqueClosureStringPair::<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        *mut string,
        _Arg2,
    >::call::<U, V>(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_hash_value_type_2<
    _KeyT: Copy,
    _Arg2: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        V,
        *const _KeyT,
        _Arg2,
        W,
    >,
    p3: impl Fn(X, Y) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool> + Copy,
    __arg1: *const _KeyT,
    __arg2: Z,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        V,
        *const _KeyT,
        _Arg2,
        W,
    >: CallWithKeyWasmCode<_KeyT, *const _KeyT, Z, T>,
{
    <HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        V,
        *const _KeyT,
        _Arg2,
        W,
    > as CallWithKeyWasmCode<_KeyT, *const _KeyT, Z, T>>::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_arg2_usize(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *mut usize, *mut *mut JitPage) -> PairUsizeValueTypeJitPage + Copy,
    p3: impl Fn(*mut usize, *mut *mut JitPage) -> PairUsizeValueTypeJitPage + Copy,
    __arg1: *mut usize,
    __arg2: *mut *mut JitPage,
) -> PairUsizeValueTypeJitPage {
    __with_key(__arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_arg2_heap_object<_Arg1: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<TaggedHeapObject, NativeContextTagInfo>,
        UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo,
        UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo,
        allocator<pair<TaggedHeapObject, NativeContextTagInfo>>,
        _Arg1,
        NativeContextTagInfo,
        HashTableNativeContextTagInfo,
    >,
    p3: impl Fn(TaggedHeapObject, NativeContextTagInfo) -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool>
    + Copy,
    __arg1: *mut TaggedHeapObject,
    __arg2: *mut NativeContextTagInfo,
) -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool> {
    HashTableEmplaceUniqueClosure_2::<
        __hash_value_type<TaggedHeapObject, NativeContextTagInfo>,
        UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo,
        UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo,
        allocator<pair<TaggedHeapObject, NativeContextTagInfo>>,
        _Arg1,
        NativeContextTagInfo,
        HashTableNativeContextTagInfo,
    >::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "benchmarks")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*mut WrapperTypeInfo, *mut *mut WrapperTypeInfo, *mut Global<ObjectTemplate>, Global<ObjectTemplate>, TreeNodeObjectTemplate, *mut *mut WrapperTypeInfo, *mut Global<ObjectTemplate>, pair<TreeIteratorObjectTemplate, bool>, *mut WrapperTypeInfo, Global<ObjectTemplate>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut WrapperTypeInfo, *mut *mut WrapperTypeInfo, *mut Global<ObjectTemplate>) -> pair<TreeIteratorObjectTemplate, bool> + Copy, p3: impl Fn(*mut *mut WrapperTypeInfo, *mut Global<ObjectTemplate>) -> pair<TreeIteratorObjectTemplate, bool> + Copy, __arg1: *mut *mut WrapperTypeInfo, __arg2: *mut Global<ObjectTemplate>) -> pair<TreeIteratorObjectTemplate, bool> = __try_key_extraction_impl_object_template);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*const AstRawString, *const *const AstRawString, *mut *const SourceTextModuleDescriptorEntry, *const SourceTextModuleDescriptorEntry, TreeNodeSourceTextModuleDescriptorEntry, *const *const AstRawString, *mut *const SourceTextModuleDescriptorEntry, PairAstRawStringTreeIterator, *const *const AstRawString, *mut *const SourceTextModuleDescriptorEntry>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *const AstRawString, *const *const AstRawString, *mut *const SourceTextModuleDescriptorEntry) -> PairAstRawStringTreeIterator + Copy, p3: impl Fn(*const *const AstRawString, *mut *const SourceTextModuleDescriptorEntry) -> PairAstRawStringTreeIterator + Copy, __arg1: *const *const AstRawString, __arg2: *mut *const SourceTextModuleDescriptorEntry) -> PairAstRawStringTreeIterator = __try_key_extraction_impl_with_arg2_source_text_module_descriptor_entry);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*const AstRawString, *mut *const AstRawString, *mut *mut SourceTextModuleDescriptorEntry, *mut SourceTextModuleDescriptorEntry, TreeNodeSourceTextModuleDescriptorEntry_2, *mut *const AstRawString, *mut *mut SourceTextModuleDescriptorEntry, PairAstRawStringTreeIterator_2, *mut *const AstRawString, *mut *mut SourceTextModuleDescriptorEntry>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *const AstRawString, *mut *const AstRawString, *mut *mut SourceTextModuleDescriptorEntry) -> PairAstRawStringTreeIterator_2 + Copy, p3: impl Fn(*mut *const AstRawString, *mut *mut SourceTextModuleDescriptorEntry) -> PairAstRawStringTreeIterator_2 + Copy, __arg1: *mut *const AstRawString, __arg2: *mut *mut SourceTextModuleDescriptorEntry) -> PairAstRawStringTreeIterator_2 = __try_key_extraction_impl_with_arg2_source_text_module_descriptor_entry_ref);

impl<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy, _Arg2: Copy, X: Copy, Y: Copy>
    TryKeyExtractionImplEmplaceUniqueClosureClosureWithArg1<
        _KeyT,
        T,
        U,
        V,
        W,
        *mut _KeyT,
        _Arg2,
        X,
        *mut _KeyT,
        *mut Y,
        *mut _KeyT,
        *mut Y,
        pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>,
        HashTableEmplaceUniqueClosure_2<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            W,
            *mut _KeyT,
            _Arg2,
            X,
        >,
    > for __priority_tag_1
where
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        *mut _KeyT,
        _Arg2,
        X,
    >: CallWithKeyWasmCode<_KeyT, *mut _KeyT, *mut Y, T>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: HashTableEmplaceUniqueClosure_2<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            W,
            *mut _KeyT,
            _Arg2,
            X,
        >,
        p3: impl Fn(
            *mut _KeyT,
            *mut Y,
        ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
        + Copy,
        __arg1: *mut _KeyT,
        __arg2: *mut Y,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool> {
        __try_key_extraction_impl_with_arg2::<_KeyT, _Arg2, T, U, V, W, X, Y>(p1, __with_key, p3, __arg1, __arg2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*mut *const rt::c_void, *mut *mut *const rt::c_void, *mut *mut rt::c_void, *mut u8, TreeNodeU8Ptr, *mut *const rt::c_void, *mut *mut rt::c_void, PairVoidPtr, *mut *mut *const rt::c_void, *mut rt::c_void>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut *const rt::c_void, *mut *mut *const rt::c_void, *mut *mut rt::c_void) -> PairVoidPtr + Copy, p3: impl Fn(*mut *const rt::c_void, *mut *mut rt::c_void) -> PairVoidPtr + Copy, __arg1: *mut *mut *const rt::c_void, __arg2: *mut *mut rt::c_void) -> PairVoidPtr = __try_key_extraction_impl_with_arg2_mutrtcvoid);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<i32, *mut i32, *const OsrScopeState, OsrScopeState, TreeNodeOsrScopeState, *mut i32, *const OsrScopeState, PairI32ValueTypeOsrScopeState, *mut i32, *const OsrScopeState>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *mut i32, *const OsrScopeState) -> PairI32ValueTypeOsrScopeState + Copy, p3: impl Fn(*mut i32, *const OsrScopeState) -> PairI32ValueTypeOsrScopeState + Copy, __arg1: *mut i32, __arg2: *const OsrScopeState) -> PairI32ValueTypeOsrScopeState = __try_key_extraction_impl_with_arg2_osr_scope_state);

impl<T: Copy>
    TryKeyExtractionImplWithArg1<
        i32,
        *const i32,
        *const i32,
        i32,
        TreeNodeI32I32ValueType,
        T,
        T,
        PairI32ValueTypeI32,
        *const i32,
        *const i32,
    > for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(*const i32, *const i32, *const i32) -> PairI32ValueTypeI32 + Copy,
        p3: impl Fn(T, T) -> PairI32ValueTypeI32 + Copy,
        __arg1: *const i32,
        __arg2: *const i32,
    ) -> PairI32ValueTypeI32 {
        __try_key_extraction_impl_with_arg2_i32_i32::<T>(p1, __with_key, p3, __arg1, __arg2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<i32, *const i32, *mut i32, i32, TreeNodeI32I32ValueType, *const i32, *mut i32, PairI32ValueTypeI32, *const i32, *mut i32>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const i32, *mut i32) -> PairI32ValueTypeI32 + Copy, p3: impl Fn(*const i32, *mut i32) -> PairI32ValueTypeI32 + Copy, __arg1: *const i32, __arg2: *mut i32) -> PairI32ValueTypeI32 = __try_key_extraction_impl_with_arg2_i32_ref_i32);

impl<T: Copy, U: Copy, V: Copy>
    TryKeyExtractionImplWithArg1<i32, *mut i32, *mut i32, i32, TreeNodeI32I32ValueType, T, T, PairI32ValueTypeI32, U, V>
    for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(*const i32, *mut i32, *mut i32) -> PairI32ValueTypeI32 + Copy,
        p3: impl Fn(T, T) -> PairI32ValueTypeI32 + Copy,
        __arg1: *mut i32,
        __arg2: *mut i32,
    ) -> PairI32ValueTypeI32 {
        __try_key_extraction_impl_with_arg2_i32::<T>(p1, __with_key, p3, __arg1, __arg2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<i32, *const i32, *const u32, u32, TreeNodeU32I32, *const i32, *const u32, PairI32ValueTypeU32, *const i32, *const u32>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const i32, *const u32) -> PairI32ValueTypeU32 + Copy, p3: impl Fn(*const i32, *const u32) -> PairI32ValueTypeU32 + Copy, __arg1: *const i32, __arg2: *const u32) -> PairI32ValueTypeU32 = __try_key_extraction_impl_closure_u32);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<i32, *mut i32, *mut u32, u32, TreeNodeU32I32, *mut i32, *mut u32, PairI32ValueTypeU32, *mut i32, *mut u32>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *mut i32, *mut u32) -> PairI32ValueTypeU32 + Copy, p3: impl Fn(*mut i32, *mut u32) -> PairI32ValueTypeU32 + Copy, __arg1: *mut i32, __arg2: *mut u32) -> PairI32ValueTypeU32 = __try_key_extraction_impl_closure_u32_ref);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<i32, *const i32, *const PersistentMap<*mut Node, FieldOrElementValue>, PersistentMap<*mut Node, FieldOrElementValue>, TreeNodeNodePersistentMapI32, *const i32, *const PersistentMap<*mut Node, FieldOrElementValue>, pair<TreeIteratorNodeI32, bool>, *const i32, *const PersistentMap<*mut Node, FieldOrElementValue>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const i32, *const PersistentMap<*mut Node, FieldOrElementValue>) -> pair<TreeIteratorNodeI32, bool> + Copy, p3: impl Fn(*const i32, *const PersistentMap<*mut Node, FieldOrElementValue>) -> pair<TreeIteratorNodeI32, bool> + Copy, __arg1: *const i32, __arg2: *const PersistentMap<*mut Node, FieldOrElementValue>) -> pair<TreeIteratorNodeI32, bool> = __try_key_extraction_impl_with_arg2_node_persistent_map_i32);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<i32, *mut i32, *mut PersistentMap<*mut Node, FieldOrElementValue>, PersistentMap<*mut Node, FieldOrElementValue>, TreeNodeNodePersistentMapI32, *mut i32, *mut PersistentMap<*mut Node, FieldOrElementValue>, pair<TreeIteratorNodeI32, bool>, *mut i32, *mut PersistentMap<*mut Node, FieldOrElementValue>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *mut i32, *mut PersistentMap<*mut Node, FieldOrElementValue>) -> pair<TreeIteratorNodeI32, bool> + Copy, p3: impl Fn(*mut i32, *mut PersistentMap<*mut Node, FieldOrElementValue>) -> pair<TreeIteratorNodeI32, bool> + Copy, __arg1: *mut i32, __arg2: *mut PersistentMap<*mut Node, FieldOrElementValue>) -> pair<TreeIteratorNodeI32, bool> = __try_key_extraction_impl_with_arg2_node_persistent_map_ref_i32);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<i32, *mut i32, *mut *mut Int32Constant, *mut Int32Constant, TreeNodeInt32Constant, *mut i32, *mut *mut Int32Constant, PairI32ValueTypeInt32Constant, *mut i32, *mut *mut Int32Constant>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *mut i32, *mut *mut Int32Constant) -> PairI32ValueTypeInt32Constant + Copy, p3: impl Fn(*mut i32, *mut *mut Int32Constant) -> PairI32ValueTypeInt32Constant + Copy, __arg1: *mut i32, __arg2: *mut *mut Int32Constant) -> PairI32ValueTypeInt32Constant = __try_key_extraction_impl_with_arg2_int32_constant);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<i32, *mut i32, *mut *mut SmiConstant, *mut SmiConstant, TreeNodeSmiConstant, *mut i32, *mut *mut SmiConstant, PairI32ValueTypeSmiConstant, *mut i32, *mut *mut SmiConstant>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *mut i32, *mut *mut SmiConstant) -> PairI32ValueTypeSmiConstant + Copy, p3: impl Fn(*mut i32, *mut *mut SmiConstant) -> PairI32ValueTypeSmiConstant + Copy, __arg1: *mut i32, __arg2: *mut *mut SmiConstant) -> PairI32ValueTypeSmiConstant = __try_key_extraction_impl_with_arg2_smi_constant);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<i32, *mut i32, *mut *mut TaggedIndexConstant, *mut TaggedIndexConstant, TreeNodeTaggedIndexConstant, *mut i32, *mut *mut TaggedIndexConstant, PairI32ValueTypeTaggedIndexConstant, *mut i32, *mut *mut TaggedIndexConstant>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *mut i32, *mut *mut TaggedIndexConstant) -> PairI32ValueTypeTaggedIndexConstant + Copy, p3: impl Fn(*mut i32, *mut *mut TaggedIndexConstant) -> PairI32ValueTypeTaggedIndexConstant + Copy, __arg1: *mut i32, __arg2: *mut *mut TaggedIndexConstant) -> PairI32ValueTypeTaggedIndexConstant = __try_key_extraction_impl_with_arg2_tagged_index_constant);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<isize, *mut isize, *mut *mut ProtocolPromiseHandler, unique_ptr<ProtocolPromiseHandler, default_delete<ProtocolPromiseHandler>>, __tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>, *mut isize, *mut *mut ProtocolPromiseHandler, PairIsizeValueTypeProtocolPromiseHandler, *mut isize, *mut *mut ProtocolPromiseHandler>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const isize, *mut isize, *mut *mut ProtocolPromiseHandler) -> PairIsizeValueTypeProtocolPromiseHandler + Copy, p3: impl Fn(*mut isize, *mut *mut ProtocolPromiseHandler) -> PairIsizeValueTypeProtocolPromiseHandler + Copy, __arg1: *mut isize, __arg2: *mut *mut ProtocolPromiseHandler) -> PairIsizeValueTypeProtocolPromiseHandler = __try_key_extraction_impl_with_arg2_protocol_promise_handler);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<isize, *mut isize, *mut *mut IntPtrConstant, *mut IntPtrConstant, TreeNodeIntPtrConstant, *mut isize, *mut *mut IntPtrConstant, PairIsizeValueTypeIntPtrConstant, *mut isize, *mut *mut IntPtrConstant>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const isize, *mut isize, *mut *mut IntPtrConstant) -> PairIsizeValueTypeIntPtrConstant + Copy, p3: impl Fn(*mut isize, *mut *mut IntPtrConstant) -> PairIsizeValueTypeIntPtrConstant + Copy, __arg1: *mut isize, __arg2: *mut *mut IntPtrConstant) -> PairIsizeValueTypeIntPtrConstant = __try_key_extraction_impl_with_arg2_int_ptr_constant);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<pair<*mut Node, usize>, *const pair<*mut Node, usize>, *const BranchCondition, BranchCondition, TreeNodeBranchCondition, *const pair<*mut Node, usize>, *const BranchCondition, pair<TreeIteratorBranchCondition, bool>, *const pair<*mut Node, usize>, *const BranchCondition>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const pair<*mut Node, usize>, *const pair<*mut Node, usize>, *const BranchCondition) -> pair<TreeIteratorBranchCondition, bool> + Copy, p3: impl Fn(*const pair<*mut Node, usize>, *const BranchCondition) -> pair<TreeIteratorBranchCondition, bool> + Copy, __arg1: *const pair<*mut Node, usize>, __arg2: *const BranchCondition) -> pair<TreeIteratorBranchCondition, bool> = __try_key_extraction_impl_with_arg2_branch_condition);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<pair<*mut Node, usize>, *mut pair<*mut Node, usize>, *mut BranchCondition, BranchCondition, TreeNodeBranchCondition, *mut pair<*mut Node, usize>, *mut BranchCondition, pair<TreeIteratorBranchCondition, bool>, *mut pair<*mut Node, usize>, *mut BranchCondition>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const pair<*mut Node, usize>, *mut pair<*mut Node, usize>, *mut BranchCondition) -> pair<TreeIteratorBranchCondition, bool> + Copy, p3: impl Fn(*mut pair<*mut Node, usize>, *mut BranchCondition) -> pair<TreeIteratorBranchCondition, bool> + Copy, __arg1: *mut pair<*mut Node, usize>, __arg2: *mut BranchCondition) -> pair<TreeIteratorBranchCondition, bool> = __try_key_extraction_impl_with_arg2_branch_condition_ref);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<pair<*mut Node, usize>, *const pair<*mut Node, usize>, *const NodeWithType, NodeWithType, TreeNodeNodeWithType, *const pair<*mut Node, usize>, *const NodeWithType, pair<TreeIteratorNodeWithType, bool>, *const pair<*mut Node, usize>, *const NodeWithType>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const pair<*mut Node, usize>, *const pair<*mut Node, usize>, *const NodeWithType) -> pair<TreeIteratorNodeWithType, bool> + Copy, p3: impl Fn(*const pair<*mut Node, usize>, *const NodeWithType) -> pair<TreeIteratorNodeWithType, bool> + Copy, __arg1: *const pair<*mut Node, usize>, __arg2: *const NodeWithType) -> pair<TreeIteratorNodeWithType, bool> = __try_key_extraction_impl_with_arg2_node_with_type);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<pair<*mut Node, usize>, *mut pair<*mut Node, usize>, *mut NodeWithType, NodeWithType, TreeNodeNodeWithType, *mut pair<*mut Node, usize>, *mut NodeWithType, pair<TreeIteratorNodeWithType, bool>, *mut pair<*mut Node, usize>, *mut NodeWithType>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const pair<*mut Node, usize>, *mut pair<*mut Node, usize>, *mut NodeWithType) -> pair<TreeIteratorNodeWithType, bool> + Copy, p3: impl Fn(*mut pair<*mut Node, usize>, *mut NodeWithType) -> pair<TreeIteratorNodeWithType, bool> + Copy, __arg1: *mut pair<*mut Node, usize>, __arg2: *mut NodeWithType) -> pair<TreeIteratorNodeWithType, bool> = __try_key_extraction_impl_with_arg2_node_with_type_ref);
#[cfg(feature = "shell")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<shared_ptr<Worker>, *const shared_ptr<Worker>, *mut pair<Global<Context>, Global<Function>>, pair<Global<Context>, Global<Function>>, __tree_node<ValueTypeContext, PairWorkerConst>, *const shared_ptr<Worker>, *mut pair<Global<Context>, Global<Function>>, PairWorkerValueType, *const shared_ptr<Worker>, pair<Global<Context>, Global<Function>>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const shared_ptr<Worker>, *const shared_ptr<Worker>, *mut pair<Global<Context>, Global<Function>>) -> PairWorkerValueType + Copy, p3: impl Fn(*const shared_ptr<Worker>, *mut pair<Global<Context>, Global<Function>>) -> PairWorkerValueType + Copy, __arg1: *const shared_ptr<Worker>, __arg2: *mut pair<Global<Context>, Global<Function>>) -> PairWorkerValueType = __try_key_extraction_impl_copy);
#[cfg(feature = "cctest")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<string, *mut string, *mut *mut CcTest, *mut CcTest, TreeNodeCcTest, *mut string, *mut *mut CcTest, PairStringValueTypeCcTest, string, *mut CcTest>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut string, *mut *mut CcTest) -> PairStringValueTypeCcTest + Copy, p3: impl Fn(*mut string, *mut *mut CcTest) -> PairStringValueTypeCcTest + Copy, __arg1: *mut string, __arg2: *mut *mut CcTest) -> PairStringValueTypeCcTest = __try_key_extraction_impl_arg1_basic_string);
#[cfg(feature = "benchmarks")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<string, *const string, *mut CounterStat, CounterStat, TreeNodeCounterStat, *const string, *mut CounterStat, PairStringValueTypeCounterStat, *const string, CounterStat>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const string, *mut CounterStat) -> PairStringValueTypeCounterStat + Copy, p3: impl Fn(*const string, *mut CounterStat) -> PairStringValueTypeCounterStat + Copy, __arg1: *const string, __arg2: *mut CounterStat) -> PairStringValueTypeCounterStat = __try_key_extraction_impl_counter_stat);

#[cfg(feature = "torque_base")]
impl<T: Copy, _Arg2: Copy>
    TryKeyExtractionImplEmplaceUniqueClosureWithArg1<
        T,
        *const string,
        _Arg2,
        *mut T,
        pair<
            __tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>,
            bool,
        >,
        TreeEmplaceUniqueClosureStringPair<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            *const string,
            _Arg2,
        >,
        TreeEmplaceUniqueClosureStringPair_2<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            *const string,
            _Arg2,
        >,
        (),
    > for __priority_tag_1
where
    unique_ptr_2<
        __tree_node<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: TreeEmplaceUniqueClosureStringPair<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            *const string,
            _Arg2,
        >,
        p3: TreeEmplaceUniqueClosureStringPair_2<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            *const string,
            _Arg2,
        >,
        __arg1: *const string,
        __arg2: *mut T,
    ) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
    {
        __try_key_extraction_impl_with_arg2_string_value_type::<_Arg2, T>(p1, __with_key, p3, __arg1, __arg2)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy, _Arg2: Copy, U: Copy, V: Copy>
    TryKeyExtractionImplEmplaceUniqueClosureWithArg1<
        T,
        *mut string,
        _Arg2,
        U,
        pair<
            __tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>,
            bool,
        >,
        TreeEmplaceUniqueClosureStringPair<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            *mut string,
            _Arg2,
        >,
        TreeEmplaceUniqueClosureStringPair_2<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            *mut string,
            _Arg2,
        >,
        V,
    > for __priority_tag_1
where
    V: rt::Destroy
        + NewWithValue<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        > + Deref<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            *mut __tree_node<__value_type<string, T>, pair<string, T>>,
        > + GetDeleter<__tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>>
        + tree::Get<__tree_node<__value_type<string, T>, pair<string, T>>>
        + Release<__tree_node<__value_type<string, T>, pair<string, T>>>,
    __tree_node<__value_type<string, T>, pair<string, T>>:
        ConstructWithNaString<*mut string, U, allocator<__tree_node<__value_type<string, T>, pair<string, T>>>, _Arg2>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: TreeEmplaceUniqueClosureStringPair<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            *mut string,
            _Arg2,
        >,
        p3: TreeEmplaceUniqueClosureStringPair_2<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            *mut string,
            _Arg2,
        >,
        __arg1: *mut string,
        __arg2: U,
    ) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
    {
        __try_key_extraction_impl_with_arg2_string_value_type_ref::<_Arg2, T, U, V>(p1, __with_key, p3, __arg1, __arg2)
    }
}

#[cfg(feature = "redline")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<string, *mut string, *mut SelectorRegistryEntry<Program>, SelectorRegistryEntry<Program>, TreeNodeSelectorRegistryEntry, *mut string, *mut SelectorRegistryEntry<Program>, pair<TreeIteratorSelectorRegistryEntry, bool>, *mut string, SelectorRegistryEntry<Program>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut string, *mut SelectorRegistryEntry<Program>) -> pair<TreeIteratorSelectorRegistryEntry, bool> + Copy, p3: impl Fn(*mut string, *mut SelectorRegistryEntry<Program>) -> pair<TreeIteratorSelectorRegistryEntry, bool> + Copy, __arg1: *mut string, __arg2: *mut SelectorRegistryEntry<Program>) -> pair<TreeIteratorSelectorRegistryEntry, bool> = crate::experimental::redline::copies::lib::utility::__try_key_extraction_impl_string);
#[cfg(feature = "redline")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<string, *mut string, *mut SelectorRegistryEntry<Generator>, SelectorRegistryEntry<Generator>, TreeNodeSelectorRegistryEntry_2, *mut string, *mut SelectorRegistryEntry<Generator>, pair<TreeIteratorSelectorRegistryEntry_2, bool>, *mut string, SelectorRegistryEntry<Generator>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut string, *mut SelectorRegistryEntry<Generator>) -> pair<TreeIteratorSelectorRegistryEntry_2, bool> + Copy, p3: impl Fn(*mut string, *mut SelectorRegistryEntry<Generator>) -> pair<TreeIteratorSelectorRegistryEntry_2, bool> + Copy, __arg1: *mut string, __arg2: *mut SelectorRegistryEntry<Generator>) -> pair<TreeIteratorSelectorRegistryEntry_2, bool> = crate::experimental::redline::copies::lib::utility::__try_key_extraction_impl_string_2);
#[cfg(feature = "redline")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<string, *mut string, *mut SelectorRegistryEntry<Mutator>, SelectorRegistryEntry<Mutator>, TreeNodeSelectorRegistryEntry_3, *mut string, *mut SelectorRegistryEntry<Mutator>, pair<TreeIteratorSelectorRegistryEntry_3, bool>, *mut string, SelectorRegistryEntry<Mutator>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut string, *mut SelectorRegistryEntry<Mutator>) -> pair<TreeIteratorSelectorRegistryEntry_3, bool> + Copy, p3: impl Fn(*mut string, *mut SelectorRegistryEntry<Mutator>) -> pair<TreeIteratorSelectorRegistryEntry_3, bool> + Copy, __arg1: *mut string, __arg2: *mut SelectorRegistryEntry<Mutator>) -> pair<TreeIteratorSelectorRegistryEntry_3, bool> = crate::experimental::redline::copies::lib::utility::__try_key_extraction_impl_string_3);
#[cfg(feature = "benchmarks")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<string, *const string, *const string, string, TreeNodeStringConst, *const string, *const string, PairStringValueTypeStringBasicString, *const string, *const string>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const string, *const string) -> PairStringValueTypeStringBasicString + Copy, p3: impl Fn(*const string, *const string) -> PairStringValueTypeStringBasicString + Copy, __arg1: *const string, __arg2: *const string) -> PairStringValueTypeStringBasicString = crate::test_::benchmarks::cpp::copies::lib::utility::__try_key_extraction_impl_string);
#[cfg(feature = "benchmarks")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<string, *mut string, *mut string, string, TreeNodeStringConst, *mut string, *mut string, PairStringValueTypeStringBasicString, string, string>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut string, *mut string) -> PairStringValueTypeStringBasicString + Copy, p3: impl Fn(*mut string, *mut string) -> PairStringValueTypeStringBasicString + Copy, __arg1: *mut string, __arg2: *mut string) -> PairStringValueTypeStringBasicString = __try_key_extraction_impl_string_basic_string);
#[cfg(feature = "testing")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<string, *mut string, *mut TypeParameterizedTestSuiteInfo, TypeParameterizedTestSuiteInfo, TreeNodeTypeParameterizedTestSuiteInfo, *mut string, *mut TypeParameterizedTestSuiteInfo, PairStringValueTypeTypeParameterizedTestSuiteInfo, string, TypeParameterizedTestSuiteInfo>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut string, *mut TypeParameterizedTestSuiteInfo) -> PairStringValueTypeTypeParameterizedTestSuiteInfo + Copy, p3: impl Fn(*mut string, *mut TypeParameterizedTestSuiteInfo) -> PairStringValueTypeTypeParameterizedTestSuiteInfo + Copy, __arg1: *mut string, __arg2: *mut TypeParameterizedTestSuiteInfo) -> PairStringValueTypeTypeParameterizedTestSuiteInfo = crate::test_::common::copies::lib::utility::__try_key_extraction_impl_closure);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<string, *const string, *mut ExportSnapshot, ExportSnapshot, TreeNodeExportSnapshot, *const string, *mut ExportSnapshot, PairStringValueTypeExportSnapshot, *const string, ExportSnapshot>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const string, *mut ExportSnapshot) -> PairStringValueTypeExportSnapshot + Copy, p3: impl Fn(*const string, *mut ExportSnapshot) -> PairStringValueTypeExportSnapshot + Copy, __arg1: *const string, __arg2: *mut ExportSnapshot) -> PairStringValueTypeExportSnapshot = __try_key_extraction_impl_closure_export_snapshot);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<string, *mut string, *mut Global<Module>, Global<Module>, TreeNodeModule, *mut string, *mut Global<Module>, pair<TreeIteratorModule, bool>, *mut string, Global<Module>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *mut string, *mut Global<Module>) -> pair<TreeIteratorModule, bool> + Copy, p3: impl Fn(*mut string, *mut Global<Module>) -> pair<TreeIteratorModule, bool> + Copy, __arg1: *mut string, __arg2: *mut Global<Module>) -> pair<TreeIteratorModule, bool> = __try_key_extraction_impl_closure_module);
#[cfg(feature = "cctest")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<string, *const string, *mut SymbolInfo, SymbolInfo, TreeNodeSymbolInfo, *const string, *mut SymbolInfo, PairStringValueTypeSymbolInfo, *const string, SymbolInfo>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const string, *mut SymbolInfo) -> PairStringValueTypeSymbolInfo + Copy, p3: impl Fn(*const string, *mut SymbolInfo) -> PairStringValueTypeSymbolInfo + Copy, __arg1: *const string, __arg2: *mut SymbolInfo) -> PairStringValueTypeSymbolInfo = __try_key_extraction_impl_arg1);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<u8, *mut u8, *mut i32, u8, TreeNodeU8, u8, i32, PairU8ValueType, *mut u8, i32>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u8, *mut u8, *mut i32) -> PairU8ValueType + Copy, p3: impl Fn(u8, i32) -> PairU8ValueType + Copy, __arg1: *mut u8, __arg2: *mut i32) -> PairU8ValueType = __try_key_extraction_impl_with_arg2_i32_u8);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<u32, *mut u32, *mut bool, bool, TreeNodeBoolU32, *mut u32, *mut bool, PairU32ValueTypeBool, *mut u32, *mut bool>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *mut u32, *mut bool) -> PairU32ValueTypeBool + Copy, p3: impl Fn(*mut u32, *mut bool) -> PairU32ValueTypeBool + Copy, __arg1: *mut u32, __arg2: *mut bool) -> PairU32ValueTypeBool = __try_key_extraction_impl_with_arg2_bool);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<u32, *mut u32, *mut u32, u32, TreeNodeU32U32, u32, u32, PairU32ValueTypeU32, *mut u32, u32>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *mut u32, *mut u32) -> PairU32ValueTypeU32 + Copy, p3: impl Fn(u32, u32) -> PairU32ValueTypeU32 + Copy, __arg1: *mut u32, __arg2: *mut u32) -> PairU32ValueTypeU32 = __try_key_extraction_impl_with_arg2_u32_u32);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<u32, *mut u32, *mut Vector<*mut InliningTree>, Vector<*mut InliningTree>, TreeNodeInliningTree, *mut u32, *mut Vector<*mut InliningTree>, pair<TreeIteratorInliningTree, bool>, *mut u32, *mut Vector<*mut InliningTree>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *mut u32, *mut Vector<*mut InliningTree>) -> pair<TreeIteratorInliningTree, bool> + Copy, p3: impl Fn(*mut u32, *mut Vector<*mut InliningTree>) -> pair<TreeIteratorInliningTree, bool> + Copy, __arg1: *mut u32, __arg2: *mut Vector<*mut InliningTree>) -> pair<TreeIteratorInliningTree, bool> = __try_key_extraction_impl_with_arg2_inlining_tree);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<u32, *const u32, *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, TreeNodeNodePersistentMapU32, *const u32, *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, pair<TreeIteratorNodeU32, bool>, *const u32, *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *const u32, *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeU32, bool> + Copy, p3: impl Fn(*const u32, *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeU32, bool> + Copy, __arg1: *const u32, __arg2: *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeU32, bool> = __try_key_extraction_impl_with_arg2_node_persistent_map_u32);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<u32, *mut u32, *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, TreeNodeNodePersistentMapU32, *mut u32, *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, pair<TreeIteratorNodeU32, bool>, *mut u32, *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *mut u32, *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeU32, bool> + Copy, p3: impl Fn(*mut u32, *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeU32, bool> + Copy, __arg1: *mut u32, __arg2: *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeU32, bool> = __try_key_extraction_impl_with_arg2_node_persistent_map_ref_u32);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<u32, *mut u32, *mut *mut Uint32Constant, *mut Uint32Constant, TreeNodeUint32Constant, *mut u32, *mut *mut Uint32Constant, PairU32ValueTypeUint32Constant, *mut u32, *mut *mut Uint32Constant>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *mut u32, *mut *mut Uint32Constant) -> PairU32ValueTypeUint32Constant + Copy, p3: impl Fn(*mut u32, *mut *mut Uint32Constant) -> PairU32ValueTypeUint32Constant + Copy, __arg1: *mut u32, __arg2: *mut *mut Uint32Constant) -> PairU32ValueTypeUint32Constant = __try_key_extraction_impl_with_arg2_uint32_constant);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<u32, *mut u32, *mut *mut Zone, MovableLabel, TreeNodeMovableLabel, *mut u32, *mut *mut Zone, PairU32ValueTypeMovableLabel, *mut u32, *mut *mut Zone>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *mut u32, *mut *mut Zone) -> PairU32ValueTypeMovableLabel + Copy, p3: impl Fn(*mut u32, *mut *mut Zone) -> PairU32ValueTypeMovableLabel + Copy, __arg1: *mut u32, __arg2: *mut *mut Zone) -> PairU32ValueTypeMovableLabel = __try_key_extraction_impl_with_arg2_zone_ref);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<u32, *mut u32, *mut CompilationPriority, CompilationPriority, TreeNodeCompilationPriority, u32, CompilationPriority, PairU32ValueTypeCompilationPriority, *mut u32, CompilationPriority>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *mut u32, *mut CompilationPriority) -> PairU32ValueTypeCompilationPriority + Copy, p3: impl Fn(u32, CompilationPriority) -> PairU32ValueTypeCompilationPriority + Copy, __arg1: *mut u32, __arg2: *mut CompilationPriority) -> PairU32ValueTypeCompilationPriority = __try_key_extraction_impl_with_arg2_compilation_priority);

impl<_KeyT: Copy, T: Copy, U: Copy, V: Copy, _Arg2: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    TryKeyExtractionImplEmplaceUniqueClosureClosureWithArg1<
        _KeyT,
        T,
        U,
        equal_to<_KeyT>,
        V,
        *const _KeyT,
        _Arg2,
        W,
        X,
        Y,
        *const _KeyT,
        Z,
        pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>,
        HashTableEmplaceUniqueClosure_2<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            V,
            *const _KeyT,
            _Arg2,
            W,
        >,
    > for __priority_tag_1
where
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        V,
        *const _KeyT,
        _Arg2,
        W,
    >: CallWithKeyWasmCode<_KeyT, *const _KeyT, Z, T>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: HashTableEmplaceUniqueClosure_2<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            V,
            *const _KeyT,
            _Arg2,
            W,
        >,
        p3: impl Fn(X, Y) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
        + Copy,
        __arg1: *const _KeyT,
        __arg2: Z,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool> {
        __try_key_extraction_impl_with_arg2_hash_value_type_2::<_KeyT, _Arg2, T, U, V, W, X, Y, Z>(
            p1, __with_key, p3, __arg1, __arg2,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<usize, *mut usize, *mut unique_ptr<AllocationNode, default_delete<AllocationNode>>, unique_ptr<AllocationNode, default_delete<AllocationNode>>, __tree_node<ValueTypeAllocationNode, PairUsizeConstAllocationNode>, *mut usize, *mut unique_ptr<AllocationNode, default_delete<AllocationNode>>, PairUsizeValueTypeAllocationNode, *mut usize, unique_ptr<AllocationNode, default_delete<AllocationNode>>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *mut usize, *mut unique_ptr<AllocationNode, default_delete<AllocationNode>>) -> PairUsizeValueTypeAllocationNode + Copy, p3: impl Fn(*mut usize, *mut unique_ptr<AllocationNode, default_delete<AllocationNode>>) -> PairUsizeValueTypeAllocationNode + Copy, __arg1: *mut usize, __arg2: *mut unique_ptr<AllocationNode, default_delete<AllocationNode>>) -> PairUsizeValueTypeAllocationNode = __try_key_extraction_impl_with_arg2_allocation_node);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<usize, *mut usize, *mut unique_ptr<WasmCode, default_delete<WasmCode>>, unique_ptr<WasmCode, default_delete<WasmCode>>, __tree_node<ValueTypeWasmCode, PairUsizeConstWasmCode>, *mut usize, *mut unique_ptr<WasmCode, default_delete<WasmCode>>, PairUsizeValueTypeWasmCodeUniquePtr, usize, unique_ptr<WasmCode, default_delete<WasmCode>>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *mut usize, *mut unique_ptr<WasmCode, default_delete<WasmCode>>) -> PairUsizeValueTypeWasmCodeUniquePtr + Copy, p3: impl Fn(*mut usize, *mut unique_ptr<WasmCode, default_delete<WasmCode>>) -> PairUsizeValueTypeWasmCodeUniquePtr + Copy, __arg1: *mut usize, __arg2: *mut unique_ptr<WasmCode, default_delete<WasmCode>>) -> PairUsizeValueTypeWasmCodeUniquePtr = __try_key_extraction_impl_with_arg2_wasm_code_unique_ptr);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<usize, *mut usize, *mut usize, usize, TreeNodeUsizeUsize, usize, usize, PairUsizeValueTypeUsize, *mut usize, *mut usize>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *mut usize, *mut usize) -> PairUsizeValueTypeUsize + Copy, p3: impl Fn(usize, usize) -> PairUsizeValueTypeUsize + Copy, __arg1: *mut usize, __arg2: *mut usize) -> PairUsizeValueTypeUsize = crate::src::copies::lib::utility::__try_key_extraction_impl_with_arg2_usize);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<usize, *mut usize, *mut MoveOnlyType<usize>, MoveOnlyType<usize>, TreeNodeUsizeMoveOnlyType, usize, *mut MoveOnlyType<usize>, pair<TreeIteratorUsizeMoveOnlyType, bool>, *mut usize, MoveOnlyType<usize>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *mut usize, *mut MoveOnlyType<usize>) -> pair<TreeIteratorUsizeMoveOnlyType, bool> + Copy, p3: impl Fn(usize, *mut MoveOnlyType<usize>) -> pair<TreeIteratorUsizeMoveOnlyType, bool> + Copy, __arg1: *mut usize, __arg2: *mut MoveOnlyType<usize>) -> pair<TreeIteratorUsizeMoveOnlyType, bool> = __try_key_extraction_impl_closure_usize);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<usize, *mut usize, *mut JitAllocation, JitAllocation, TreeNodeJitAllocation, *mut usize, *mut JitAllocation, PairUsizeValueTypeJitAllocation, *mut usize, JitAllocation>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *mut usize, *mut JitAllocation) -> PairUsizeValueTypeJitAllocation + Copy, p3: impl Fn(*mut usize, *mut JitAllocation) -> PairUsizeValueTypeJitAllocation + Copy, __arg1: *mut usize, __arg2: *mut JitAllocation) -> PairUsizeValueTypeJitAllocation = __try_key_extraction_impl_with_arg2_jit_allocation);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<usize, *const usize, *mut JitAllocation, JitAllocation, TreeNodeJitAllocation, *const usize, *mut JitAllocation, PairUsizeValueTypeJitAllocation, *const usize, *mut JitAllocation>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *const usize, *mut JitAllocation) -> PairUsizeValueTypeJitAllocation + Copy, p3: impl Fn(*const usize, *mut JitAllocation) -> PairUsizeValueTypeJitAllocation + Copy, __arg1: *const usize, __arg2: *mut JitAllocation) -> PairUsizeValueTypeJitAllocation = __try_key_extraction_impl_with_arg2_jit_allocation_ref);

#[cfg(feature = "v8")]
impl<T: Copy>
    TryKeyExtractionImplWithArg1<
        usize,
        *mut usize,
        *mut *mut JitPage,
        *mut JitPage,
        TreeNodeJitPage,
        *mut usize,
        *mut *mut JitPage,
        PairUsizeValueTypeJitPage,
        T,
        *mut *mut JitPage,
    > for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(*const usize, *mut usize, *mut *mut JitPage) -> PairUsizeValueTypeJitPage + Copy,
        p3: impl Fn(*mut usize, *mut *mut JitPage) -> PairUsizeValueTypeJitPage + Copy,
        __arg1: *mut usize,
        __arg2: *mut *mut JitPage,
    ) -> PairUsizeValueTypeJitPage {
        __try_key_extraction_impl_with_arg2_usize(p1, __with_key, p3, __arg1, __arg2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<usize, *mut usize, *mut *mut Float64Constant, *mut Float64Constant, TreeNodeFloat64Constant, *mut usize, *mut *mut Float64Constant, PairUsizeValueTypeFloat64Constant, *mut usize, *mut *mut Float64Constant>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *mut usize, *mut *mut Float64Constant) -> PairUsizeValueTypeFloat64Constant + Copy, p3: impl Fn(*mut usize, *mut *mut Float64Constant) -> PairUsizeValueTypeFloat64Constant + Copy, __arg1: *mut usize, __arg2: *mut *mut Float64Constant) -> PairUsizeValueTypeFloat64Constant = __try_key_extraction_impl_with_arg2_float64_constant);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<usize, *mut usize, *mut *mut HeapConstant, *mut HeapConstant, TreeNodeHeapConstantUsize, *mut usize, *mut *mut HeapConstant, PairUsizeValueTypeHeapConstant, *mut usize, *mut *mut HeapConstant>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *mut usize, *mut *mut HeapConstant) -> PairUsizeValueTypeHeapConstant + Copy, p3: impl Fn(*mut usize, *mut *mut HeapConstant) -> PairUsizeValueTypeHeapConstant + Copy, __arg1: *mut usize, __arg2: *mut *mut HeapConstant) -> PairUsizeValueTypeHeapConstant = __try_key_extraction_impl_with_arg2_heap_constant_usize);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<usize, *mut usize, *mut *mut HoleyFloat64Constant, *mut HoleyFloat64Constant, TreeNodeHoleyFloat64Constant, *mut usize, *mut *mut HoleyFloat64Constant, PairUsizeValueTypeHoleyFloat64Constant, *mut usize, *mut *mut HoleyFloat64Constant>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *mut usize, *mut *mut HoleyFloat64Constant) -> PairUsizeValueTypeHoleyFloat64Constant + Copy, p3: impl Fn(*mut usize, *mut *mut HoleyFloat64Constant) -> PairUsizeValueTypeHoleyFloat64Constant + Copy, __arg1: *mut usize, __arg2: *mut *mut HoleyFloat64Constant) -> PairUsizeValueTypeHoleyFloat64Constant = __try_key_extraction_impl_with_arg2_holey_float64_constant);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<usize, *mut usize, *mut *mut WasmCode, *mut WasmCode, TreeNodeWasmCode, usize, *mut WasmCode, PairUsizeValueTypeWasmCodePtr, usize, *mut *mut WasmCode>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *mut usize, *mut *mut WasmCode) -> PairUsizeValueTypeWasmCodePtr + Copy, p3: impl Fn(usize, *mut WasmCode) -> PairUsizeValueTypeWasmCodePtr + Copy, __arg1: *mut usize, __arg2: *mut *mut WasmCode) -> PairUsizeValueTypeWasmCodePtr = __try_key_extraction_impl_with_arg2_wasm_code_ptr);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<MachineRepresentation, *mut MachineRepresentation, *const i32, i32, TreeNodeI32MachineRepresentation, MachineRepresentation, i32, PairMachineRepresentationValueTypeI32, MachineRepresentation, *const i32>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const MachineRepresentation, *mut MachineRepresentation, *const i32) -> PairMachineRepresentationValueTypeI32 + Copy, p3: impl Fn(MachineRepresentation, i32) -> PairMachineRepresentationValueTypeI32 + Copy, __arg1: *mut MachineRepresentation, __arg2: *const i32) -> PairMachineRepresentationValueTypeI32 = __try_key_extraction_impl_closure_i32);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<MachineRepresentation, *mut MachineRepresentation, *mut vector<AllocatedOperand, allocator<AllocatedOperand>>, vector<AllocatedOperand, allocator<AllocatedOperand>>, __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>, *mut MachineRepresentation, *mut vector<AllocatedOperand, allocator<AllocatedOperand>>, PairMachineRepresentationValueTypeAllocatedOperand, *mut MachineRepresentation, vector<AllocatedOperand, allocator<AllocatedOperand>>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const MachineRepresentation, *mut MachineRepresentation, *mut vector<AllocatedOperand, allocator<AllocatedOperand>>) -> PairMachineRepresentationValueTypeAllocatedOperand + Copy, p3: impl Fn(*mut MachineRepresentation, *mut vector<AllocatedOperand, allocator<AllocatedOperand>>) -> PairMachineRepresentationValueTypeAllocatedOperand + Copy, __arg1: *mut MachineRepresentation, __arg2: *mut vector<AllocatedOperand, allocator<AllocatedOperand>>) -> PairMachineRepresentationValueTypeAllocatedOperand = __try_key_extraction_impl_closure_allocated_operand);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<MachineRepresentation, *mut MachineRepresentation, *mut vector<ConstantOperand, allocator<ConstantOperand>>, vector<ConstantOperand, allocator<ConstantOperand>>, __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>, *mut MachineRepresentation, *mut vector<ConstantOperand, allocator<ConstantOperand>>, PairMachineRepresentationValueTypeConstantOperand, *mut MachineRepresentation, vector<ConstantOperand, allocator<ConstantOperand>>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const MachineRepresentation, *mut MachineRepresentation, *mut vector<ConstantOperand, allocator<ConstantOperand>>) -> PairMachineRepresentationValueTypeConstantOperand + Copy, p3: impl Fn(*mut MachineRepresentation, *mut vector<ConstantOperand, allocator<ConstantOperand>>) -> PairMachineRepresentationValueTypeConstantOperand + Copy, __arg1: *mut MachineRepresentation, __arg2: *mut vector<ConstantOperand, allocator<ConstantOperand>>) -> PairMachineRepresentationValueTypeConstantOperand = __try_key_extraction_impl_closure_constant_operand);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<RootIndex, *mut RootIndex, *mut *mut RootConstant, *mut RootConstant, TreeNodeRootConstant, *mut RootIndex, *mut *mut RootConstant, PairRootIndex, *mut RootIndex, *mut *mut RootConstant>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const RootIndex, *mut RootIndex, *mut *mut RootConstant) -> PairRootIndex + Copy, p3: impl Fn(*mut RootIndex, *mut *mut RootConstant) -> PairRootIndex + Copy, __arg1: *mut RootIndex, __arg2: *mut *mut RootConstant) -> PairRootIndex = __try_key_extraction_impl_with_arg2_root_constant);

#[cfg(feature = "v8")]
impl<_Arg1: Copy>
    TryKeyExtractionImplEmplaceUniqueClosureClosureWithArg1<
        TaggedHeapObject,
        NativeContextTagInfo,
        ObjectHasher,
        equal_to<TaggedHeapObject>,
        allocator<pair<TaggedHeapObject, NativeContextTagInfo>>,
        _Arg1,
        NativeContextTagInfo,
        HashTableNativeContextTagInfo,
        TaggedHeapObject,
        NativeContextTagInfo,
        *mut TaggedHeapObject,
        *mut NativeContextTagInfo,
        pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool>,
        HashTableEmplaceUniqueClosure_2<
            __hash_value_type<TaggedHeapObject, NativeContextTagInfo>,
            UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo,
            UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo,
            allocator<pair<TaggedHeapObject, NativeContextTagInfo>>,
            _Arg1,
            NativeContextTagInfo,
            HashTableNativeContextTagInfo,
        >,
    > for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: HashTableEmplaceUniqueClosure_2<
            __hash_value_type<TaggedHeapObject, NativeContextTagInfo>,
            UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo,
            UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo,
            allocator<pair<TaggedHeapObject, NativeContextTagInfo>>,
            _Arg1,
            NativeContextTagInfo,
            HashTableNativeContextTagInfo,
        >,
        p3: impl Fn(
            TaggedHeapObject,
            NativeContextTagInfo,
        ) -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool>
        + Copy,
        __arg1: *mut TaggedHeapObject,
        __arg2: *mut NativeContextTagInfo,
    ) -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool> {
        __try_key_extraction_impl_with_arg2_heap_object::<_Arg1>(p1, __with_key, p3, __arg1, __arg2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<TaggedSmi, *mut TaggedSmi, *mut u32, u32, TreeNodeU32Smi, *mut TaggedSmi, *mut u32, PairSmiValueType, *mut TaggedSmi, u32>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const TaggedSmi, *mut TaggedSmi, *mut u32) -> PairSmiValueType + Copy, p3: impl Fn(*mut TaggedSmi, *mut u32) -> PairSmiValueType + Copy, __arg1: *mut TaggedSmi, __arg2: *mut u32) -> PairSmiValueType = __try_key_extraction_impl_with_arg2_u32_smi);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<MoveKey, *mut MoveKey, *mut MigrateMovesDummy, MigrateMovesDummy, TreeNodeMigrateMovesDummy, *mut MoveKey, *mut MigrateMovesDummy, PairMoveKeyMigrateMovesDummy, *mut MoveKey, MigrateMovesDummy>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const MoveKey, *mut MoveKey, *mut MigrateMovesDummy) -> PairMoveKeyMigrateMovesDummy + Copy, p3: impl Fn(*mut MoveKey, *mut MigrateMovesDummy) -> PairMoveKeyMigrateMovesDummy + Copy, __arg1: *mut MoveKey, __arg2: *mut MigrateMovesDummy) -> PairMoveKeyMigrateMovesDummy = __try_key_extraction_impl_with_arg2_migrate_moves_dummy);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<MoveKey, *mut MoveKey, *mut i32, usize, TreeNodeUsizeMoveKey, *mut MoveKey, *mut i32, PairMoveKeyUsize, *mut MoveKey, i32>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const MoveKey, *mut MoveKey, *mut i32) -> PairMoveKeyUsize + Copy, p3: impl Fn(*mut MoveKey, *mut i32) -> PairMoveKeyUsize + Copy, __arg1: *mut MoveKey, __arg2: *mut i32) -> PairMoveKeyUsize = __try_key_extraction_impl_with_arg2_i32_move_key);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<HeapObjectRef, *mut HeapObjectRef, *mut *mut HeapConstant, *mut HeapConstant, TreeNodeHeapConstantHeapObjectRef, *mut HeapObjectRef, *mut *mut HeapConstant, PairHeapObjectRefHeapConstant, *mut HeapObjectRef, *mut *mut HeapConstant>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const HeapObjectRef, *mut HeapObjectRef, *mut *mut HeapConstant) -> PairHeapObjectRefHeapConstant + Copy, p3: impl Fn(*mut HeapObjectRef, *mut *mut HeapConstant) -> PairHeapObjectRefHeapConstant + Copy, __arg1: *mut HeapObjectRef, __arg2: *mut *mut HeapConstant) -> PairHeapObjectRefHeapConstant = __try_key_extraction_impl_with_arg2_heap_constant_heap_object_ref);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<HeapObjectRef, *mut HeapObjectRef, *mut *mut TrustedConstant, *mut TrustedConstant, TreeNodeTrustedConstant, *mut HeapObjectRef, *mut *mut TrustedConstant, PairHeapObjectRefTrustedConstant, *mut HeapObjectRef, *mut *mut TrustedConstant>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const HeapObjectRef, *mut HeapObjectRef, *mut *mut TrustedConstant) -> PairHeapObjectRefTrustedConstant + Copy, p3: impl Fn(*mut HeapObjectRef, *mut *mut TrustedConstant) -> PairHeapObjectRefTrustedConstant + Copy, __arg1: *mut HeapObjectRef, __arg2: *mut *mut TrustedConstant) -> PairHeapObjectRefTrustedConstant = __try_key_extraction_impl_with_arg2_trusted_constant);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*mut Node, *mut *mut Node, *mut CsaLoadEliminationFieldInfo, CsaLoadEliminationFieldInfo, TreeNodeFieldInfo, *mut *mut Node, *mut CsaLoadEliminationFieldInfo, PairNodeValueTypeFieldInfo, *mut *mut Node, *mut CsaLoadEliminationFieldInfo>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Node, *mut *mut Node, *mut CsaLoadEliminationFieldInfo) -> PairNodeValueTypeFieldInfo + Copy, p3: impl Fn(*mut *mut Node, *mut CsaLoadEliminationFieldInfo) -> PairNodeValueTypeFieldInfo + Copy, __arg1: *mut *mut Node, __arg2: *mut CsaLoadEliminationFieldInfo) -> PairNodeValueTypeFieldInfo = __try_key_extraction_impl_with_arg2_field_info_ref);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*mut Node, *const *mut Node, *const CsaLoadEliminationFieldInfo, CsaLoadEliminationFieldInfo, TreeNodeFieldInfo, *const *mut Node, *const CsaLoadEliminationFieldInfo, PairNodeValueTypeFieldInfo, *const *mut Node, *const CsaLoadEliminationFieldInfo>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Node, *const *mut Node, *const CsaLoadEliminationFieldInfo) -> PairNodeValueTypeFieldInfo + Copy, p3: impl Fn(*const *mut Node, *const CsaLoadEliminationFieldInfo) -> PairNodeValueTypeFieldInfo + Copy, __arg1: *const *mut Node, __arg2: *const CsaLoadEliminationFieldInfo) -> PairNodeValueTypeFieldInfo = __try_key_extraction_impl_with_arg2_field_info);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*mut Node, *mut *mut Node, *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, TreeNodeNodePersistentMapNodeFieldInfo, *mut *mut Node, *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, pair<TreeIteratorNodeNode, bool>, *mut *mut Node, *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Node, *mut *mut Node, *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeNode, bool> + Copy, p3: impl Fn(*mut *mut Node, *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeNode, bool> + Copy, __arg1: *mut *mut Node, __arg2: *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeNode, bool> = __try_key_extraction_impl_with_arg2_node_persistent_map_ref_node);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*mut Node, *const *mut Node, *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, TreeNodeNodePersistentMapNodeFieldInfo, *const *mut Node, *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, pair<TreeIteratorNodeNode, bool>, *const *mut Node, *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Node, *const *mut Node, *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeNode, bool> + Copy, p3: impl Fn(*const *mut Node, *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeNode, bool> + Copy, __arg1: *const *mut Node, __arg2: *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeNode, bool> = __try_key_extraction_impl_with_arg2_node_persistent_map_node);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*mut Node, *mut *mut Node, *mut FieldOrElementValue, FieldOrElementValue, TreeNodeFieldOrElementValue, *mut *mut Node, *mut FieldOrElementValue, PairNodeValueTypeFieldOrElementValue, *mut *mut Node, *mut FieldOrElementValue>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Node, *mut *mut Node, *mut FieldOrElementValue) -> PairNodeValueTypeFieldOrElementValue + Copy, p3: impl Fn(*mut *mut Node, *mut FieldOrElementValue) -> PairNodeValueTypeFieldOrElementValue + Copy, __arg1: *mut *mut Node, __arg2: *mut FieldOrElementValue) -> PairNodeValueTypeFieldOrElementValue = __try_key_extraction_impl_with_arg2_field_or_element_value_ref);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*mut Node, *const *mut Node, *const FieldOrElementValue, FieldOrElementValue, TreeNodeFieldOrElementValue, *const *mut Node, *const FieldOrElementValue, PairNodeValueTypeFieldOrElementValue, *const *mut Node, *const FieldOrElementValue>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Node, *const *mut Node, *const FieldOrElementValue) -> PairNodeValueTypeFieldOrElementValue + Copy, p3: impl Fn(*const *mut Node, *const FieldOrElementValue) -> PairNodeValueTypeFieldOrElementValue + Copy, __arg1: *const *mut Node, __arg2: *const FieldOrElementValue) -> PairNodeValueTypeFieldOrElementValue = __try_key_extraction_impl_with_arg2_field_or_element_value);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*mut TopLevelLiveRange, *mut *mut TopLevelLiveRange, *mut ChooseOneOfTwoPredecessorStatesDummy, ChooseOneOfTwoPredecessorStatesDummy, TreeNodeChooseOneOfTwoPredecessorStatesDummy, *mut *mut TopLevelLiveRange, *mut ChooseOneOfTwoPredecessorStatesDummy, PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy, *mut *mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut TopLevelLiveRange, *mut *mut TopLevelLiveRange, *mut ChooseOneOfTwoPredecessorStatesDummy) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy + Copy, p3: impl Fn(*mut *mut TopLevelLiveRange, *mut ChooseOneOfTwoPredecessorStatesDummy) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy + Copy, __arg1: *mut *mut TopLevelLiveRange, __arg2: *mut ChooseOneOfTwoPredecessorStatesDummy) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy = __try_key_extraction_impl_with_arg2_choose_one_of_two_predecessor_states_dummy);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*mut TopLevelLiveRange, *mut *mut TopLevelLiveRange, *mut i32, i32, TreeNodeI32TopLevelLiveRange, *mut *mut TopLevelLiveRange, *mut i32, PairTopLevelLiveRangeI32, *mut TopLevelLiveRange, i32>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut TopLevelLiveRange, *mut *mut TopLevelLiveRange, *mut i32) -> PairTopLevelLiveRangeI32 + Copy, p3: impl Fn(*mut *mut TopLevelLiveRange, *mut i32) -> PairTopLevelLiveRangeI32 + Copy, __arg1: *mut *mut TopLevelLiveRange, __arg2: *mut i32) -> PairTopLevelLiveRangeI32 = __try_key_extraction_impl_with_arg2_i32_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*mut TopLevelLiveRange, *const *mut TopLevelLiveRange, *mut i32, i32, TreeNodeI32TopLevelLiveRange, *const *mut TopLevelLiveRange, *mut i32, PairTopLevelLiveRangeI32, *const *mut TopLevelLiveRange, *mut i32>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut TopLevelLiveRange, *const *mut TopLevelLiveRange, *mut i32) -> PairTopLevelLiveRangeI32 + Copy, p3: impl Fn(*const *mut TopLevelLiveRange, *mut i32) -> PairTopLevelLiveRangeI32 + Copy, __arg1: *const *mut TopLevelLiveRange, __arg2: *mut i32) -> PairTopLevelLiveRangeI32 = __try_key_extraction_impl_with_arg2_i32_ref_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*mut TopLevelLiveRange, *mut *mut TopLevelLiveRange, *mut *mut AllocatedOperand, *mut AllocatedOperand, TreeNodeAllocatedOperand, *mut *mut TopLevelLiveRange, *mut *mut AllocatedOperand, PairTopLevelLiveRangeAllocatedOperand, *mut *mut TopLevelLiveRange, *mut *mut AllocatedOperand>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut TopLevelLiveRange, *mut *mut TopLevelLiveRange, *mut *mut AllocatedOperand) -> PairTopLevelLiveRangeAllocatedOperand + Copy, p3: impl Fn(*mut *mut TopLevelLiveRange, *mut *mut AllocatedOperand) -> PairTopLevelLiveRangeAllocatedOperand + Copy, __arg1: *mut *mut TopLevelLiveRange, __arg2: *mut *mut AllocatedOperand) -> PairTopLevelLiveRangeAllocatedOperand = __try_key_extraction_impl_with_arg2_allocated_operand);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<escape_analysis::Variable, *const escape_analysis::Variable, *const *mut Node, *mut Node, TreeNodeNodeVariable, *const escape_analysis::Variable, *const *mut Node, PairVariableValueType, *const escape_analysis::Variable, *const *mut Node>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const escape_analysis::Variable, *const escape_analysis::Variable, *const *mut Node) -> PairVariableValueType + Copy, p3: impl Fn(*const escape_analysis::Variable, *const *mut Node) -> PairVariableValueType + Copy, __arg1: *const escape_analysis::Variable, __arg2: *const *mut Node) -> PairVariableValueType = __try_key_extraction_impl_with_arg2_node);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<escape_analysis::Variable, *mut escape_analysis::Variable, *mut *mut Node, *mut Node, TreeNodeNodeVariable, *mut escape_analysis::Variable, *mut *mut Node, PairVariableValueType, *mut escape_analysis::Variable, *mut *mut Node>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const escape_analysis::Variable, *mut escape_analysis::Variable, *mut *mut Node) -> PairVariableValueType + Copy, p3: impl Fn(*mut escape_analysis::Variable, *mut *mut Node) -> PairVariableValueType + Copy, __arg1: *mut escape_analysis::Variable, __arg2: *mut *mut Node) -> PairVariableValueType = __try_key_extraction_impl_with_arg2_node_ref);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*mut InlinedAllocation, *mut *mut InlinedAllocation, *mut *mut Zone, SmallZoneVector<*mut InlinedAllocation, 2>, TreeNodeInlinedAllocation, *mut *mut InlinedAllocation, *mut *mut Zone, pair<TreeIteratorInlinedAllocation, bool>, *mut *mut InlinedAllocation, *mut Zone>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut InlinedAllocation, *mut *mut InlinedAllocation, *mut *mut Zone) -> pair<TreeIteratorInlinedAllocation, bool> + Copy, p3: impl Fn(*mut *mut InlinedAllocation, *mut *mut Zone) -> pair<TreeIteratorInlinedAllocation, bool> + Copy, __arg1: *mut *mut InlinedAllocation, __arg2: *mut *mut Zone) -> pair<TreeIteratorInlinedAllocation, bool> = __try_key_extraction_impl_with_arg2_zone);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*mut ValueNode, *mut *mut ValueNode, *mut LiveRangeAndNextUseProcessorNodeUse, LiveRangeAndNextUseProcessorNodeUse, TreeNodeNodeUse, *mut ValueNode, LiveRangeAndNextUseProcessorNodeUse, PairValueNodeValueTypeNodeUse, *mut *mut ValueNode, LiveRangeAndNextUseProcessorNodeUse>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut ValueNode, *mut *mut ValueNode, *mut LiveRangeAndNextUseProcessorNodeUse) -> PairValueNodeValueTypeNodeUse + Copy, p3: impl Fn(*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse) -> PairValueNodeValueTypeNodeUse + Copy, __arg1: *mut *mut ValueNode, __arg2: *mut LiveRangeAndNextUseProcessorNodeUse) -> PairValueNodeValueTypeNodeUse = __try_key_extraction_impl_with_arg2_node_use);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<*mut ValueNode, *const *mut ValueNode, *mut Range, Range, TreeNodeRange, *const *mut ValueNode, *mut Range, PairValueNodeValueTypeRange, *const *mut ValueNode, *mut Range>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut ValueNode, *const *mut ValueNode, *mut Range) -> PairValueNodeValueTypeRange + Copy, p3: impl Fn(*const *mut ValueNode, *mut Range) -> PairValueNodeValueTypeRange + Copy, __arg1: *const *mut ValueNode, __arg2: *mut Range) -> PairValueNodeValueTypeRange = __try_key_extraction_impl_with_arg2_range);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<NativeModuleCacheKey, *const NativeModuleCacheKey, *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>, optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>, __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>, *const NativeModuleCacheKey, *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>, PairNativeModuleCacheKeyValueType, *const NativeModuleCacheKey, optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const NativeModuleCacheKey, *const NativeModuleCacheKey, *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>) -> PairNativeModuleCacheKeyValueType + Copy, p3: impl Fn(*const NativeModuleCacheKey, *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>) -> PairNativeModuleCacheKeyValueType + Copy, __arg1: *const NativeModuleCacheKey, __arg2: *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>) -> PairNativeModuleCacheKeyValueType = __try_key_extraction_impl_with_arg2_native_module);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<NativeModuleCacheKey, *mut NativeModuleCacheKey, *const nullopt_t, optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>, __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>, *mut NativeModuleCacheKey, *const nullopt_t, PairNativeModuleCacheKeyValueType, *mut NativeModuleCacheKey, *const nullopt_t>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const NativeModuleCacheKey, *mut NativeModuleCacheKey, *const nullopt_t) -> PairNativeModuleCacheKeyValueType + Copy, p3: impl Fn(*mut NativeModuleCacheKey, *const nullopt_t) -> PairNativeModuleCacheKeyValueType + Copy, __arg1: *mut NativeModuleCacheKey, __arg2: *const nullopt_t) -> PairNativeModuleCacheKeyValueType = __try_key_extraction_impl_with_arg2_nullopt_t);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithArg1<String16, *const String16, *mut unique_ptr<Location, default_delete<Location>>, unique_ptr<Location, default_delete<Location>>, __tree_node<ValueTypeLocation, PairString16ConstLocation>, *const String16, *mut unique_ptr<Location, default_delete<Location>>, PairString16ValueTypeLocation, *const String16, unique_ptr<Location, default_delete<Location>>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const String16, *const String16, *mut unique_ptr<Location, default_delete<Location>>) -> PairString16ValueTypeLocation + Copy, p3: impl Fn(*const String16, *mut unique_ptr<Location, default_delete<Location>>) -> PairString16ValueTypeLocation + Copy, __arg1: *const String16, __arg2: *mut unique_ptr<Location, default_delete<Location>>) -> PairString16ValueTypeLocation = __try_key_extraction_impl_with_arg2_location);

pub trait CallWithKeyBasicBlock<T, _Args1, _Args2, U, V>: Sized {
    unsafe fn call(
        this: *const Self,
        __key: *const T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut _Args2,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>;
}

pub trait CallWithKeyString<T, U, V, W, X>: Sized {
    unsafe fn call(
        this: *const Self,
        __key: *const T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut U,
        __args2_3: *mut tuple_0,
    ) -> pair<V, bool>;
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_value_type<_KeyT: Copy, T: Copy>(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosure_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
    >,
    p3: TreeEmplaceUniqueClosure_3<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const _KeyT>,
    __tuple2: *mut tuple_0,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __lazy_compare_result<functional::LessVoid, _KeyT>: Less_2 + Greater_2,
    __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>:
        ConstructWithNaFn<_KeyT, allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, tuple_1<*const _KeyT>>,
{
    TreeEmplaceUniqueClosure_2::<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
    >::call_2(&raw const __with_key, get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        V,
        tuple_1<*const _KeyT>,
        tuple_0,
        W,
    >,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const _KeyT>,
        *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const _KeyT>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        V,
        tuple_1<*const _KeyT>,
        tuple_0,
        W,
    >: CallWithKeyBasicBlock<_KeyT, tuple_1<*const _KeyT>, tuple_0, T, X>,
{
    <HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        V,
        tuple_1<*const _KeyT>,
        tuple_0,
        W,
    > as CallWithKeyBasicBlock<_KeyT, tuple_1<*const _KeyT>, tuple_0, T, X>>::call(
        &raw const __with_key,
        get_mut_tuple_ref_2(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_hash_value_type_tuple_tuple<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
        tuple_0,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            pair<_KeyT, T>,
        >,
    >,
    p3: impl Fn(
        piecewise_construct_t,
        tuple_1<*const _KeyT>,
        tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const _KeyT>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>: hashing::Call<_KeyT, ()>,
    __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>: small_map::Call<pair<_KeyT, T>, _KeyT>,
    *mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>,
            piecewise_construct_t,
            tuple_1<*const _KeyT>,
            tuple_0,
            W,
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
        tuple_0,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            pair<_KeyT, T>,
        >,
    >::call::<W>(&raw const __with_key, get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_hash_value_type_move<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        tuple_1_2<*mut _KeyT>,
        tuple_0,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >,
    p3: impl Fn(
        piecewise_construct_t,
        tuple_1_2<*mut _KeyT>,
        tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut _KeyT>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<_KeyT, ()>,
    __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>: small_map::Call<pair<_KeyT, T>, _KeyT>,
    *mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>,
            piecewise_construct_t,
            tuple_1_2<*mut _KeyT>,
            tuple_0,
            V,
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        tuple_1_2<*mut _KeyT>,
        tuple_0,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >::call::<V>(&raw const __with_key, get_mut_tuple_ref_3(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_ptr<T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*const T, U>,
        __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
        allocator<pair<*const T, U>>,
        tuple_1<*const *const T>,
        tuple_0,
        __hash_table<
            __hash_value_type<*const T, U>,
            __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
            __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
            pair<*const T, U>,
        >,
    >,
    p3: HashTableEmplaceUniqueClosureTupleTuple<
        __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
        tuple_1<*const *const T>,
        *const T,
        U,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *const T>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>>,
    >: rt::Destroy,
    equal_to<*const T>: small_map::Call<*const T, *const T>,
    __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>: ConstructWithHashExpression<
            tuple_1<*const *const T>,
            allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>,
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<*const T, U>,
        __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
        allocator<pair<*const T, U>>,
        tuple_1<*const *const T>,
        tuple_0,
        __hash_table<
            __hash_value_type<*const T, U>,
            __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
            __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
            pair<*const T, U>,
        >,
    >::call_tuple_ptr(&raw const __with_key, get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_hash_value_type_tuple_tuple_3<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
        tuple_0,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const _KeyT>,
        *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const _KeyT>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<_KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
    *mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>,
            piecewise_construct_t,
            tuple_1<*const _KeyT>,
            tuple_0,
            (),
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
        tuple_0,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >::call_tuple_2(&raw const __with_key, get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_hash_value_type_tuple<
    _KeyT: Copy,
    _Tuple2: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        tuple_1_2<*mut _KeyT>,
        _Tuple2,
        X,
    >,
    p3: impl Fn(Y, Z, T2) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut _KeyT>,
    __tuple2: *mut _Tuple2,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        tuple_1_2<*mut _KeyT>,
        _Tuple2,
        X,
    >: CallWithKeyBasicBlock<_KeyT, tuple_1_2<*mut _KeyT>, _Tuple2, T, T2_2>,
{
    <HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        tuple_1_2<*mut _KeyT>,
        _Tuple2,
        X,
    > as CallWithKeyBasicBlock<_KeyT, tuple_1_2<*mut _KeyT>, _Tuple2, T, T2_2>>::call(
        &raw const __with_key,
        get_mut_tuple_ref_3(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_pair_string<
    _WithKey: Copy,
    _WithoutKey: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
>(
    p1: __priority_tag_1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut string>,
    __tuple2: *mut tuple_0,
) -> pair<T, bool>
where
    _WithKey: CallWithKeyString<string, tuple_1_2<*mut string>, T, U, V>,
{
    <_WithKey as CallWithKeyString<string, tuple_1_2<*mut string>, T, U, V>>::call(
        &raw const __with_key,
        get_mut_tuple_ref_3(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_hash_value_type_move_2<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        tuple_1_2<*mut _KeyT>,
        tuple_0,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut _KeyT>,
        *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut _KeyT>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<*const _KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<*const _KeyT, *const _KeyT>,
    __hash_table<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        pair<_KeyT, T>,
    >: ConstructNodeHashPiecewiseConstructT<tuple_1_2<*mut _KeyT>, tuple_0, _KeyT, T, V>,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        tuple_1_2<*mut _KeyT>,
        tuple_0,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >::call_tuple::<V>(&raw const __with_key, get_mut_tuple_ref_3(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_hash_value_type_tuple_tuple_2<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
        tuple_0,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const _KeyT>,
        *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const _KeyT>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<*const _KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<*const _KeyT, *const _KeyT>,
    __hash_table<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        pair<_KeyT, T>,
    >: ConstructNodeHashPiecewiseConstructT<tuple_1<*const _KeyT>, tuple_0, _KeyT, T, V>,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
        tuple_0,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >::call_tuple::<V>(&raw const __with_key, get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_pair<
    _KeyT: Copy,
    _WithKey: Copy,
    _WithoutKey: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
>(
    p1: __priority_tag_1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const _KeyT>,
    __tuple2: *mut tuple_0,
) -> pair<T, bool>
where
    _WithKey: CallWithKeyString<_KeyT, tuple_1<*const _KeyT>, T, U, V>,
{
    <_WithKey as CallWithKeyString<_KeyT, tuple_1<*const _KeyT>, T, U, V>>::call(
        &raw const __with_key,
        get_mut_tuple_ref_2(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string_emplace_unique_closure<T: Copy>(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosure_2<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        tuple_1<*const string>,
    >,
    p3: TreeEmplaceUniqueClosure_3<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        tuple_1<*const string>,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const string>,
    __tuple2: *mut tuple_0,
) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
    >: rt::Destroy,
    __tree_node<__value_type<string, T>, pair<string, T>>: ConstructWithNaFn<
            string,
            allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
            tuple_1<*const string>,
        >,
{
    TreeEmplaceUniqueClosure_2::<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        tuple_1<*const string>,
    >::call_string(&raw const __with_key, get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string_piecewise_construct_t(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeSyncPointState
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeSyncPointState
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeSyncPointState {
    __with_key(get_mut_tuple_ref_3(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_js_dispatch_handle<_Tuple2: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<JSDispatchHandle, u32>,
        UnorderedMapHasherU32JSDispatchHandle,
        UnorderedMapEqualU32JSDispatchHandle,
        allocator<pair<JSDispatchHandle, u32>>,
        tuple_1<*const JSDispatchHandle>,
        _Tuple2,
        HashTableU32JSDispatchHandle,
    >,
    p3: impl Fn(
        piecewise_construct_t,
        tuple_1<*const JSDispatchHandle>,
        _Tuple2,
    ) -> pair<__hash_iterator<*mut HashNodeU32JSDispatchHandle>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const JSDispatchHandle>,
    __tuple2: *mut _Tuple2,
) -> pair<__hash_iterator<*mut HashNodeU32JSDispatchHandle>, bool>
where
    HashTableU32JSDispatchHandle:
        ConstructNodeHashPiecewiseConstructT_2<tuple_1<*const JSDispatchHandle>, _Tuple2, JSDispatchHandle, u32, ()>,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<JSDispatchHandle, u32>,
        UnorderedMapHasherU32JSDispatchHandle,
        UnorderedMapEqualU32JSDispatchHandle,
        allocator<pair<JSDispatchHandle, u32>>,
        tuple_1<*const JSDispatchHandle>,
        _Tuple2,
        HashTableU32JSDispatchHandle,
    >::call_tuple_move(&raw const __with_key, get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_capture(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut Capture,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Capture>,
        *mut tuple_1_2<*mut *mut ZoneList<i32>>,
    ) -> pair<TreeIteratorI32ZoneList, bool>
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Capture>,
        *mut tuple_1_2<*mut *mut ZoneList<i32>>,
    ) -> pair<TreeIteratorI32ZoneList, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *mut Capture>,
    __tuple2: *mut tuple_1_2<*mut *mut ZoneList<i32>>,
) -> pair<TreeIteratorI32ZoneList, bool> {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_source_id<T: Copy>(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosure_2<
        __value_type<SourceId, T>,
        __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
        allocator<pair<SourceId, T>>,
        tuple_1<*const SourceId>,
    >,
    p3: TreeEmplaceUniqueClosure_3<
        __value_type<SourceId, T>,
        __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
        allocator<pair<SourceId, T>>,
        tuple_1<*const SourceId>,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const SourceId>,
    __tuple2: *mut tuple_0,
) -> pair<
    __tree_iterator<__value_type<SourceId, T>, *mut __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>,
    bool,
>
where
    unique_ptr_2<
        __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>,
    >: rt::Destroy,
    T: lazy_instance::Construct,
{
    TreeEmplaceUniqueClosure_2::<
        __value_type<SourceId, T>,
        __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
        allocator<pair<SourceId, T>>,
        tuple_1<*const SourceId>,
    >::call(&raw const __with_key, get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

impl<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    TryKeyExtractionImplEmplaceUniqueClosureClosureWithPc<
        _KeyT,
        T,
        U,
        equal_to<_KeyT>,
        V,
        tuple_1<*const _KeyT>,
        tuple_0,
        W,
        *const piecewise_construct_t,
        *mut tuple_1<*const _KeyT>,
        *mut tuple_0,
        pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>,
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            V,
            tuple_1<*const _KeyT>,
            tuple_0,
            W,
        >,
        X,
    > for __priority_tag_1
where
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        V,
        tuple_1<*const _KeyT>,
        tuple_0,
        W,
    >: CallWithKeyBasicBlock<_KeyT, tuple_1<*const _KeyT>, tuple_0, T, X>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            V,
            tuple_1<*const _KeyT>,
            tuple_0,
            W,
        >,
        p3: impl Fn(
            *const piecewise_construct_t,
            *mut tuple_1<*const _KeyT>,
            *mut tuple_0,
        ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
        + Copy,
        __pc: *const piecewise_construct_t,
        __tuple1: *mut tuple_1<*const _KeyT>,
        __tuple2: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool> {
        __try_key_extraction_impl_piecewise_construct_t::<_KeyT, T, U, V, W, X>(
            p1, __with_key, p3, __pc, __tuple1, __tuple2,
        )
    }
}

#[cfg(feature = "v8")]
impl<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    TryKeyExtractionImplEmplaceUniqueClosureClosureWithPc<
        _KeyT,
        T,
        U,
        V,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
        tuple_0,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            pair<_KeyT, T>,
        >,
        piecewise_construct_t,
        tuple_1<*const _KeyT>,
        tuple_0,
        pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>,
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            allocator<pair<_KeyT, T>>,
            tuple_1<*const _KeyT>,
            tuple_0,
            __hash_table<
                __hash_value_type<_KeyT, T>,
                __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
                __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
                pair<_KeyT, T>,
            >,
        >,
        W,
    > for __priority_tag_1
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>: hashing::Call<_KeyT, ()>,
    __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>: small_map::Call<pair<_KeyT, T>, _KeyT>,
    *mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>,
            piecewise_construct_t,
            tuple_1<*const _KeyT>,
            tuple_0,
            W,
        >,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            allocator<pair<_KeyT, T>>,
            tuple_1<*const _KeyT>,
            tuple_0,
            __hash_table<
                __hash_value_type<_KeyT, T>,
                __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
                __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
                pair<_KeyT, T>,
            >,
        >,
        p3: impl Fn(
            piecewise_construct_t,
            tuple_1<*const _KeyT>,
            tuple_0,
        ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
        + Copy,
        __pc: *const piecewise_construct_t,
        __tuple1: *mut tuple_1<*const _KeyT>,
        __tuple2: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool> {
        __try_key_extraction_impl_piecewise_construct_t_hash_value_type_tuple_tuple::<_KeyT, T, U, V, W>(
            p1, __with_key, p3, __pc, __tuple1, __tuple2,
        )
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplEmplaceUniqueClosureWithPc<HashTableEmplaceUniqueClosureExpressionMove, HashTableEmplaceUniqueClosureExpressionMove_2, tuple_1_2<*mut *const crate::src::torque::ast::Expression>, __hash_iterator<*mut HashNodeIdentifier>, *const crate::src::torque::ast::Expression, pair<__hash_iterator<*mut HashNodeIdentifier>, bool>, (), ()>: __try_key_extraction_impl(p1: Self, __with_key: HashTableEmplaceUniqueClosureExpressionMove, p3: HashTableEmplaceUniqueClosureExpressionMove_2, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut *const crate::src::torque::ast::Expression>, __tuple2: *mut tuple_0) -> pair<__hash_iterator<*mut HashNodeIdentifier>, bool> = __try_key_extraction_impl_piecewise_construct_t_expression);
#[cfg(feature = "testing")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<*const rt::c_void, *const piecewise_construct_t, tuple_1<*const *const rt::c_void>, *mut tuple_0, MockObjectState, TreeNodeMockObjectState, *const piecewise_construct_t, *mut tuple_1<*const *const rt::c_void>, *mut tuple_0, PairVoidValueTypeMockObjectState, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *const rt::c_void, *const piecewise_construct_t, *mut tuple_1<*const *const rt::c_void>, *mut tuple_0) -> PairVoidValueTypeMockObjectState + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const *const rt::c_void>, *mut tuple_0) -> PairVoidValueTypeMockObjectState + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const *const rt::c_void>, __tuple2: *mut tuple_0) -> PairVoidValueTypeMockObjectState = __try_key_extraction_impl_closure_piecewise_construct_t_void);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<f64, *const piecewise_construct_t, tuple_1<*const f64>, *mut tuple_0, u32, TreeNodeU32F64, *const piecewise_construct_t, *mut tuple_1<*const f64>, *mut tuple_0, PairF64ValueType, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const f64, *const piecewise_construct_t, *mut tuple_1<*const f64>, *mut tuple_0) -> PairF64ValueType + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const f64>, *mut tuple_0) -> PairF64ValueType + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const f64>, __tuple2: *mut tuple_0) -> PairF64ValueType = __try_key_extraction_impl_piecewise_construct_t_f64);

impl<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy, _Tuple2: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    TryKeyExtractionImplEmplaceUniqueClosureClosureWithPc<
        _KeyT,
        T,
        U,
        V,
        W,
        tuple_1_2<*mut _KeyT>,
        _Tuple2,
        X,
        Y,
        Z,
        T2,
        pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>,
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            W,
            tuple_1_2<*mut _KeyT>,
            _Tuple2,
            X,
        >,
        T2_2,
    > for __priority_tag_1
where
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        tuple_1_2<*mut _KeyT>,
        _Tuple2,
        X,
    >: CallWithKeyBasicBlock<_KeyT, tuple_1_2<*mut _KeyT>, _Tuple2, T, T2_2>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            W,
            tuple_1_2<*mut _KeyT>,
            _Tuple2,
            X,
        >,
        p3: impl Fn(Y, Z, T2) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
        + Copy,
        __pc: *const piecewise_construct_t,
        __tuple1: *mut tuple_1_2<*mut _KeyT>,
        __tuple2: *mut _Tuple2,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool> {
        __try_key_extraction_impl_piecewise_construct_t_hash_value_type_tuple::<
            _KeyT,
            _Tuple2,
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
        >(p1, __with_key, p3, __pc, __tuple1, __tuple2)
    }
}

#[cfg(feature = "benchmarks")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, *const piecewise_construct_t, tuple_1_2<*mut i32>, *mut tuple_0, PerFamilyRunReports, TreeNodePerFamilyRunReports, *const piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_0, PairI32ValueTypePerFamilyRunReports, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_0) -> PairI32ValueTypePerFamilyRunReports + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_0) -> PairI32ValueTypePerFamilyRunReports + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut i32>, __tuple2: *mut tuple_0) -> PairI32ValueTypePerFamilyRunReports = __try_key_extraction_impl_piecewise_construct_t_i32);
#[cfg(feature = "testing")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, *const piecewise_construct_t, tuple_1_2<*mut i32>, *mut tuple_0, BasicPersistent<DevToolsSession, StrongPersistentPolicy>, TreeNodeDevToolsSession, *const piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_0, pair<TreeIteratorDevToolsSession, bool>, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_0) -> pair<TreeIteratorDevToolsSession, bool> + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_0) -> pair<TreeIteratorDevToolsSession, bool> + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut i32>, __tuple2: *mut tuple_0) -> pair<TreeIteratorDevToolsSession, bool> = __try_key_extraction_impl_closure_piecewise_construct_t_i32_move);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, piecewise_construct_t, tuple_1<*const i32>, tuple_0, StackSegment, TreeNodeStackSegment, piecewise_construct_t, tuple_1<*const i32>, tuple_0, PairI32ValueTypeStackSegment, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeStackSegment + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeStackSegment + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: tuple_0) -> PairI32ValueTypeStackSegment = __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, piecewise_construct_t, tuple_1<*const i32>, tuple_0, i32, TreeNodeI32I32ValueType, piecewise_construct_t, tuple_1<*const i32>, tuple_0, PairI32ValueTypeI32, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeI32 + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeI32 + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: tuple_0) -> PairI32ValueTypeI32 = __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, *const piecewise_construct_t, tuple_1<*const i32>, *mut tuple_0, i32, TreeNodeI32I32ValueType, *const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0, PairI32ValueTypeI32, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeI32 + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeI32 + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: *mut tuple_0) -> PairI32ValueTypeI32 = __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, *const piecewise_construct_t, tuple_1<*const i32>, *mut tuple_1_2<*mut i32>, i32, TreeNodeI32I32ValueType, *const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_1_2<*mut i32>, PairI32ValueTypeI32, tuple_1_2<*mut i32>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_1_2<*mut i32>) -> PairI32ValueTypeI32 + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_1_2<*mut i32>) -> PairI32ValueTypeI32 + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: *mut tuple_1_2<*mut i32>) -> PairI32ValueTypeI32 = __try_key_extraction_impl_piecewise_construct_t_i32_tuple_i32);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, piecewise_construct_t, tuple_1<*const i32>, *mut tuple_1_2<*mut i32>, i32, TreeNodeI32I32ValueType, piecewise_construct_t, tuple_1<*const i32>, tuple_1_2<*mut i32>, PairI32ValueTypeI32, tuple_1_2<*mut i32>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_1_2<*mut i32>) -> PairI32ValueTypeI32 + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_1_2<*mut i32>) -> PairI32ValueTypeI32 + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: *mut tuple_1_2<*mut i32>) -> PairI32ValueTypeI32 = __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_i32);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, piecewise_construct_t, tuple_1_2<*mut i32>, tuple_0, i32, TreeNodeI32I32ValueType, piecewise_construct_t, tuple_1_2<*mut i32>, tuple_0, PairI32ValueTypeI32, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1_2<*mut i32>, tuple_0) -> PairI32ValueTypeI32 + Copy, p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut i32>, tuple_0) -> PairI32ValueTypeI32 + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut i32>, __tuple2: tuple_0) -> PairI32ValueTypeI32 = __try_key_extraction_impl_piecewise_construct_t_i32_move);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, piecewise_construct_t, tuple_1_2<*mut i32>, *mut tuple_1<*const i32>, i32, TreeNodeI32I32ValueType, piecewise_construct_t, tuple_1_2<*mut i32>, tuple_1<*const i32>, PairI32ValueTypeI32, tuple_1<*const i32>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_1<*const i32>) -> PairI32ValueTypeI32 + Copy, p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut i32>, tuple_1<*const i32>) -> PairI32ValueTypeI32 + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut i32>, __tuple2: *mut tuple_1<*const i32>) -> PairI32ValueTypeI32 = __try_key_extraction_impl_closure_piecewise_construct_t_i32_move_i32);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, *const piecewise_construct_t, tuple_1<*const i32>, *mut tuple_0, string, TreeNodeStringBasicStringI32, *const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0, PairI32ValueTypeString, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeString + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeString + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: *mut tuple_0) -> PairI32ValueTypeString = __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple_2);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, *const piecewise_construct_t, tuple_1_2<*mut i32>, *mut tuple_0, string, TreeNodeStringBasicStringI32, *const piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_0, PairI32ValueTypeString, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_0) -> PairI32ValueTypeString + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_0) -> PairI32ValueTypeString + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut i32>, __tuple2: *mut tuple_0) -> PairI32ValueTypeString = __try_key_extraction_impl_closure_piecewise_construct_t_i32_move_tuple);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, *const piecewise_construct_t, tuple_1<*const i32>, *mut tuple_0, UnorderedSetI32EqualTo, TreeNodeI32UnorderedSet, *const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0, PairI32ValueTypeI32UnorderedSet, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeI32UnorderedSet + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeI32UnorderedSet + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: *mut tuple_0) -> PairI32ValueTypeI32UnorderedSet = __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_3);
#[cfg(feature = "testing")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, *const piecewise_construct_t, tuple_1<*const i32>, *mut tuple_0, VectorContextGlobal, TreeNodeContext, *const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0, PairI32ValueTypeContext, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeContext + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeContext + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: *mut tuple_0) -> PairI32ValueTypeContext = __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple);
#[cfg(feature = "testing")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, piecewise_construct_t, tuple_1<*const i32>, tuple_0, u32, TreeNodeU32I32, piecewise_construct_t, tuple_1<*const i32>, tuple_0, PairI32ValueTypeU32, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeU32 + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeU32 + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: tuple_0) -> PairI32ValueTypeU32 = __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_2);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, piecewise_construct_t, tuple_1<*const i32>, tuple_0, MoveOnlyType<i32>, TreeNodeI32MoveOnlyType, piecewise_construct_t, tuple_1<*const i32>, tuple_0, pair<TreeIteratorI32MoveOnlyType, bool>, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> pair<TreeIteratorI32MoveOnlyType, bool> + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> pair<TreeIteratorI32MoveOnlyType, bool> + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: tuple_0) -> pair<TreeIteratorI32MoveOnlyType, bool> = __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple_3);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, piecewise_construct_t, tuple_1_2<*mut i32>, tuple_0, Handle<Script>, TreeNodeScript, piecewise_construct_t, tuple_1_2<*mut i32>, tuple_0, pair<TreeIteratorScript, bool>, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1_2<*mut i32>, tuple_0) -> pair<TreeIteratorScript, bool> + Copy, p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut i32>, tuple_0) -> pair<TreeIteratorScript, bool> + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut i32>, __tuple2: tuple_0) -> pair<TreeIteratorScript, bool> = __try_key_extraction_impl_piecewise_construct_t_i32_move_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, piecewise_construct_t, tuple_1<*const i32>, tuple_0, JumpInfo, TreeNodeJumpInfo, piecewise_construct_t, tuple_1<*const i32>, tuple_0, PairI32ValueTypeJumpInfo, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeJumpInfo + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeJumpInfo + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: tuple_0) -> PairI32ValueTypeJumpInfo = __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_4);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, piecewise_construct_t, tuple_1<*const i32>, tuple_0, *mut MutablePage, TreeNodeMutablePage, piecewise_construct_t, tuple_1<*const i32>, tuple_0, PairI32ValueTypeMutablePage, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeMutablePage + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeMutablePage + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: tuple_0) -> PairI32ValueTypeMutablePage = __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple_4);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, *const piecewise_construct_t, tuple_1<*const i32>, *mut tuple_0, *mut ZoneMap<i32, *mut schedule::BasicBlock>, TreeNodeI32ZoneMap, *const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0, pair<TreeIteratorI32ZoneMap, bool>, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> pair<TreeIteratorI32ZoneMap, bool> + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> pair<TreeIteratorI32ZoneMap, bool> + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: *mut tuple_0) -> pair<TreeIteratorI32ZoneMap, bool> = __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_5);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, *const piecewise_construct_t, tuple_1<*const i32>, *mut tuple_0, *mut BytecodeGraphBuilderEnvironment, TreeNodeBytecodeGraphBuilderEnvironment, *const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0, PairI32ValueTypeBytecodeGraphBuilderEnvironment, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeBytecodeGraphBuilderEnvironment + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeBytecodeGraphBuilderEnvironment + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: *mut tuple_0) -> PairI32ValueTypeBytecodeGraphBuilderEnvironment = __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_6);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, *const piecewise_construct_t, tuple_1_2<*mut i32>, *mut tuple_0, *mut InductionVariable, TreeNodeInductionVariable, *const piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_0, PairI32ValueTypeInductionVariable, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_0) -> PairI32ValueTypeInductionVariable + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_0) -> PairI32ValueTypeInductionVariable + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut i32>, __tuple2: *mut tuple_0) -> PairI32ValueTypeInductionVariable = __try_key_extraction_impl_piecewise_construct_t_i32_move_3);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, piecewise_construct_t, tuple_1<*const i32>, tuple_0, *mut Block, TreeNodeBlock, piecewise_construct_t, tuple_1<*const i32>, tuple_0, PairI32ValueTypeBlock, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeBlock + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeBlock + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: tuple_0) -> PairI32ValueTypeBlock = __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple_5);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, *const piecewise_construct_t, tuple_1<*const i32>, *mut tuple_0, V8ConsoleMessageStoragePerContextData, TreeNodePerContextData, *const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0, PairI32ValueTypePerContextData, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, *const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypePerContextData + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypePerContextData + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: *mut tuple_0) -> PairI32ValueTypePerContextData = __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_7);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<i32, piecewise_construct_t, tuple_1<*const i32>, tuple_0, *mut V8InspectorSessionImpl, TreeNodeV8InspectorSessionImpl, piecewise_construct_t, tuple_1<*const i32>, tuple_0, PairI32ValueTypeV8InspectorSessionImpl, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeV8InspectorSessionImpl + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeV8InspectorSessionImpl + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const i32>, __tuple2: tuple_0) -> PairI32ValueTypeV8InspectorSessionImpl = __try_key_extraction_impl_piecewise_construct_t_i32_tuple_tuple_8);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<pair<i32, String16>, *const piecewise_construct_t, tuple_1_2<*mut pair<i32, String16>>, *mut tuple_1_2<*mut f64>, f64, TreeNodeF64, *const piecewise_construct_t, *mut tuple_1_2<*mut pair<i32, String16>>, *mut tuple_1_2<*mut f64>, pair<TreeIteratorF64, bool>, tuple_1_2<*mut f64>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const pair<i32, String16>, *const piecewise_construct_t, *mut tuple_1_2<*mut pair<i32, String16>>, *mut tuple_1_2<*mut f64>) -> pair<TreeIteratorF64, bool> + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut pair<i32, String16>>, *mut tuple_1_2<*mut f64>) -> pair<TreeIteratorF64, bool> + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut pair<i32, String16>>, __tuple2: *mut tuple_1_2<*mut f64>) -> pair<TreeIteratorF64, bool> = __try_key_extraction_impl_piecewise_construct_t_i32_pair_f64);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<pair<i32, String16>, *const piecewise_construct_t, tuple_1_2<*mut pair<i32, String16>>, *mut tuple_0, i32, TreeNodeI32I32Pair, *const piecewise_construct_t, *mut tuple_1_2<*mut pair<i32, String16>>, *mut tuple_0, pair<TreeIteratorI32I32, bool>, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const pair<i32, String16>, *const piecewise_construct_t, *mut tuple_1_2<*mut pair<i32, String16>>, *mut tuple_0) -> pair<TreeIteratorI32I32, bool> + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut pair<i32, String16>>, *mut tuple_0) -> pair<TreeIteratorI32I32, bool> + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut pair<i32, String16>>, __tuple2: *mut tuple_0) -> pair<TreeIteratorI32I32, bool> = __try_key_extraction_impl_piecewise_construct_t_i32_pair_tuple);
#[cfg(feature = "shell")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<pair<string, ScriptType>, *const piecewise_construct_t, tuple_1<*const pair<string, ScriptType>>, *mut tuple_0, unique_ptr<CachedData, default_delete<CachedData>>, __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>, *const piecewise_construct_t, *mut tuple_1<*const pair<string, ScriptType>>, *mut tuple_0, PairStringPairValueTypeCachedData, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const pair<string, ScriptType>, *const piecewise_construct_t, *mut tuple_1<*const pair<string, ScriptType>>, *mut tuple_0) -> PairStringPairValueTypeCachedData + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const pair<string, ScriptType>>, *mut tuple_0) -> PairStringPairValueTypeCachedData + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const pair<string, ScriptType>>, __tuple2: *mut tuple_0) -> PairStringPairValueTypeCachedData = __try_key_extraction_impl_piecewise_construct_t_string_pair);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<pair<usize, usize>, piecewise_construct_t, tuple_1<*const pair<usize, usize>>, tuple_0, u32, TreeNodeU32UsizePair, piecewise_construct_t, tuple_1<*const pair<usize, usize>>, tuple_0, pair<TreeIteratorU32, bool>, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const pair<usize, usize>, piecewise_construct_t, *mut tuple_1<*const pair<usize, usize>>, tuple_0) -> pair<TreeIteratorU32, bool> + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const pair<usize, usize>>, tuple_0) -> pair<TreeIteratorU32, bool> + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const pair<usize, usize>>, __tuple2: tuple_0) -> pair<TreeIteratorU32, bool> = __try_key_extraction_impl_piecewise_construct_t_usize_tuple);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<pair<usize, usize>, piecewise_construct_t, tuple_1_2<*mut pair<usize, usize>>, tuple_0, u32, TreeNodeU32UsizePair, piecewise_construct_t, tuple_1_2<*mut pair<usize, usize>>, tuple_0, pair<TreeIteratorU32, bool>, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const pair<usize, usize>, piecewise_construct_t, *mut tuple_1_2<*mut pair<usize, usize>>, tuple_0) -> pair<TreeIteratorU32, bool> + Copy, p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut pair<usize, usize>>, tuple_0) -> pair<TreeIteratorU32, bool> + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut pair<usize, usize>>, __tuple2: tuple_0) -> pair<TreeIteratorU32, bool> = __try_key_extraction_impl_piecewise_construct_t_usize_move);

impl<_WithKey: Copy, _WithoutKey: Copy, T: Copy, U: Copy, V: Copy>
    TryKeyExtractionImplEmplaceUniqueClosureWithPc<
        _WithKey,
        _WithoutKey,
        tuple_1_2<*mut string>,
        T,
        string,
        pair<T, bool>,
        U,
        V,
    > for __priority_tag_1
where
    _WithKey: CallWithKeyString<string, tuple_1_2<*mut string>, T, U, V>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __pc: *const piecewise_construct_t,
        __tuple1: *mut tuple_1_2<*mut string>,
        __tuple2: *mut tuple_0,
    ) -> pair<T, bool> {
        __try_key_extraction_impl_piecewise_construct_t_pair_string::<_WithKey, _WithoutKey, T, U, V>(
            p1, __with_key, p3, __pc, __tuple1, __tuple2,
        )
    }
}

impl<_WithKey: Copy, _WithoutKey: Copy, _KeyT: Copy, T: Copy, U: Copy, V: Copy>
    TryKeyExtractionImplEmplaceUniqueClosureWithPc<
        _WithKey,
        _WithoutKey,
        tuple_1<*const _KeyT>,
        T,
        _KeyT,
        pair<T, bool>,
        U,
        V,
    > for __priority_tag_1
where
    _WithKey: CallWithKeyString<_KeyT, tuple_1<*const _KeyT>, T, U, V>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __pc: *const piecewise_construct_t,
        __tuple1: *mut tuple_1<*const _KeyT>,
        __tuple2: *mut tuple_0,
    ) -> pair<T, bool> {
        __try_key_extraction_impl_piecewise_construct_t_pair::<_KeyT, _WithKey, _WithoutKey, T, U, V>(
            p1, __with_key, p3, __pc, __tuple1, __tuple2,
        )
    }
}

#[cfg(feature = "benchmarks")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1<*const string>, *mut tuple_0, CounterStat, TreeNodeCounterStat, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0, PairStringValueTypeCounterStat, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeCounterStat + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeCounterStat + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const string>, __tuple2: *mut tuple_0) -> PairStringValueTypeCounterStat = __try_key_extraction_impl_piecewise_construct_t_string);
#[cfg(feature = "benchmarks")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1<*const string>, *mut tuple_0, Counter, TreeNodeCounter, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0, PairStringValueTypeCounter, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeCounter + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeCounter + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const string>, __tuple2: *mut tuple_0) -> PairStringValueTypeCounter = __try_key_extraction_impl_piecewise_construct_t_string_2);
#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1_2<*mut string>, *mut tuple_0, Counter, TreeNodeCounter, *const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0, PairStringValueTypeCounter, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeCounter + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeCounter + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut string>, __tuple2: *mut tuple_0) -> PairStringValueTypeCounter = crate::test_::benchmarks::cpp::cppgc::copies::lib::utility::__try_key_extraction_impl);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1_2<*mut string>, *mut tuple_0, i32, TreeNodeI32String, *const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0, PairStringValueTypeI32, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeI32 + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeI32 + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut string>, __tuple2: *mut tuple_0) -> PairStringValueTypeI32 = __try_key_extraction_impl_closure_piecewise_construct_t_string_move);
#[cfg(feature = "redline")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1<*const string>, *mut tuple_0, MapUsizeString, TreeNodeStringMapUsize, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0, PairStringValueTypeStringMapUsize, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeStringMapUsize + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeStringMapUsize + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const string>, __tuple2: *mut tuple_0) -> PairStringValueTypeStringMapUsize = __try_key_extraction_impl_piecewise_construct_t_string_tuple);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1<*const string>, *mut tuple_0, pair<usize, usize>, TreeNodeUsizePairString, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0, pair<TreeIteratorUsizePairString, bool>, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> pair<TreeIteratorUsizePairString, bool> + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> pair<TreeIteratorUsizePairString, bool> + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const string>, __tuple2: *mut tuple_0) -> pair<TreeIteratorUsizePairString, bool> = crate::src::copies::lib::utility::__try_key_extraction_impl_piecewise_construct_t_string);
#[cfg(feature = "samples")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1<*const string>, *mut tuple_0, string, TreeNodeStringConst, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0, PairStringValueTypeStringBasicString, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeStringBasicString + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeStringBasicString + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const string>, __tuple2: *mut tuple_0) -> PairStringValueTypeStringBasicString = crate::samples::copies::lib::utility::__try_key_extraction_impl);
#[cfg(feature = "redline")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1_2<*mut string>, *mut tuple_0, string, TreeNodeStringConst, *const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0, PairStringValueTypeStringBasicString, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeStringBasicString + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeStringBasicString + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut string>, __tuple2: *mut tuple_0) -> PairStringValueTypeStringBasicString = __try_key_extraction_impl_piecewise_construct_t_string_move);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1<*const string>, *mut tuple_0, unique_ptr<Calendar, default_delete<Calendar>>, __tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0, PairStringValueTypeCalendar, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeCalendar + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeCalendar + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const string>, __tuple2: *mut tuple_0) -> PairStringValueTypeCalendar = crate::src::copies::lib::utility::__try_key_extraction_impl_piecewise_construct_t_string_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1<*const string>, *mut tuple_0, unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>, __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0, PairStringValueTypeDateTimePatternGenerator, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeDateTimePatternGenerator + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeDateTimePatternGenerator + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const string>, __tuple2: *mut tuple_0) -> PairStringValueTypeDateTimePatternGenerator = __try_key_extraction_impl_piecewise_construct_t_string_3);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1<*const string>, *mut tuple_0, unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>>, __tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0, PairStringValueTypeSimpleDateFormat, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeSimpleDateFormat + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeSimpleDateFormat + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const string>, __tuple2: *mut tuple_0) -> PairStringValueTypeSimpleDateFormat = __try_key_extraction_impl_piecewise_construct_t_string_4);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1_2<*mut string>, *mut tuple_0, UniquePtrI32VectorDefaultDelete, TreeNodeI32Vector, *const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0, PairStringValueTypeI32Vector, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeI32Vector + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeI32Vector + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut string>, __tuple2: *mut tuple_0) -> PairStringValueTypeI32Vector = __try_key_extraction_impl_closure_piecewise_construct_t_string_move_2);
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1_2<*mut string>, *mut tuple_0, unique_ptr<SyncPointState, default_delete<SyncPointState>>, __tree_node<ValueTypeSyncPointState, PairStringBasicStringSyncPointState>, *const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0, PairStringValueTypeSyncPointState, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeSyncPointState + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeSyncPointState + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut string>, __tuple2: *mut tuple_0) -> PairStringValueTypeSyncPointState = __try_key_extraction_impl_piecewise_construct_t_string_piecewise_construct_t);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1_2<*mut string>, *mut tuple_0, unique_ptr<GcHistogram, default_delete<GcHistogram>>, __tree_node<ValueTypeGcHistogram, PairStringBasicStringGcHistogram>, *const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0, PairStringValueTypeGcHistogram, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeGcHistogram + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeGcHistogram + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut string>, __tuple2: *mut tuple_0) -> PairStringValueTypeGcHistogram = __try_key_extraction_impl_closure_piecewise_construct_t_string_move_3);
#[cfg(feature = "redline")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1<*const string>, *mut tuple_0, vector<Hit, allocator<Hit>>, __tree_node<ValueTypeHit, PairStringBasicStringHit>, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0, PairStringValueTypeHit, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeHit + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeHit + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const string>, __tuple2: *mut tuple_0) -> PairStringValueTypeHit = __try_key_extraction_impl_piecewise_construct_t_string_tuple_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1<*const string>, *mut tuple_0, usize, TreeNodeUsizeString, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0, PairStringValueTypeUsize, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeUsize + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeUsize + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const string>, __tuple2: *mut tuple_0) -> PairStringValueTypeUsize = __try_key_extraction_impl_piecewise_construct_t_string_5);
#[cfg(feature = "shell")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1<*const string>, *mut tuple_1_2<*mut TimeTicks>, TimeTicks, TreeNodeTimeTicks, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_1_2<*mut TimeTicks>, PairStringValueTypeTimeTicks, tuple_1_2<*mut TimeTicks>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_1_2<*mut TimeTicks>) -> PairStringValueTypeTimeTicks + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_1_2<*mut TimeTicks>) -> PairStringValueTypeTimeTicks + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const string>, __tuple2: *mut tuple_1_2<*mut TimeTicks>) -> PairStringValueTypeTimeTicks = __try_key_extraction_impl_piecewise_construct_t_string_basic_string);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1<*const string>, *mut tuple_0, CapturedOperation, TreeNodeCapturedOperation, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0, PairStringValueTypeCapturedOperation, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeCapturedOperation + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeCapturedOperation + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const string>, __tuple2: *mut tuple_0) -> PairStringValueTypeCapturedOperation = __try_key_extraction_impl_closure_piecewise_construct_t_string_tuple);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string, *const piecewise_construct_t, tuple_1_2<*mut string>, *mut tuple_0, json::JsonValue, TreeNodeJsonValue, *const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0, PairStringValueTypeJsonValue, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string, *const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeJsonValue + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeJsonValue + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut string>, __tuple2: *mut tuple_0) -> PairStringValueTypeJsonValue = __try_key_extraction_impl_closure_piecewise_construct_t_string_move_4);
#[cfg(feature = "redline")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<string_view, piecewise_construct_t, tuple_1<*const string_view>, tuple_0, i32, TreeNodeI32StringView, piecewise_construct_t, tuple_1<*const string_view>, tuple_0, PairStringViewValueType, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const string_view, piecewise_construct_t, *mut tuple_1<*const string_view>, tuple_0) -> PairStringViewValueType + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const string_view>, tuple_0) -> PairStringViewValueType + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const string_view>, __tuple2: tuple_0) -> PairStringViewValueType = __try_key_extraction_impl_piecewise_construct_t_string_view);
#[cfg(feature = "testing")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<vector<u16, allocator<u16>>, *const piecewise_construct_t, tuple_1<*const vector<u16, allocator<u16>>>, *mut tuple_0, Global<Module>, __tree_node<ValueTypeModuleU16, PairU16Const>, *const piecewise_construct_t, *mut tuple_1<*const vector<u16, allocator<u16>>>, *mut tuple_0, PairU16ValueType, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const vector<u16, allocator<u16>>, *const piecewise_construct_t, *mut tuple_1<*const vector<u16, allocator<u16>>>, *mut tuple_0) -> PairU16ValueType + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const vector<u16, allocator<u16>>>, *mut tuple_0) -> PairU16ValueType + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const vector<u16, allocator<u16>>>, __tuple2: *mut tuple_0) -> PairU16ValueType = __try_key_extraction_impl_closure_piecewise_construct_t_u16_tuple);
#[cfg(feature = "testing")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<vector<u16, allocator<u16>>, *const piecewise_construct_t, tuple_1_2<*mut vector<u16, allocator<u16>>>, *mut tuple_0, Global<Module>, __tree_node<ValueTypeModuleU16, PairU16Const>, *const piecewise_construct_t, *mut tuple_1_2<*mut vector<u16, allocator<u16>>>, *mut tuple_0, PairU16ValueType, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const vector<u16, allocator<u16>>, *const piecewise_construct_t, *mut tuple_1_2<*mut vector<u16, allocator<u16>>>, *mut tuple_0) -> PairU16ValueType + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut vector<u16, allocator<u16>>>, *mut tuple_0) -> PairU16ValueType + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut vector<u16, allocator<u16>>>, __tuple2: *mut tuple_0) -> PairU16ValueType = __try_key_extraction_impl_closure_piecewise_construct_t_u16_move);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<u32, *const piecewise_construct_t, tuple_1_2<*mut u32>, *mut tuple_0, bool, TreeNodeBoolU32, *const piecewise_construct_t, *mut tuple_1_2<*mut u32>, *mut tuple_0, PairU32ValueTypeBool, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *const piecewise_construct_t, *mut tuple_1_2<*mut u32>, *mut tuple_0) -> PairU32ValueTypeBool + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut u32>, *mut tuple_0) -> PairU32ValueTypeBool + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut u32>, __tuple2: *mut tuple_0) -> PairU32ValueTypeBool = __try_key_extraction_impl_piecewise_construct_t_u32_move);
#[cfg(feature = "mksnapshot")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<u32, *const piecewise_construct_t, tuple_1<*const u32>, *mut tuple_0, list<RootIndex, allocator<RootIndex>>, __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>, *const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0, PairU32ValueTypeRootIndex, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0) -> PairU32ValueTypeRootIndex + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0) -> PairU32ValueTypeRootIndex + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const u32>, __tuple2: *mut tuple_0) -> PairU32ValueTypeRootIndex = crate::src::snapshot::copies::lib::utility::__try_key_extraction_impl_piecewise_construct_t);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<u32, *const piecewise_construct_t, tuple_1<*const u32>, *mut tuple_0, string, TreeNodeStringBasicStringU32, *const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0, PairU32ValueTypeString, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0) -> PairU32ValueTypeString + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0) -> PairU32ValueTypeString + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const u32>, __tuple2: *mut tuple_0) -> PairU32ValueTypeString = __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<u32, *const piecewise_construct_t, tuple_1<*const u32>, *mut tuple_0, VectorU32PairU8, TreeNodeU32PairU8, *const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0, PairU32ValueTypeU32PairU8, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0) -> PairU32ValueTypeU32PairU8 + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0) -> PairU32ValueTypeU32PairU8 + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const u32>, __tuple2: *mut tuple_0) -> PairU32ValueTypeU32PairU8 = __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<u32, *const piecewise_construct_t, tuple_1<*const u32>, *mut tuple_0, VectorU32PairCallTargetVector, TreeNodeU32PairCallTargetVector, *const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0, PairU32ValueTypeU32PairCallTargetVector, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0) -> PairU32ValueTypeU32PairCallTargetVector + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0) -> PairU32ValueTypeU32PairCallTargetVector + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const u32>, __tuple2: *mut tuple_0) -> PairU32ValueTypeU32PairCallTargetVector = __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple_3);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<u32, *const piecewise_construct_t, tuple_1<*const u32>, *mut tuple_1_2<*mut usize>, VectorI8UniqueArray, TreeNodeI8UniqueArray, *const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_1_2<*mut usize>, PairU32ValueTypeI8, tuple_1_2<*mut usize>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_1_2<*mut usize>) -> PairU32ValueTypeI8 + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_1_2<*mut usize>) -> PairU32ValueTypeI8 + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const u32>, __tuple2: *mut tuple_1_2<*mut usize>) -> PairU32ValueTypeI8 = __try_key_extraction_impl_piecewise_construct_t_u32_tuple_usize);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<u32, piecewise_construct_t, tuple_1<*const u32>, tuple_0, u32, TreeNodeU32U32, piecewise_construct_t, tuple_1<*const u32>, tuple_0, PairU32ValueTypeU32, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, piecewise_construct_t, *mut tuple_1<*const u32>, tuple_0) -> PairU32ValueTypeU32 + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const u32>, tuple_0) -> PairU32ValueTypeU32 + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const u32>, __tuple2: tuple_0) -> PairU32ValueTypeU32 = __try_key_extraction_impl_piecewise_construct_t_u32_tuple_tuple_4);
#[cfg(feature = "shell")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<u32, piecewise_construct_t, tuple_1_2<*mut u32>, tuple_0, u32, TreeNodeU32U32, piecewise_construct_t, tuple_1_2<*mut u32>, tuple_0, PairU32ValueTypeU32, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, piecewise_construct_t, *mut tuple_1_2<*mut u32>, tuple_0) -> PairU32ValueTypeU32 + Copy, p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut u32>, tuple_0) -> PairU32ValueTypeU32 + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut u32>, __tuple2: tuple_0) -> PairU32ValueTypeU32 = __try_key_extraction_impl_piecewise_construct_t_u32);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<u32, *const piecewise_construct_t, tuple_1_2<*mut u32>, *mut tuple_0, Vector<*mut InliningTree>, TreeNodeInliningTree, *const piecewise_construct_t, *mut tuple_1_2<*mut u32>, *mut tuple_0, pair<TreeIteratorInliningTree, bool>, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *const piecewise_construct_t, *mut tuple_1_2<*mut u32>, *mut tuple_0) -> pair<TreeIteratorInliningTree, bool> + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut u32>, *mut tuple_0) -> pair<TreeIteratorInliningTree, bool> + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut u32>, __tuple2: *mut tuple_0) -> pair<TreeIteratorInliningTree, bool> = __try_key_extraction_impl_piecewise_construct_t_u32_move_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<u32, *const piecewise_construct_t, tuple_1_2<*mut u32>, *mut tuple_0, *mut NodeObservation, TreeNodeNodeObservation, *const piecewise_construct_t, *mut tuple_1_2<*mut u32>, *mut tuple_0, PairU32ValueTypeNodeObservation, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, *const piecewise_construct_t, *mut tuple_1_2<*mut u32>, *mut tuple_0) -> PairU32ValueTypeNodeObservation + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut u32>, *mut tuple_0) -> PairU32ValueTypeNodeObservation + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut u32>, __tuple2: *mut tuple_0) -> PairU32ValueTypeNodeObservation = __try_key_extraction_impl_piecewise_construct_t_u32_move_3);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<u32, piecewise_construct_t, tuple_1_2<*mut u32>, tuple_0, CompilationPriority, TreeNodeCompilationPriority, piecewise_construct_t, tuple_1_2<*mut u32>, tuple_0, PairU32ValueTypeCompilationPriority, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const u32, piecewise_construct_t, *mut tuple_1_2<*mut u32>, tuple_0) -> PairU32ValueTypeCompilationPriority + Copy, p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut u32>, tuple_0) -> PairU32ValueTypeCompilationPriority + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut u32>, __tuple2: tuple_0) -> PairU32ValueTypeCompilationPriority = __try_key_extraction_impl_closure_piecewise_construct_t_u32);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<usize, piecewise_construct_t, tuple_1<*const usize>, tuple_0, bool, TreeNodeBoolUsizeValueType, piecewise_construct_t, tuple_1<*const usize>, tuple_0, PairUsizeValueTypeBool, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, piecewise_construct_t, *mut tuple_1<*const usize>, tuple_0) -> PairUsizeValueTypeBool + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const usize>, tuple_0) -> PairUsizeValueTypeBool + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const usize>, __tuple2: tuple_0) -> PairUsizeValueTypeBool = __try_key_extraction_impl_closure_piecewise_construct_t_usize_tuple);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<usize, piecewise_construct_t, tuple_1_2<*mut usize>, tuple_0, bool, TreeNodeBoolUsizeValueType, piecewise_construct_t, tuple_1_2<*mut usize>, tuple_0, PairUsizeValueTypeBool, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, piecewise_construct_t, *mut tuple_1_2<*mut usize>, tuple_0) -> PairUsizeValueTypeBool + Copy, p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut usize>, tuple_0) -> PairUsizeValueTypeBool + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut usize>, __tuple2: tuple_0) -> PairUsizeValueTypeBool = __try_key_extraction_impl_closure_piecewise_construct_t_usize_move);
#[cfg(feature = "redline")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<usize, *const piecewise_construct_t, tuple_1<*const usize>, *mut tuple_0, SignatureInfo, TreeNodeSignatureInfo, *const piecewise_construct_t, *mut tuple_1<*const usize>, *mut tuple_0, PairUsizeValueTypeSignatureInfo, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *const piecewise_construct_t, *mut tuple_1<*const usize>, *mut tuple_0) -> PairUsizeValueTypeSignatureInfo + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const usize>, *mut tuple_0) -> PairUsizeValueTypeSignatureInfo + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const usize>, __tuple2: *mut tuple_0) -> PairUsizeValueTypeSignatureInfo = crate::experimental::redline::copies::lib::utility::__try_key_extraction_impl_piecewise_construct_t_usize_tuple);
#[cfg(feature = "redline")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<usize, *const piecewise_construct_t, tuple_1_2<*mut usize>, *mut tuple_0, vector<usize, allocator<usize>>, __tree_node<ValueTypeUsize, PairUsizeConstUsize>, *const piecewise_construct_t, *mut tuple_1_2<*mut usize>, *mut tuple_0, PairUsizeValueTypeUsizeVector, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, *const piecewise_construct_t, *mut tuple_1_2<*mut usize>, *mut tuple_0) -> PairUsizeValueTypeUsizeVector + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut usize>, *mut tuple_0) -> PairUsizeValueTypeUsizeVector + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut usize>, __tuple2: *mut tuple_0) -> PairUsizeValueTypeUsizeVector = crate::experimental::redline::copies::lib::utility::__try_key_extraction_impl_piecewise_construct_t_usize_move);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<usize, piecewise_construct_t, tuple_1<*const usize>, tuple_0, u32, TreeNodeU32UsizeValueType, piecewise_construct_t, tuple_1<*const usize>, tuple_0, PairUsizeValueTypeU32, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const usize, piecewise_construct_t, *mut tuple_1<*const usize>, tuple_0) -> PairUsizeValueTypeU32 + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const usize>, tuple_0) -> PairUsizeValueTypeU32 + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const usize>, __tuple2: tuple_0) -> PairUsizeValueTypeU32 = __try_key_extraction_impl_piecewise_construct_t_usize);
#[cfg(feature = "shell")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<*mut v8_isolate::Isolate, *const piecewise_construct_t, tuple_1<*const *mut v8_isolate::Isolate>, *mut tuple_0, pair<Global<Function>, Global<Context>>, __tree_node<ValueTypeFunction, PairIsolateConstFunction>, *const piecewise_construct_t, *mut tuple_1<*const *mut v8_isolate::Isolate>, *mut tuple_0, PairIsolateTreeIteratorFunction, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut v8_isolate::Isolate, *const piecewise_construct_t, *mut tuple_1<*const *mut v8_isolate::Isolate>, *mut tuple_0) -> PairIsolateTreeIteratorFunction + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const *mut v8_isolate::Isolate>, *mut tuple_0) -> PairIsolateTreeIteratorFunction + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const *mut v8_isolate::Isolate>, __tuple2: *mut tuple_0) -> PairIsolateTreeIteratorFunction = __try_key_extraction_impl_piecewise_construct_t_isolate);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<*mut v8_isolate::Isolate, *const piecewise_construct_t, tuple_1<*const *mut v8_isolate::Isolate>, *mut tuple_0, shared_ptr<DefaultForegroundTaskRunner>, TreeNodeDefaultForegroundTaskRunner, *const piecewise_construct_t, *mut tuple_1<*const *mut v8_isolate::Isolate>, *mut tuple_0, pair<TreeIteratorDefaultForegroundTaskRunner, bool>, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut v8_isolate::Isolate, *const piecewise_construct_t, *mut tuple_1<*const *mut v8_isolate::Isolate>, *mut tuple_0) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool> + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const *mut v8_isolate::Isolate>, *mut tuple_0) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool> + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const *mut v8_isolate::Isolate>, __tuple2: *mut tuple_0) -> pair<TreeIteratorDefaultForegroundTaskRunner, bool> = crate::src::copies::lib::utility::__try_key_extraction_impl_piecewise_construct_t_isolate);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<*mut v8_isolate::Isolate, piecewise_construct_t, tuple_1<*const *mut v8_isolate::Isolate>, tuple_0, WasmCompileControls, TreeNodeWasmCompileControls, piecewise_construct_t, tuple_1<*const *mut v8_isolate::Isolate>, tuple_0, PairIsolateTreeIteratorWasmCompileControls, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut v8_isolate::Isolate, piecewise_construct_t, *mut tuple_1<*const *mut v8_isolate::Isolate>, tuple_0) -> PairIsolateTreeIteratorWasmCompileControls + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const *mut v8_isolate::Isolate>, tuple_0) -> PairIsolateTreeIteratorWasmCompileControls + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const *mut v8_isolate::Isolate>, __tuple2: tuple_0) -> PairIsolateTreeIteratorWasmCompileControls = __try_key_extraction_impl_piecewise_construct_t_isolate_2);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<UseCounterFeature, piecewise_construct_t, tuple_1<*const UseCounterFeature>, tuple_0, i32, TreeNodeI32UseCounterFeature, piecewise_construct_t, tuple_1<*const UseCounterFeature>, tuple_0, PairUseCounterFeatureValueType, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const UseCounterFeature, piecewise_construct_t, *mut tuple_1<*const UseCounterFeature>, tuple_0) -> PairUseCounterFeatureValueType + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const UseCounterFeature>, tuple_0) -> PairUseCounterFeatureValueType + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const UseCounterFeature>, __tuple2: tuple_0) -> PairUseCounterFeatureValueType = __try_key_extraction_impl_closure_piecewise_construct_t_use_counter_feature);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<*mut Label, *const piecewise_construct_t, tuple_1<*const *mut Label>, *mut tuple_0, vector<i32, allocator<i32>>, __tree_node<ValueTypeI32Vector, PairLabelConst>, *const piecewise_construct_t, *mut tuple_1<*const *mut Label>, *mut tuple_0, PairLabelValueType, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Label, *const piecewise_construct_t, *mut tuple_1<*const *mut Label>, *mut tuple_0) -> PairLabelValueType + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const *mut Label>, *mut tuple_0) -> PairLabelValueType + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const *mut Label>, __tuple2: *mut tuple_0) -> PairLabelValueType = __try_key_extraction_impl_piecewise_construct_t_label);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<MachineRepresentation, *const piecewise_construct_t, tuple_1<*const MachineRepresentation>, *mut tuple_0, vector<AllocatedOperand, allocator<AllocatedOperand>>, __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>, *const piecewise_construct_t, *mut tuple_1<*const MachineRepresentation>, *mut tuple_0, PairMachineRepresentationValueTypeAllocatedOperand, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const MachineRepresentation, *const piecewise_construct_t, *mut tuple_1<*const MachineRepresentation>, *mut tuple_0) -> PairMachineRepresentationValueTypeAllocatedOperand + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const MachineRepresentation>, *mut tuple_0) -> PairMachineRepresentationValueTypeAllocatedOperand + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const MachineRepresentation>, __tuple2: *mut tuple_0) -> PairMachineRepresentationValueTypeAllocatedOperand = __try_key_extraction_impl_closure_piecewise_construct_t_machine_representation);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<MachineRepresentation, *const piecewise_construct_t, tuple_1<*const MachineRepresentation>, *mut tuple_0, vector<ConstantOperand, allocator<ConstantOperand>>, __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>, *const piecewise_construct_t, *mut tuple_1<*const MachineRepresentation>, *mut tuple_0, PairMachineRepresentationValueTypeConstantOperand, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const MachineRepresentation, *const piecewise_construct_t, *mut tuple_1<*const MachineRepresentation>, *mut tuple_0) -> PairMachineRepresentationValueTypeConstantOperand + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const MachineRepresentation>, *mut tuple_0) -> PairMachineRepresentationValueTypeConstantOperand + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const MachineRepresentation>, __tuple2: *mut tuple_0) -> PairMachineRepresentationValueTypeConstantOperand = __try_key_extraction_impl_closure_piecewise_construct_t_machine_representation_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<TaggedSmi, *const piecewise_construct_t, tuple_1<*const TaggedSmi>, *mut tuple_0, u32, TreeNodeU32Smi, *const piecewise_construct_t, *mut tuple_1<*const TaggedSmi>, *mut tuple_0, PairSmiValueType, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const TaggedSmi, *const piecewise_construct_t, *mut tuple_1<*const TaggedSmi>, *mut tuple_0) -> PairSmiValueType + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const TaggedSmi>, *mut tuple_0) -> PairSmiValueType + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const TaggedSmi>, __tuple2: *mut tuple_0) -> PairSmiValueType = __try_key_extraction_impl_piecewise_construct_t_smi);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<*mut schedule::BasicBlock, *const piecewise_construct_t, tuple_1<*const *mut schedule::BasicBlock>, *mut tuple_0, *mut Node, TreeNodeNodeBasicBlock, *const piecewise_construct_t, *mut tuple_1<*const *mut schedule::BasicBlock>, *mut tuple_0, PairBasicBlockValueType, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut schedule::BasicBlock, *const piecewise_construct_t, *mut tuple_1<*const *mut schedule::BasicBlock>, *mut tuple_0) -> PairBasicBlockValueType + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const *mut schedule::BasicBlock>, *mut tuple_0) -> PairBasicBlockValueType + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const *mut schedule::BasicBlock>, __tuple2: *mut tuple_0) -> PairBasicBlockValueType = __try_key_extraction_impl_piecewise_construct_t_basic_block);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<*mut CodeAssemblerVariableImpl, *const piecewise_construct_t, tuple_1<*const *mut CodeAssemblerVariableImpl>, *mut tuple_0, vector<*mut Node, allocator<*mut Node>>, __tree_node<ValueTypeNode, PairCodeAssemblerVariableImplConst>, *const piecewise_construct_t, *mut tuple_1<*const *mut CodeAssemblerVariableImpl>, *mut tuple_0, PairCodeAssemblerVariableImplValueTypeVector, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut CodeAssemblerVariableImpl, *const piecewise_construct_t, *mut tuple_1<*const *mut CodeAssemblerVariableImpl>, *mut tuple_0) -> PairCodeAssemblerVariableImplValueTypeVector + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const *mut CodeAssemblerVariableImpl>, *mut tuple_0) -> PairCodeAssemblerVariableImplValueTypeVector + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const *mut CodeAssemblerVariableImpl>, __tuple2: *mut tuple_0) -> PairCodeAssemblerVariableImplValueTypeVector = __try_key_extraction_impl_piecewise_construct_t_code_assembler_variable_impl);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<*mut CodeAssemblerVariableImpl, *const piecewise_construct_t, tuple_1<*const *mut CodeAssemblerVariableImpl>, *mut tuple_0, *mut Node, TreeNodeNodeCodeAssemblerVariableImpl, piecewise_construct_t, tuple_1<*const *mut CodeAssemblerVariableImpl>, tuple_0, PairCodeAssemblerVariableImplValueType, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut CodeAssemblerVariableImpl, *const piecewise_construct_t, *mut tuple_1<*const *mut CodeAssemblerVariableImpl>, *mut tuple_0) -> PairCodeAssemblerVariableImplValueType + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const *mut CodeAssemblerVariableImpl>, tuple_0) -> PairCodeAssemblerVariableImplValueType + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const *mut CodeAssemblerVariableImpl>, __tuple2: *mut tuple_0) -> PairCodeAssemblerVariableImplValueType = __try_key_extraction_impl_piecewise_construct_t_code_assembler_variable_impl_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<InstructionOperand, *const piecewise_construct_t, tuple_1<*const InstructionOperand>, *mut tuple_0, *mut Assessment, TreeNodeAssessment, *const piecewise_construct_t, *mut tuple_1<*const InstructionOperand>, *mut tuple_0, PairInstructionOperandValueTypeAssessment, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const InstructionOperand, *const piecewise_construct_t, *mut tuple_1<*const InstructionOperand>, *mut tuple_0) -> PairInstructionOperandValueTypeAssessment + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const InstructionOperand>, *mut tuple_0) -> PairInstructionOperandValueTypeAssessment + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const InstructionOperand>, __tuple2: *mut tuple_0) -> PairInstructionOperandValueTypeAssessment = __try_key_extraction_impl_piecewise_construct_t_instruction_operand);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<*mut Node, *const piecewise_construct_t, tuple_1<*const *mut Node>, *mut tuple_0, ZoneCompactSet<MapRef>, TreeNodeMapRefZoneCompactSet, *const piecewise_construct_t, *mut tuple_1<*const *mut Node>, *mut tuple_0, pair<TreeIteratorMapRefZoneCompactSet, bool>, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Node, *const piecewise_construct_t, *mut tuple_1<*const *mut Node>, *mut tuple_0) -> pair<TreeIteratorMapRefZoneCompactSet, bool> + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const *mut Node>, *mut tuple_0) -> pair<TreeIteratorMapRefZoneCompactSet, bool> + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const *mut Node>, __tuple2: *mut tuple_0) -> pair<TreeIteratorMapRefZoneCompactSet, bool> = __try_key_extraction_impl_piecewise_construct_t_node);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<*mut Node, *const piecewise_construct_t, tuple_1<*const *mut Node>, *mut tuple_0, LoadEliminationFieldInfo, TreeNodeFieldInfo_2, *const piecewise_construct_t, *mut tuple_1<*const *mut Node>, *mut tuple_0, PairNodeValueTypeFieldInfo_2, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut Node, *const piecewise_construct_t, *mut tuple_1<*const *mut Node>, *mut tuple_0) -> PairNodeValueTypeFieldInfo_2 + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const *mut Node>, *mut tuple_0) -> PairNodeValueTypeFieldInfo_2 + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const *mut Node>, __tuple2: *mut tuple_0) -> PairNodeValueTypeFieldInfo_2 = __try_key_extraction_impl_piecewise_construct_t_node_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<RpoNumber, *const piecewise_construct_t, tuple_1<*const RpoNumber>, *mut tuple_0, *mut BlockAssessments, TreeNodeBlockAssessments, *const piecewise_construct_t, *mut tuple_1<*const RpoNumber>, *mut tuple_0, PairRpoNumberValueTypeBlockAssessments, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const RpoNumber, *const piecewise_construct_t, *mut tuple_1<*const RpoNumber>, *mut tuple_0) -> PairRpoNumberValueTypeBlockAssessments + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const RpoNumber>, *mut tuple_0) -> PairRpoNumberValueTypeBlockAssessments + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const RpoNumber>, __tuple2: *mut tuple_0) -> PairRpoNumberValueTypeBlockAssessments = __try_key_extraction_impl_piecewise_construct_t_rpo_number_tuple);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<RpoNumber, *const piecewise_construct_t, tuple_1_2<*mut RpoNumber>, *mut tuple_0, *mut BlockAssessments, TreeNodeBlockAssessments, *const piecewise_construct_t, *mut tuple_1_2<*mut RpoNumber>, *mut tuple_0, PairRpoNumberValueTypeBlockAssessments, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const RpoNumber, *const piecewise_construct_t, *mut tuple_1_2<*mut RpoNumber>, *mut tuple_0) -> PairRpoNumberValueTypeBlockAssessments + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut RpoNumber>, *mut tuple_0) -> PairRpoNumberValueTypeBlockAssessments + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut RpoNumber>, __tuple2: *mut tuple_0) -> PairRpoNumberValueTypeBlockAssessments = __try_key_extraction_impl_piecewise_construct_t_rpo_number_move);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<RpoNumber, *const piecewise_construct_t, tuple_1<*const RpoNumber>, *mut tuple_0, *mut DelayedAssessments, TreeNodeDelayedAssessments, *const piecewise_construct_t, *mut tuple_1<*const RpoNumber>, *mut tuple_0, PairRpoNumberValueTypeDelayedAssessments, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const RpoNumber, *const piecewise_construct_t, *mut tuple_1<*const RpoNumber>, *mut tuple_0) -> PairRpoNumberValueTypeDelayedAssessments + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const RpoNumber>, *mut tuple_0) -> PairRpoNumberValueTypeDelayedAssessments + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const RpoNumber>, __tuple2: *mut tuple_0) -> PairRpoNumberValueTypeDelayedAssessments = __try_key_extraction_impl_piecewise_construct_t_rpo_number_tuple_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<*mut TopLevelLiveRange, *const piecewise_construct_t, tuple_1<*const *mut TopLevelLiveRange>, *mut tuple_1_2<*mut i32>, ComputeStateFromManyPredecessorsVote, TreeNodeComputeStateFromManyPredecessorsVote, *const piecewise_construct_t, *mut tuple_1<*const *mut TopLevelLiveRange>, *mut tuple_1_2<*mut i32>, PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote, tuple_1_2<*mut i32>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut TopLevelLiveRange, *const piecewise_construct_t, *mut tuple_1<*const *mut TopLevelLiveRange>, *mut tuple_1_2<*mut i32>) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const *mut TopLevelLiveRange>, *mut tuple_1_2<*mut i32>) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const *mut TopLevelLiveRange>, __tuple2: *mut tuple_1_2<*mut i32>) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote = __try_key_extraction_impl_piecewise_construct_t_top_level_live_range);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<InterpreterStateKey, piecewise_construct_t, tuple_1_2<*mut InterpreterStateKey>, tuple_0, InterpreterStateKey, TreeNodeInterpreterStateKey, piecewise_construct_t, tuple_1_2<*mut InterpreterStateKey>, tuple_0, PairInterpreterStateKey, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const InterpreterStateKey, piecewise_construct_t, *mut tuple_1_2<*mut InterpreterStateKey>, tuple_0) -> PairInterpreterStateKey + Copy, p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut InterpreterStateKey>, tuple_0) -> PairInterpreterStateKey + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut InterpreterStateKey>, __tuple2: tuple_0) -> PairInterpreterStateKey = __try_key_extraction_impl_closure_piecewise_construct_t_interpreter_state_key);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<OpIndex, *const piecewise_construct_t, tuple_1<*const OpIndex>, *mut tuple_0, usize, TreeNodeUsizeOpIndex, *const piecewise_construct_t, *mut tuple_1<*const OpIndex>, *mut tuple_0, PairOpIndexValueTypeUsize, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const OpIndex, *const piecewise_construct_t, *mut tuple_1<*const OpIndex>, *mut tuple_0) -> PairOpIndexValueTypeUsize + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const OpIndex>, *mut tuple_0) -> PairOpIndexValueTypeUsize + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const OpIndex>, __tuple2: *mut tuple_0) -> PairOpIndexValueTypeUsize = __try_key_extraction_impl_piecewise_construct_t_op_index);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<OpIndex, *const piecewise_construct_t, tuple_1<*const OpIndex>, *mut tuple_0, SmallMapMap<select_equal_key_equal_key<MapOpIndex>, OpIndex>, __tree_node<ValueTypeOpIndex, PairOpIndexConst>, *const piecewise_construct_t, *mut tuple_1<*const OpIndex>, *mut tuple_0, PairOpIndexValueTypeOpIndexMap, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const OpIndex, *const piecewise_construct_t, *mut tuple_1<*const OpIndex>, *mut tuple_0) -> PairOpIndexValueTypeOpIndexMap + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const OpIndex>, *mut tuple_0) -> PairOpIndexValueTypeOpIndexMap + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const OpIndex>, __tuple2: *mut tuple_0) -> PairOpIndexValueTypeOpIndexMap = __try_key_extraction_impl_piecewise_construct_t_op_index_2);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<OpIndex, piecewise_construct_t, tuple_1<*const OpIndex>, tuple_0, OpIndex, TreeNodeOpIndex, piecewise_construct_t, tuple_1<*const OpIndex>, tuple_0, PairOpIndexValueTypeOpIndex, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const OpIndex, piecewise_construct_t, *mut tuple_1<*const OpIndex>, tuple_0) -> PairOpIndexValueTypeOpIndex + Copy, p3: impl Fn(piecewise_construct_t, tuple_1<*const OpIndex>, tuple_0) -> PairOpIndexValueTypeOpIndex + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1<*const OpIndex>, __tuple2: tuple_0) -> PairOpIndexValueTypeOpIndex = __try_key_extraction_impl_piecewise_construct_t_op_index_3);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<*mut InlinedAllocation, *const piecewise_construct_t, tuple_1<*const *mut InlinedAllocation>, *mut tuple_1_2<*mut *mut Zone>, SmallZoneVector<*mut InlinedAllocation, 2>, TreeNodeInlinedAllocation, *const piecewise_construct_t, *mut tuple_1<*const *mut InlinedAllocation>, *mut tuple_1_2<*mut *mut Zone>, pair<TreeIteratorInlinedAllocation, bool>, tuple_1_2<*mut *mut Zone>>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const *mut InlinedAllocation, *const piecewise_construct_t, *mut tuple_1<*const *mut InlinedAllocation>, *mut tuple_1_2<*mut *mut Zone>) -> pair<TreeIteratorInlinedAllocation, bool> + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const *mut InlinedAllocation>, *mut tuple_1_2<*mut *mut Zone>) -> pair<TreeIteratorInlinedAllocation, bool> + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const *mut InlinedAllocation>, __tuple2: *mut tuple_1_2<*mut *mut Zone>) -> pair<TreeIteratorInlinedAllocation, bool> = __try_key_extraction_impl_piecewise_construct_t_inlined_allocation);

#[cfg(feature = "v8")]
impl
    TryKeyExtractionImplWithPc<
        *mut Capture,
        *const piecewise_construct_t,
        tuple_1<*const *mut Capture>,
        *mut tuple_1_2<*mut *mut ZoneList<i32>>,
        *mut ZoneList<i32>,
        TreeNodeI32ZoneList,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Capture>,
        *mut tuple_1_2<*mut *mut ZoneList<i32>>,
        pair<TreeIteratorI32ZoneList, bool>,
        tuple_1_2<*mut *mut ZoneList<i32>>,
    > for __priority_tag_1
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: impl Fn(
            *const *mut Capture,
            *const piecewise_construct_t,
            *mut tuple_1<*const *mut Capture>,
            *mut tuple_1_2<*mut *mut ZoneList<i32>>,
        ) -> pair<TreeIteratorI32ZoneList, bool>
        + Copy,
        p3: impl Fn(
            *const piecewise_construct_t,
            *mut tuple_1<*const *mut Capture>,
            *mut tuple_1_2<*mut *mut ZoneList<i32>>,
        ) -> pair<TreeIteratorI32ZoneList, bool>
        + Copy,
        __pc: *const piecewise_construct_t,
        __tuple1: *mut tuple_1<*const *mut Capture>,
        __tuple2: *mut tuple_1_2<*mut *mut ZoneList<i32>>,
    ) -> pair<TreeIteratorI32ZoneList, bool> {
        __try_key_extraction_impl_piecewise_construct_t_capture(p1, __with_key, p3, __pc, __tuple1, __tuple2)
    }
}

#[cfg(feature = "testing")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<WasmOpcode, *const piecewise_construct_t, tuple_1<*const u32>, *mut tuple_0, MapU32I32Allocator, TreeNodeI32Map, *const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0, PairWasmOpcode, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const WasmOpcode, *const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0) -> PairWasmOpcode + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const u32>, *mut tuple_0) -> PairWasmOpcode + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const u32>, __tuple2: *mut tuple_0) -> PairWasmOpcode = __try_key_extraction_impl_closure_piecewise_construct_t_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<ShuffleKey, piecewise_construct_t, tuple_1_2<*mut ShuffleKey>, tuple_0, array<i8, 16>, TreeNodeI8Array, piecewise_construct_t, tuple_1_2<*mut ShuffleKey>, tuple_0, pair<TreeIteratorI8, bool>, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const ShuffleKey, piecewise_construct_t, *mut tuple_1_2<*mut ShuffleKey>, tuple_0) -> pair<TreeIteratorI8, bool> + Copy, p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut ShuffleKey>, tuple_0) -> pair<TreeIteratorI8, bool> + Copy, __pc: piecewise_construct_t, __tuple1: *mut tuple_1_2<*mut ShuffleKey>, __tuple2: tuple_0) -> pair<TreeIteratorI8, bool> = __try_key_extraction_impl_closure_piecewise_construct_t_shuffle_key);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<String16, *const piecewise_construct_t, tuple_1<*const String16>, *mut tuple_0, unique_ptr<DisassemblyCollectorImpl, default_delete<DisassemblyCollectorImpl>>, __tree_node<ValueTypeDisassemblyCollectorImpl, PairString16ConstDisassemblyCollectorImpl>, *const piecewise_construct_t, *mut tuple_1<*const String16>, *mut tuple_0, PairString16ValueTypeDisassemblyCollectorImpl, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const String16, *const piecewise_construct_t, *mut tuple_1<*const String16>, *mut tuple_0) -> PairString16ValueTypeDisassemblyCollectorImpl + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const String16>, *mut tuple_0) -> PairString16ValueTypeDisassemblyCollectorImpl + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const String16>, __tuple2: *mut tuple_0) -> PairString16ValueTypeDisassemblyCollectorImpl = __try_key_extraction_impl_piecewise_construct_t_string16);
#[cfg(feature = "v8")]
rt::forward!(__priority_tag_1 as TryKeyExtractionImplWithPc<String16, *const piecewise_construct_t, tuple_1<*const String16>, *mut tuple_0, BreakpointInfo, TreeNodeBreakpointInfo, *const piecewise_construct_t, *mut tuple_1<*const String16>, *mut tuple_0, PairString16ValueTypeBreakpointInfo, tuple_0>: __try_key_extraction_impl(p1: Self, __with_key: impl Fn(*const String16, *const piecewise_construct_t, *mut tuple_1<*const String16>, *mut tuple_0) -> PairString16ValueTypeBreakpointInfo + Copy, p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const String16>, *mut tuple_0) -> PairString16ValueTypeBreakpointInfo + Copy, __pc: *const piecewise_construct_t, __tuple1: *mut tuple_1<*const String16>, __tuple2: *mut tuple_0) -> PairString16ValueTypeBreakpointInfo = __try_key_extraction_impl_piecewise_construct_t_string16_2);

pub trait TryKeyExtractionImplWithWithoutKey<T, U, V, _Ret, _Args0>: Sized {
    unsafe fn __try_key_extraction_impl(
        p1: __priority_tag_0,
        p2: impl Fn(*const string, *mut T) -> _Ret + Copy,
        __without_key: impl Fn(*mut T) -> _Ret + Copy,
        __args: *mut T,
    ) -> _Ret;
}

pub trait TryKeyExtractionImplWithWithoutKeyU32<_KeyT, T, U, V, W, X, Y, _Ret, _Args0, _Args1>: Sized {
    unsafe fn __try_key_extraction_impl(
        p1: __priority_tag_0,
        p2: impl Fn(*const _KeyT, *mut T, *mut U) -> _Ret + Copy,
        __without_key: impl Fn(*mut X, *mut Y) -> _Ret + Copy,
        __args: *mut X,
        __args_2: *mut Y,
    ) -> _Ret;
}

pub trait TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKeyWasmCode<
    T,
    U,
    V,
    W,
    X,
    _Args0,
    _Args1,
    Y,
    Z,
    _KeyT,
    _Ret,
    _WithKey,
>: Sized
{
    unsafe fn __try_key_extraction_impl(
        p1: __priority_tag_0,
        p2: _WithKey,
        __without_key: impl Fn(Y, Z) -> _Ret + Copy,
        __args: Y,
        __args_2: Z,
    ) -> _Ret;
}

pub trait TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKey<T, U, V, W, _Args0, X, _KeyT, _Ret, _WithKey>:
    Sized
{
    unsafe fn __try_key_extraction_impl(
        p1: __priority_tag_0,
        p2: _WithKey,
        __without_key: impl Fn(X) -> _Ret + Copy,
        __args: X,
    ) -> _Ret;
}

pub trait TryKeyExtractionImpl<_KeyT, T, U, V, W, _Ret, _Arg>: Sized {
    unsafe fn __try_key_extraction_impl(
        p1: __priority_tag_1,
        __with_key: impl Fn(*const _KeyT, T) -> _Ret + Copy,
        p3: impl Fn(W) -> _Ret + Copy,
        __arg: T,
    ) -> _Ret;
}

pub trait TryKeyExtractionImplString<_KeyT, _Arg, T>: Sized {
    unsafe fn __try_key_extraction_impl(
        p1: __priority_tag_1,
        __with_key: impl Fn(*const _KeyT, _Arg) + Copy,
        p3: impl Fn(T) + Copy,
        __arg: _Arg,
    );
}

pub trait TryKeyExtractionImplEmplaceUniqueClosureClosure<T, U, V, W, _Arg, X, Y, Z, T2, _KeyT, _Ret, _WithKey>:
    Sized
{
    unsafe fn __try_key_extraction_impl(
        p1: __priority_tag_1,
        __with_key: _WithKey,
        p3: impl Fn(Y) -> _Ret + Copy,
        __arg: T2,
    ) -> _Ret;
}

pub trait TryKeyExtractionImplEmplaceUniqueClosure<_WithKey, _WithoutKey, T, U, _KeyT, _Ret, _Arg, V>: Sized {
    unsafe fn __try_key_extraction_impl(p1: __priority_tag_1, __with_key: _WithKey, p3: _WithoutKey, __arg: T) -> _Ret;
}

pub trait TryKeyExtractionImplWithArg1<_KeyT, T, U, V, W, X, Y, _Ret, _Arg1, _Arg2>: Sized {
    unsafe fn __try_key_extraction_impl(
        p1: __priority_tag_1,
        __with_key: impl Fn(*const _KeyT, T, U) -> _Ret + Copy,
        p3: impl Fn(X, Y) -> _Ret + Copy,
        __arg1: T,
        __arg2: U,
    ) -> _Ret;
}

pub trait TryKeyExtractionImplEmplaceUniqueClosureClosureWithArg1<
    _KeyT,
    T,
    U,
    V,
    W,
    _Arg1,
    _Arg2,
    X,
    Y,
    Z,
    T2,
    T2_2,
    _Ret,
    _WithKey,
>: Sized
{
    unsafe fn __try_key_extraction_impl(
        p1: __priority_tag_1,
        __with_key: _WithKey,
        p3: impl Fn(Y, Z) -> _Ret + Copy,
        __arg1: T2,
        __arg2: T2_2,
    ) -> _Ret;
}

pub trait TryKeyExtractionImplEmplaceUniqueClosureWithArg1<T, _Arg1, _Arg2, U, _Ret, _WithKey, _WithoutKey, V>:
    Sized
{
    unsafe fn __try_key_extraction_impl(
        p1: __priority_tag_1,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __arg1: _Arg1,
        __arg2: U,
    ) -> _Ret;
}

pub trait TryKeyExtractionImplEmplaceUniqueClosureClosureWithPc<
    _KeyT,
    T,
    U,
    V,
    W,
    _Tuple1,
    _Tuple2,
    X,
    Y,
    Z,
    T2,
    _Ret,
    _WithKey,
    T2_2,
>: Sized
{
    unsafe fn __try_key_extraction_impl(
        p1: __priority_tag_1,
        __with_key: _WithKey,
        p3: impl Fn(Y, Z, T2) -> _Ret + Copy,
        __pc: *const piecewise_construct_t,
        __tuple1: *mut _Tuple1,
        __tuple2: *mut _Tuple2,
    ) -> _Ret;
}

pub trait TryKeyExtractionImplEmplaceUniqueClosureWithPc<_WithKey, _WithoutKey, _Tuple1, T, _KeyT, _Ret, U, V>:
    Sized
{
    unsafe fn __try_key_extraction_impl(
        p1: __priority_tag_1,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __pc: *const piecewise_construct_t,
        __tuple1: *mut _Tuple1,
        __tuple2: *mut tuple_0,
    ) -> _Ret;
}

pub trait TryKeyExtractionImplWithPc<_KeyT, T, _Tuple1, U, V, W, X, Y, Z, _Ret, _Tuple2>: Sized {
    unsafe fn __try_key_extraction_impl(
        p1: __priority_tag_1,
        __with_key: impl Fn(*const _KeyT, T, *mut _Tuple1, U) -> _Ret + Copy,
        p3: impl Fn(X, Y, Z) -> _Ret + Copy,
        __pc: T,
        __tuple1: *mut _Tuple1,
        __tuple2: U,
    ) -> _Ret;
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_closure<
    _KeyT: Copy,
    _Args0: Copy,
    _Args1: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    __with_key: impl Fn(*const _KeyT, T, U) -> pair<__tree_iterator<__value_type<_KeyT, V>, *mut W>, bool> + Copy,
    __without_key: impl Fn(X, Y) -> pair<__tree_iterator<__value_type<_KeyT, V>, *mut W>, bool> + Copy,
    __args: T,
    __args_2: U,
) -> pair<__tree_iterator<__value_type<_KeyT, V>, *mut W>, bool>
where
    __priority_tag_1: TryKeyExtractionImplWithArg1<
            _KeyT,
            T,
            U,
            V,
            W,
            X,
            Y,
            pair<__tree_iterator<__value_type<_KeyT, V>, *mut W>, bool>,
            _Args0,
            _Args1,
        >,
{
    <__priority_tag_1 as TryKeyExtractionImplWithArg1<
        _KeyT,
        T,
        U,
        V,
        W,
        X,
        Y,
        pair<__tree_iterator<__value_type<_KeyT, V>, *mut W>, bool>,
        _Args0,
        _Args1,
    >>::__try_key_extraction_impl(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_tuple_2<_KeyT: Copy, T: Copy>(
    __with_key: TreeEmplaceUniqueClosure_2<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
    >,
    __without_key: TreeEmplaceUniqueClosure_3<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
    >,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const _KeyT>,
    __args_3: *mut tuple_0,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __lazy_compare_result<functional::LessVoid, _KeyT>: Less_2 + Greater_2,
    __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>:
        ConstructWithNaFn<_KeyT, allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, tuple_1<*const _KeyT>>,
{
    __try_key_extraction_impl_piecewise_construct_t_value_type(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction<_KeyT: Copy, _Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __with_key: impl Fn(*const _KeyT, T) -> pair<__tree_iterator<U, *mut V>, bool> + Copy,
    __without_key: impl Fn(W) -> pair<__tree_iterator<U, *mut V>, bool> + Copy,
    __args: T,
) -> pair<__tree_iterator<U, *mut V>, bool>
where
    __priority_tag_1: TryKeyExtractionImpl<_KeyT, T, U, V, W, pair<__tree_iterator<U, *mut V>, bool>, _Args0>,
{
    <__priority_tag_1 as TryKeyExtractionImpl<_KeyT, T, U, V, W, pair<__tree_iterator<U, *mut V>, bool>, _Args0>>::__try_key_extraction_impl(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_3<_KeyT: Copy, _Args0: Copy, T: Copy>(
    __with_key: impl Fn(*const _KeyT, _Args0) + Copy,
    __without_key: impl Fn(T) + Copy,
    __args: _Args0,
) where
    __priority_tag_1: TryKeyExtractionImplString<_KeyT, _Args0, T>,
{
    <__priority_tag_1 as TryKeyExtractionImplString<_KeyT, _Args0, T>>::__try_key_extraction_impl(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    );
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_move<_KeyT: Copy, T: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<
        _KeyT,
        T,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        _KeyT,
        __hash_table<_KeyT, T, equal_to<_KeyT>>,
    >,
    __without_key: impl Fn(_KeyT) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool> + Copy,
    __args: *mut _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    unique_ptr_2<__hash_node<_KeyT, _KeyT>, __hash_node_destructor<allocator<__hash_node<_KeyT, _KeyT>>>>: rt::Destroy,
    T: hashing::Call<_KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
{
    __try_key_extraction_impl_hash_node_move::<_KeyT, T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_emplace_unique_closure<
    _KeyT: Copy,
    _Args0: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
>(
    __with_key: HashTableEmplaceUniqueClosure<T, U, V, W, _Args0, X>,
    __without_key: impl Fn(Y) -> pair<__hash_iterator<*mut __hash_node<T, Z>>, bool> + Copy,
    __args: T2,
) -> pair<__hash_iterator<*mut __hash_node<T, Z>>, bool>
where
    __priority_tag_1: TryKeyExtractionImplEmplaceUniqueClosureClosure<
            T,
            U,
            V,
            W,
            _Args0,
            X,
            Y,
            Z,
            T2,
            _KeyT,
            pair<__hash_iterator<*mut __hash_node<T, Z>>, bool>,
            HashTableEmplaceUniqueClosure<T, U, V, W, _Args0, X>,
        >,
{
    <__priority_tag_1 as TryKeyExtractionImplEmplaceUniqueClosureClosure<
        T,
        U,
        V,
        W,
        _Args0,
        X,
        Y,
        Z,
        T2,
        _KeyT,
        pair<__hash_iterator<*mut __hash_node<T, Z>>, bool>,
        HashTableEmplaceUniqueClosure<T, U, V, W, _Args0, X>,
    >>::__try_key_extraction_impl(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_4<_Args0: Copy, T: Copy, U: Copy, V: Copy>(
    __with_key: impl Fn(*const string, *mut T) -> pair<__tree_iterator<U, *mut __tree_node<U, V>>, bool> + Copy,
    __without_key: impl Fn(*mut T) -> pair<__tree_iterator<U, *mut __tree_node<U, V>>, bool> + Copy,
    __args: *mut T,
) -> pair<__tree_iterator<U, *mut __tree_node<U, V>>, bool>
where
    __priority_tag_0:
        TryKeyExtractionImplWithWithoutKey<T, U, V, pair<__tree_iterator<U, *mut __tree_node<U, V>>, bool>, _Args0>,
{
    <__priority_tag_0 as TryKeyExtractionImplWithWithoutKey<
        T,
        U,
        V,
        pair<__tree_iterator<U, *mut __tree_node<U, V>>, bool>,
        _Args0,
    >>::__try_key_extraction_impl(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_2<
    _KeyT: Copy,
    _Args0: Copy,
    _Args1: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>(
    __with_key: impl Fn(*const _KeyT, *mut T, *mut U) -> pair<__tree_iterator<__value_type<_KeyT, V>, *mut W>, bool> + Copy,
    __without_key: impl Fn(*mut X, *mut Y) -> pair<__tree_iterator<__value_type<_KeyT, V>, *mut W>, bool> + Copy,
    __args: *mut X,
    __args_2: *mut Y,
) -> pair<__tree_iterator<__value_type<_KeyT, V>, *mut W>, bool>
where
    __priority_tag_0: TryKeyExtractionImplWithWithoutKeyU32<
            _KeyT,
            T,
            U,
            V,
            W,
            X,
            Y,
            pair<__tree_iterator<__value_type<_KeyT, V>, *mut W>, bool>,
            _Args0,
            _Args1,
        >,
{
    <__priority_tag_0 as TryKeyExtractionImplWithWithoutKeyU32<
        _KeyT,
        T,
        U,
        V,
        W,
        X,
        Y,
        pair<__tree_iterator<__value_type<_KeyT, V>, *mut W>, bool>,
        _Args0,
        _Args1,
    >>::__try_key_extraction_impl(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args, __args_2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_pair<_KeyT: Copy, T: Copy, U: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        ZoneAllocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        HashTableZoneAllocator<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >,
    __without_key: impl Fn(
        *mut pair<_KeyT, T>,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *mut pair<_KeyT, T>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<_KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
    HashTableZoneAllocator<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        pair<_KeyT, T>,
    >: ConstructNodeHashBlock<_KeyT, T, pair<_KeyT, T>>,
{
    __try_key_extraction_impl_pair_hash_value_type::<_KeyT, T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_tuple<
    _KeyT: Copy,
    _Args1: Copy,
    _Args2: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        _Args1,
        _Args2,
        X,
    >,
    __without_key: impl Fn(
        Y,
        Z,
        T2,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut _Args1,
    __args_3: *mut _Args2,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    __priority_tag_1: TryKeyExtractionImplEmplaceUniqueClosureClosureWithPc<
            _KeyT,
            T,
            U,
            V,
            W,
            _Args1,
            _Args2,
            X,
            Y,
            Z,
            T2,
            pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>,
            HashTableEmplaceUniqueClosureTuple<
                __hash_value_type<_KeyT, T>,
                __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
                __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
                W,
                _Args1,
                _Args2,
                X,
            >,
            T2_2,
        >,
{
    <__priority_tag_1 as TryKeyExtractionImplEmplaceUniqueClosureClosureWithPc<
        _KeyT,
        T,
        U,
        V,
        W,
        _Args1,
        _Args2,
        X,
        Y,
        Z,
        T2,
        pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>,
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            W,
            _Args1,
            _Args2,
            X,
        >,
        T2_2,
    >>::__try_key_extraction_impl(
        rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2, __args_3
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_5<_KeyT: Copy, T: Copy, U: Copy, V: Copy>(
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, hash<_KeyT>, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, hash<_KeyT>>,
        ZoneAllocator<pair<_KeyT, T>>,
        *const _KeyT,
        *mut U,
        HashTableZoneAllocator<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, hash<_KeyT>, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, hash<_KeyT>>,
            pair<_KeyT, T>,
        >,
    >,
    __without_key: impl Fn(
        *const _KeyT,
        *mut V,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *const _KeyT,
    __args_2: *mut V,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, hash<_KeyT>, equal_to<_KeyT>>: hashing::Call<_KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
    *mut pair<_KeyT, T>: ConstructAt<_KeyT, V, *const _KeyT, *mut U>,
{
    __try_key_extraction_impl_with_arg2_hash_value_type_3::<_KeyT, T, U, V>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_piecewise_construct_t_move_2<_KeyT: Copy, T: Copy, U: Copy, V: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        tuple_1_2<*mut _KeyT>,
        tuple_0,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >,
    __without_key: impl Fn(
        piecewise_construct_t,
        tuple_1_2<*mut _KeyT>,
        tuple_0,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut _KeyT>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<_KeyT, ()>,
    __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>: small_map::Call<pair<_KeyT, T>, _KeyT>,
    *mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>,
            piecewise_construct_t,
            tuple_1_2<*mut _KeyT>,
            tuple_0,
            V,
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_hash_value_type_move::<_KeyT, T, U, V>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_ptr<T: Copy, U: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*const T, U>,
        __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
        allocator<pair<*const T, U>>,
        tuple_1<*const *const T>,
        tuple_0,
        __hash_table<
            __hash_value_type<*const T, U>,
            __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
            __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
            pair<*const T, U>,
        >,
    >,
    __without_key: HashTableEmplaceUniqueClosureTupleTuple<
        __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
        tuple_1<*const *const T>,
        *const T,
        U,
    >,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const *const T>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>>,
    >: rt::Destroy,
    equal_to<*const T>: small_map::Call<*const T, *const T>,
    __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>: ConstructWithHashExpression<
            tuple_1<*const *const T>,
            allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>,
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_ptr::<T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_emplace_unique_closure_move<
    _KeyT: Copy,
    _WithKey: Copy,
    _WithoutKey: Copy,
    T: Copy,
>(
    __with_key: _WithKey,
    __without_key: _WithoutKey,
    __args: *mut _KeyT,
) -> pair<T, bool>
where
    _WithKey: CallWithKey<_KeyT, *mut _KeyT, T, ()>,
{
    __try_key_extraction_impl_pair_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_emplace_unique_closure<
    _KeyT: Copy,
    _WithKey: Copy,
    _WithoutKey: Copy,
    _Args0: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
>(
    __with_key: _WithKey,
    __without_key: _WithoutKey,
    __args: T,
) -> pair<U, bool>
where
    __priority_tag_1:
        TryKeyExtractionImplEmplaceUniqueClosure<_WithKey, _WithoutKey, T, U, _KeyT, pair<U, bool>, _Args0, V>,
{
    <__priority_tag_1 as TryKeyExtractionImplEmplaceUniqueClosure<
        _WithKey,
        _WithoutKey,
        T,
        U,
        _KeyT,
        pair<U, bool>,
        _Args0,
        V,
    >>::__try_key_extraction_impl(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_tuple<
    _KeyT: Copy,
    _WithKey: Copy,
    _WithoutKey: Copy,
    _Args1: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
>(
    __with_key: _WithKey,
    __without_key: _WithoutKey,
    __args: *const piecewise_construct_t,
    __args_2: *mut _Args1,
    __args_3: *mut tuple_0,
) -> pair<T, bool>
where
    __priority_tag_1:
        TryKeyExtractionImplEmplaceUniqueClosureWithPc<_WithKey, _WithoutKey, _Args1, T, _KeyT, pair<T, bool>, U, V>,
{
    <__priority_tag_1 as TryKeyExtractionImplEmplaceUniqueClosureWithPc<
        _WithKey,
        _WithoutKey,
        _Args1,
        T,
        _KeyT,
        pair<T, bool>,
        U,
        V,
    >>::__try_key_extraction_impl(
        rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2, __args_3
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_emplace_unique_closure_move_2<_KeyT: Copy, T: Copy, U: Copy>(
    __with_key: TreeEmplaceUniqueClosure<_KeyT, T, allocator<_KeyT>, _KeyT>,
    __without_key: TreeEmplaceUniqueClosure_4<_KeyT, T, allocator<_KeyT>, _KeyT>,
    __args: *mut _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut U>, bool>
where
    unique_ptr_2<U, __tree_node_destructor<allocator<U>>>: rt::Destroy,
    __tree<_KeyT, T, allocator<_KeyT>>: FindEqual<_KeyT, (), ()>
        + ConstructNodeI32<_KeyT, unique_ptr_2<U, __tree_node_destructor<allocator<U>>>, _KeyT>,
{
    __try_key_extraction_impl_tree_iterator_move::<_KeyT, T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_emplace_unique_closure_2<_KeyT: Copy, T: Copy, U: Copy>(
    __with_key: TreeEmplaceUniqueClosure<_KeyT, T, allocator<_KeyT>, *const _KeyT>,
    __without_key: TreeEmplaceUniqueClosure_4<_KeyT, T, allocator<_KeyT>, *const _KeyT>,
    __args: *const _KeyT,
) -> pair<__tree_iterator<_KeyT, *mut U>, bool>
where
    unique_ptr_2<U, __tree_node_destructor<allocator<U>>>: rt::Destroy,
    __tree<_KeyT, T, allocator<_KeyT>>: FindEqual<_KeyT, (), ()>
        + ConstructNodeI32<_KeyT, unique_ptr_2<U, __tree_node_destructor<allocator<U>>>, *const _KeyT>,
{
    __try_key_extraction_impl_tree_iterator::<_KeyT, T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_insert_range_unique_closure<_KeyT: Copy, T: Copy>(
    __with_key: TreeInsertRangeUniqueClosure<_KeyT, T>,
    __without_key: TreeInsertRangeUniqueClosure_2<_KeyT, T>,
    __args: *const _KeyT,
) where
    TreeInsertRangeUniqueClosure<_KeyT, T>: CallWithKeyType<_KeyT>,
{
    __try_key_extraction_impl_void(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_piecewise_construct_t_tuple_tuple_2<_KeyT: Copy, T: Copy, U: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
        tuple_0,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const _KeyT>,
        *mut tuple_0,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const _KeyT>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<_KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
    *mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>,
            piecewise_construct_t,
            tuple_1<*const _KeyT>,
            tuple_0,
            (),
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_hash_value_type_tuple_tuple_3::<_KeyT, T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_2<
    _KeyT: Copy,
    _Args0: Copy,
    _Args1: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
>(
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        _Args0,
        _Args1,
        X,
    >,
    __without_key: impl Fn(
        Y,
        Z,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: T2,
    __args_2: T2_2,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    __priority_tag_1: TryKeyExtractionImplEmplaceUniqueClosureClosureWithArg1<
            _KeyT,
            T,
            U,
            V,
            W,
            _Args0,
            _Args1,
            X,
            Y,
            Z,
            T2,
            T2_2,
            pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>,
            HashTableEmplaceUniqueClosure_2<
                __hash_value_type<_KeyT, T>,
                __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
                __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
                W,
                _Args0,
                _Args1,
                X,
            >,
        >,
{
    <__priority_tag_1 as TryKeyExtractionImplEmplaceUniqueClosureClosureWithArg1<
        _KeyT,
        T,
        U,
        V,
        W,
        _Args0,
        _Args1,
        X,
        Y,
        Z,
        T2,
        T2_2,
        pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>,
        HashTableEmplaceUniqueClosure_2<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            W,
            _Args0,
            _Args1,
            X,
        >,
    >>::__try_key_extraction_impl(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_3<
    _KeyT: Copy,
    _Args0: Copy,
    _Args1: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    __with_key: HashTableEmplaceUniqueClosure_2<
        T,
        U,
        V,
        allocator<pair<W, X>>,
        _Args0,
        _Args1,
        __hash_table<T, U, V, pair<W, X>>,
    >,
    __without_key: impl Fn(Y, Z) -> pair<__hash_iterator<*mut __hash_node<T, pair<W, X>>>, bool> + Copy,
    __args: Y,
    __args_2: Z,
) -> pair<__hash_iterator<*mut __hash_node<T, pair<W, X>>>, bool>
where
    __priority_tag_0: TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKeyWasmCode<
            T,
            U,
            V,
            W,
            X,
            _Args0,
            _Args1,
            Y,
            Z,
            _KeyT,
            pair<__hash_iterator<*mut __hash_node<T, pair<W, X>>>, bool>,
            HashTableEmplaceUniqueClosure_2<
                T,
                U,
                V,
                allocator<pair<W, X>>,
                _Args0,
                _Args1,
                __hash_table<T, U, V, pair<W, X>>,
            >,
        >,
{
    <__priority_tag_0 as TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKeyWasmCode<
        T,
        U,
        V,
        W,
        X,
        _Args0,
        _Args1,
        Y,
        Z,
        _KeyT,
        pair<__hash_iterator<*mut __hash_node<T, pair<W, X>>>, bool>,
        HashTableEmplaceUniqueClosure_2<
            T,
            U,
            V,
            allocator<pair<W, X>>,
            _Args0,
            _Args1,
            __hash_table<T, U, V, pair<W, X>>,
        >,
    >>::__try_key_extraction_impl(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args, __args_2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_4<_KeyT: Copy, _Args0: Copy, _Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        allocator<pair<_KeyT, T>>,
        _Args0,
        _Args1,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            pair<_KeyT, T>,
        >,
    >,
    __without_key: impl Fn(
        _KeyT,
        W,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *mut _KeyT,
    __args_2: *mut W,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>: hashing::Call<_KeyT, ()>,
    __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>: small_map::Call<pair<_KeyT, T>, _KeyT>,
    *mut pair<_KeyT, T>: ConstructAt<_KeyT, W, _Args0, _Args1>,
{
    __try_key_extraction_impl_with_arg2_hash_value_type::<_KeyT, _Args0, _Args1, T, U, V, W>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_pair_2<_KeyT: Copy, T: Copy, U: Copy, V: Copy, const N: bool, W: Copy, X: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >,
    __without_key: impl Fn(
        *mut pair<_KeyT, T>,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *mut pair<_KeyT, T>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<_KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
    T: NewWithZone<*mut T, V, N, W, X, N>,
{
    __try_key_extraction_impl_pair_hash_value_type_2::<_KeyT, T, U, V, N, W, X>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_tuple<
    _KeyT: Copy,
    _Args1: Copy,
    _Args2: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    __with_key: impl Fn(*const _KeyT, T, *mut _Args1, U) -> pair<__tree_iterator<__value_type<_KeyT, V>, *mut W>, bool>
    + Copy,
    __without_key: impl Fn(X, Y, Z) -> pair<__tree_iterator<__value_type<_KeyT, V>, *mut W>, bool> + Copy,
    __args: T,
    __args_2: *mut _Args1,
    __args_3: U,
) -> pair<__tree_iterator<__value_type<_KeyT, V>, *mut W>, bool>
where
    __priority_tag_1: TryKeyExtractionImplWithPc<
            _KeyT,
            T,
            _Args1,
            U,
            V,
            W,
            X,
            Y,
            Z,
            pair<__tree_iterator<__value_type<_KeyT, V>, *mut W>, bool>,
            _Args2,
        >,
{
    <__priority_tag_1 as TryKeyExtractionImplWithPc<
        _KeyT,
        T,
        _Args1,
        U,
        V,
        W,
        X,
        Y,
        Z,
        pair<__tree_iterator<__value_type<_KeyT, V>, *mut W>, bool>,
        _Args2,
    >>::__try_key_extraction_impl(
        rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2, __args_3
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_unique_ptr<T: Copy, U: Copy, V: Copy, W: Copy>(
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, V, equal_to<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, equal_to<*mut T>, V>,
        allocator<pair<*mut T, unique_ptr<U, default_delete<U>>>>,
        *mut W,
        unique_ptr<U, default_delete<U>>,
        __hash_table<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, V, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, equal_to<*mut T>, V>,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
    >,
    __without_key: impl Fn(
        *mut *mut T,
        *mut unique_ptr<U, default_delete<U>>,
    ) -> pair<
        __hash_iterator<
            *mut __hash_node<
                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
            >,
        >,
        bool,
    > + Copy,
    __args: *mut *mut T,
    __args_2: *mut unique_ptr<U, default_delete<U>>,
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
    __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, V, equal_to<*mut T>>:
        hashing::Call<*mut T, ()>,
{
    __try_key_extraction_impl_with_arg2_ptr::<T, U, V, W>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_3<_KeyT: Copy, T: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<
        _KeyT,
        functional::hash<_KeyT>,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        *const _KeyT,
        __hash_table<_KeyT, functional::hash<_KeyT>, equal_to<_KeyT>>,
    >,
    __without_key: impl Fn(_KeyT) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool> + Copy,
    __args: *const _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    unique_ptr_2<__hash_node<_KeyT, _KeyT>, __hash_node_destructor<allocator<__hash_node<_KeyT, _KeyT>>>>: rt::Destroy,
    T: functional::Call<_KeyT>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
{
    __try_key_extraction_impl_hash_node::<_KeyT, T>(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_4<_KeyT: Copy, _Args0: Copy, T: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<
        _KeyT,
        functional::hash<_KeyT>,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        _Args0,
        __hash_table<_KeyT, functional::hash<_KeyT>, equal_to<_KeyT>>,
    >,
    __without_key: impl Fn(_KeyT) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool> + Copy,
    __args: *mut _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    unique_ptr_2<__hash_node<_KeyT, _KeyT>, __hash_node_destructor<allocator<__hash_node<_KeyT, _KeyT>>>>: rt::Destroy,
    T: functional::Call<_KeyT>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
{
    __try_key_extraction_impl_hash_node_2::<_KeyT, _Args0, T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_pair_3<_KeyT: Copy, T: Copy, U: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >,
    __without_key: impl Fn(
        pair<_KeyT, T>,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *mut pair<_KeyT, T>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<_KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
{
    __try_key_extraction_impl_pair_hash_value_type_3::<_KeyT, T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_pair_4<_KeyT: Copy, T: Copy, U: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >,
    __without_key: impl Fn(
        *mut pair<_KeyT, T>,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *mut pair<_KeyT, T>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<_KeyT, ()>,
    __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>: small_map::Call<pair<_KeyT, T>, _KeyT>,
    __hash_table<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        pair<_KeyT, T>,
    >: ConstructNodeHash<*mut pair<_KeyT, T>, __hash_value_type<_KeyT, T>, pair<_KeyT, T>, pair<_KeyT, T>>,
{
    __try_key_extraction_impl_pair_hash_value_type_4::<_KeyT, T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_shared_ptr<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<
        shared_ptr<T>,
        HashSharedPtr<shared_ptr<T>>,
        equal_to<shared_ptr<T>>,
        allocator<shared_ptr<T>>,
        *const shared_ptr<T>,
        __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>,
    >,
    __without_key: impl Fn(
        *const shared_ptr<T>,
    ) -> pair<__hash_iterator<*mut __hash_node<shared_ptr<T>, shared_ptr<T>>>, bool>
    + Copy,
    __args: *const shared_ptr<T>,
) -> pair<__hash_iterator<*mut __hash_node<shared_ptr<T>, shared_ptr<T>>>, bool>
where
    unique_ptr_2<
        __hash_node<shared_ptr<T>, shared_ptr<T>>,
        __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
    >: rt::Destroy,
{
    __try_key_extraction_impl_shared_ptr(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_piecewise_construct_t_tuple_tuple<_KeyT: Copy, T: Copy, U: Copy, V: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
        tuple_0,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const _KeyT>,
        *mut tuple_0,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const _KeyT>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<*const _KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<*const _KeyT, *const _KeyT>,
    __hash_table<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        pair<_KeyT, T>,
    >: ConstructNodeHashPiecewiseConstructT<tuple_1<*const _KeyT>, tuple_0, _KeyT, T, V>,
{
    __try_key_extraction_impl_piecewise_construct_t_hash_value_type_tuple_tuple_2::<_KeyT, T, U, V>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_piecewise_construct_t_move<_KeyT: Copy, T: Copy, U: Copy, V: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        tuple_1_2<*mut _KeyT>,
        tuple_0,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut _KeyT>,
        *mut tuple_0,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut _KeyT>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<*const _KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<*const _KeyT, *const _KeyT>,
    __hash_table<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        pair<_KeyT, T>,
    >: ConstructNodeHashPiecewiseConstructT<tuple_1_2<*mut _KeyT>, tuple_0, _KeyT, T, V>,
{
    __try_key_extraction_impl_piecewise_construct_t_hash_value_type_move_2::<_KeyT, T, U, V>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_string_2<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<string, T>,
        __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
        __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
        allocator<pair<string, T>>,
        *const string,
        *const T,
        __hash_table<
            __hash_value_type<string, T>,
            __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
            __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
            pair<string, T>,
        >,
    >,
    __without_key: impl Fn(
        *const string,
        *const T,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>, bool>
    + Copy,
    __args: *const string,
    __args_2: *const T,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<string, T>, pair<string, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>,
    >: rt::Destroy,
    *mut pair<string, T>: ConstructAt<*const string, *const T, *const string, *const T>,
{
    __try_key_extraction_impl_with_arg2_string_hash_value_type_string::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_2<
    _KeyT: Copy,
    _Args0: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
>(
    __with_key: HashTableEmplaceUniqueClosure<T, U, V, allocator<W>, _Args0, __hash_table<T, U, V, W>>,
    __without_key: impl Fn(X) -> pair<__hash_iterator<*mut __hash_node<T, W>>, bool> + Copy,
    __args: X,
) -> pair<__hash_iterator<*mut __hash_node<T, W>>, bool>
where
    __priority_tag_0: TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKey<
            T,
            U,
            V,
            W,
            _Args0,
            X,
            _KeyT,
            pair<__hash_iterator<*mut __hash_node<T, W>>, bool>,
            HashTableEmplaceUniqueClosure<T, U, V, allocator<W>, _Args0, __hash_table<T, U, V, W>>,
        >,
{
    <__priority_tag_0 as TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKey<
        T,
        U,
        V,
        W,
        _Args0,
        X,
        _KeyT,
        pair<__hash_iterator<*mut __hash_node<T, W>>, bool>,
        HashTableEmplaceUniqueClosure<T, U, V, allocator<W>, _Args0, __hash_table<T, U, V, W>>,
    >>::__try_key_extraction_impl(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_string<_Args0: Copy, _Args1: Copy, T: Copy>(
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<string, T>,
        __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
        __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
        allocator<pair<string, T>>,
        _Args0,
        _Args1,
        __hash_table<
            __hash_value_type<string, T>,
            __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
            __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
            pair<string, T>,
        >,
    >,
    __without_key: impl Fn(
        *mut string,
        *mut T,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>, bool>
    + Copy,
    __args: *mut string,
    __args_2: *mut T,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<string, T>, pair<string, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>,
    >: rt::Destroy,
    *mut pair<string, T>: ConstructAt<*mut string, *mut T, _Args0, _Args1>,
{
    __try_key_extraction_impl_with_arg2_string_hash_value_type::<_Args0, _Args1, T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_string<T: Copy>(
    __with_key: TreeEmplaceUniqueClosure_2<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        tuple_1<*const string>,
    >,
    __without_key: TreeEmplaceUniqueClosure_3<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        tuple_1<*const string>,
    >,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const string>,
    __args_3: *mut tuple_0,
) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
    >: rt::Destroy,
    __tree_node<__value_type<string, T>, pair<string, T>>: ConstructWithNaFn<
            string,
            allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
            tuple_1<*const string>,
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_string_emplace_unique_closure(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_5<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy, V: Copy>(
    __with_key: TreeEmplaceUniqueClosureStringPair<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        _Args0,
        _Args1,
    >,
    __without_key: TreeEmplaceUniqueClosureStringPair_2<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        _Args0,
        _Args1,
    >,
    __args: _Args0,
    __args_2: U,
) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
where
    __priority_tag_1: TryKeyExtractionImplEmplaceUniqueClosureWithArg1<
            T,
            _Args0,
            _Args1,
            U,
            pair<
                __tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>,
                bool,
            >,
            TreeEmplaceUniqueClosureStringPair<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                _Args0,
                _Args1,
            >,
            TreeEmplaceUniqueClosureStringPair_2<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                _Args0,
                _Args1,
            >,
            V,
        >,
{
    <__priority_tag_1 as TryKeyExtractionImplEmplaceUniqueClosureWithArg1<
        T,
        _Args0,
        _Args1,
        U,
        pair<
            __tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>,
            bool,
        >,
        TreeEmplaceUniqueClosureStringPair<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            _Args0,
            _Args1,
        >,
        TreeEmplaceUniqueClosureStringPair_2<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            _Args0,
            _Args1,
        >,
        V,
    >>::__try_key_extraction_impl(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_piecewise_construct_t_js_dispatch_handle<_Args2: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<JSDispatchHandle, u32>,
        UnorderedMapHasherU32JSDispatchHandle,
        UnorderedMapEqualU32JSDispatchHandle,
        allocator<pair<JSDispatchHandle, u32>>,
        tuple_1<*const JSDispatchHandle>,
        _Args2,
        HashTableU32JSDispatchHandle,
    >,
    __without_key: impl Fn(
        piecewise_construct_t,
        tuple_1<*const JSDispatchHandle>,
        _Args2,
    ) -> pair<__hash_iterator<*mut HashNodeU32JSDispatchHandle>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const JSDispatchHandle>,
    __args_3: *mut _Args2,
) -> pair<__hash_iterator<*mut HashNodeU32JSDispatchHandle>, bool>
where
    HashTableU32JSDispatchHandle:
        ConstructNodeHashPiecewiseConstructT_2<tuple_1<*const JSDispatchHandle>, _Args2, JSDispatchHandle, u32, ()>,
{
    __try_key_extraction_impl_piecewise_construct_t_js_dispatch_handle::<_Args2>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_handle<T: Copy, U: Copy, V: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<
        Handle<T>,
        U,
        V,
        ZoneAllocator<Handle<T>>,
        *const Handle<T>,
        HashTableZoneAllocator<Handle<T>, U, V, Handle<T>>,
    >,
    __without_key: impl Fn(*const Handle<T>) -> pair<__hash_iterator<*mut __hash_node<Handle<T>, Handle<T>>>, bool> + Copy,
    __args: *const Handle<T>,
) -> pair<__hash_iterator<*mut __hash_node<Handle<T>, Handle<T>>>, bool>
where
    unique_ptr_2<
        __hash_node<Handle<T>, Handle<T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<Handle<T>, Handle<T>>>>,
    >: rt::Destroy,
    U: hash_table::Call<DirectHandle<T>>,
    V: hash_table::CallWithLhs<T>,
{
    __try_key_extraction_impl_handle(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_pair_5<_KeyT: Copy, T: Copy, U: Copy, V: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        ZoneAllocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        HashTableZoneAllocator<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
            pair<_KeyT, T>,
        >,
    >,
    __without_key: impl Fn(
        *mut pair<_KeyT, T>,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *mut pair<_KeyT, T>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>: hashing::Call<*const _KeyT, ()>,
    __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>: hash_table::CallWithValue<_KeyT, T>,
{
    __try_key_extraction_impl_pair_hash_value_type_5::<_KeyT, T, U, V>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_ptr<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<
        *mut T,
        hash<*mut T>,
        equal_to<*mut T>,
        ZoneAllocator<*mut T>,
        *const *mut T,
        HashTableZoneAllocator<*mut T, hash<*mut T>, equal_to<*mut T>, *mut T>,
    >,
    __without_key: impl Fn(*const *mut T) -> pair<__hash_iterator<*mut __hash_node<*mut T, *mut T>>, bool> + Copy,
    __args: *const *mut T,
) -> pair<__hash_iterator<*mut __hash_node<*mut T, *mut T>>, bool>
where
    unique_ptr_2<__hash_node<*mut T, *mut T>, __hash_node_destructor<ZoneAllocator<__hash_node<*mut T, *mut T>>>>:
        rt::Destroy,
{
    __try_key_extraction_impl_ptr(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_emplace_unique_closure_pair<_KeyT: Copy, T: Copy, U: Copy>(
    __with_key: TreeEmplaceUniqueClosure<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
    >,
    __without_key: TreeEmplaceUniqueClosure_4<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, U>,
        allocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
    >,
    __args: *mut pair<_KeyT, T>,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __tree<__value_type<_KeyT, T>, __map_value_compare<_KeyT, pair<_KeyT, T>, U>, allocator<pair<_KeyT, T>>>:
        FindEqual<_KeyT, (), ()>
            + ConstructNodeI32<
                *mut pair<_KeyT, T>,
                unique_ptr_2<
                    __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
                >,
                pair<_KeyT, T>,
            >,
{
    __try_key_extraction_impl_pair_value_type::<_KeyT, T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_emplace_unique_closure_move_3<_KeyT: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<
        _KeyT,
        hash<_KeyT>,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        _KeyT,
        __hash_table<_KeyT, hash<_KeyT>, equal_to<_KeyT>>,
    >,
    __without_key: HashTableEmplaceUniqueClosureAllocator<_KeyT, hash<_KeyT>, equal_to<_KeyT>, _KeyT>,
    __args: *mut _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    unique_ptr_2<__hash_node<_KeyT, _KeyT>, __hash_node_destructor<allocator<__hash_node<_KeyT, _KeyT>>>>: rt::Destroy,
    hash<_KeyT>: hashing::Call<*const _KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<*const _KeyT, *const _KeyT>,
    __hash_node<_KeyT, _KeyT>: ConstructWithHash<*mut _KeyT, allocator<__hash_node<_KeyT, _KeyT>>, _KeyT>,
{
    __try_key_extraction_impl_hash_node_emplace_unique_closure::<_KeyT>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_source_id<T: Copy>(
    __with_key: TreeEmplaceUniqueClosure_2<
        __value_type<SourceId, T>,
        __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
        allocator<pair<SourceId, T>>,
        tuple_1<*const SourceId>,
    >,
    __without_key: TreeEmplaceUniqueClosure_3<
        __value_type<SourceId, T>,
        __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
        allocator<pair<SourceId, T>>,
        tuple_1<*const SourceId>,
    >,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const SourceId>,
    __args_3: *mut tuple_0,
) -> pair<
    __tree_iterator<__value_type<SourceId, T>, *mut __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>,
    bool,
>
where
    unique_ptr_2<
        __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>,
    >: rt::Destroy,
    T: lazy_instance::Construct,
{
    __try_key_extraction_impl_piecewise_construct_t_source_id(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_ref<_KeyT: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<
        _KeyT,
        hash<_KeyT>,
        equal_to<_KeyT>,
        allocator<_KeyT>,
        *mut _KeyT,
        __hash_table<_KeyT, hash<_KeyT>, equal_to<_KeyT>>,
    >,
    __without_key: impl Fn(*mut _KeyT) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool> + Copy,
    __args: *mut _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    unique_ptr_2<__hash_node<_KeyT, _KeyT>, __hash_node_destructor<allocator<__hash_node<_KeyT, _KeyT>>>>: rt::Destroy,
    _KeyT: HashValue + Eq,
{
    __try_key_extraction_impl_hash_node_ref(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

#[cfg(feature = "v8")]
impl<_KeyT: Copy, T: Copy, U: Copy> TryKeyExtractionBlock<_KeyT, T>
    for HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        ZoneAllocator<pair<_KeyT, T>>,
        pair<_KeyT, T>,
        HashTableZoneAllocator<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<_KeyT, ()>,
    equal_to<_KeyT>: small_map::Call<_KeyT, _KeyT>,
    HashTableZoneAllocator<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        pair<_KeyT, T>,
    >: ConstructNodeHashBlock<_KeyT, T, pair<_KeyT, T>>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            *mut pair<_KeyT, T>,
        )
            -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
        + Copy,
        __args: *mut pair<_KeyT, T>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool> {
        __try_key_extraction_pair::<_KeyT, T, U>(__with_key, __without_key, __args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    TryKeyExtractionPiecewiseConstructT<*const piecewise_construct_t, *mut T, *mut tuple_0, U, V, T, tuple_0, W>
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<U, V>,
        __unordered_map_hasher<U, pair<U, V>, hash<U>, equal_to<U>>,
        __unordered_map_equal<U, pair<U, V>, equal_to<U>, hash<U>>,
        ZoneAllocator<pair<U, V>>,
        T,
        tuple_0,
        HashTableZoneAllocator<
            __hash_value_type<U, V>,
            __unordered_map_hasher<U, pair<U, V>, hash<U>, equal_to<U>>,
            __unordered_map_equal<U, pair<U, V>, equal_to<U>, hash<U>>,
            pair<U, V>,
        >,
    >
where
    __priority_tag_1: TryKeyExtractionImplEmplaceUniqueClosureClosureWithPc<
            U,
            V,
            hash<U>,
            equal_to<U>,
            ZoneAllocator<pair<U, V>>,
            T,
            tuple_0,
            HashTableZoneAllocator<
                __hash_value_type<U, V>,
                __unordered_map_hasher<U, pair<U, V>, hash<U>, equal_to<U>>,
                __unordered_map_equal<U, pair<U, V>, equal_to<U>, hash<U>>,
                pair<U, V>,
            >,
            *const piecewise_construct_t,
            *mut T,
            *mut tuple_0,
            pair<__hash_iterator<*mut __hash_node<__hash_value_type<U, V>, pair<U, V>>>, bool>,
            Self,
            W,
        >,
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            *const piecewise_construct_t,
            *mut T,
            *mut tuple_0,
        )
            -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<U, V>, pair<U, V>>>, bool>
        + Copy,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<U, V>, pair<U, V>>>, bool> {
        __try_key_extraction_piecewise_construct_t_tuple::<
            U,
            T,
            tuple_0,
            V,
            hash<U>,
            equal_to<U>,
            ZoneAllocator<pair<U, V>>,
            HashTableZoneAllocator<
                __hash_value_type<U, V>,
                __unordered_map_hasher<U, pair<U, V>, hash<U>, equal_to<U>>,
                __unordered_map_equal<U, pair<U, V>, equal_to<U>, hash<U>>,
                pair<U, V>,
            >,
            *const piecewise_construct_t,
            *mut T,
            *mut tuple_0,
            W,
        >(__with_key, __without_key, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    TryKeyExtractionPiecewiseConstructT<
        piecewise_construct_t,
        tuple_1<*const T>,
        tuple_0,
        T,
        U,
        tuple_1<*const T>,
        tuple_0,
        X,
    >
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, W>,
        __unordered_map_equal<T, pair<T, U>, W, V>,
        allocator<pair<T, U>>,
        tuple_1<*const T>,
        tuple_0,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, W>,
            __unordered_map_equal<T, pair<T, U>, W, V>,
            pair<T, U>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<T, ()>,
    __unordered_map_equal<T, pair<T, U>, W, V>: small_map::Call<pair<T, U>, T>,
    *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            piecewise_construct_t,
            tuple_1<*const T>,
            tuple_0,
            X,
        >,
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            piecewise_construct_t,
            tuple_1<*const T>,
            tuple_0,
        )
            -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
        + Copy,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const T>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
        __try_key_extraction_piecewise_construct_t_tuple::<
            T,
            tuple_1<*const T>,
            tuple_0,
            U,
            V,
            W,
            allocator<pair<T, U>>,
            __hash_table<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, W>,
                __unordered_map_equal<T, pair<T, U>, W, V>,
                pair<T, U>,
            >,
            piecewise_construct_t,
            tuple_1<*const T>,
            tuple_0,
            X,
        >(__with_key, __without_key, __args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    TryKeyExtractionPiecewiseConstructT<*const piecewise_construct_t, *mut T, *mut tuple_0, U, V, T, tuple_0, W>
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<U, V>,
        __unordered_map_hasher<U, pair<U, V>, HashPtr<U>, equal_to<U>>,
        __unordered_map_equal<U, pair<U, V>, equal_to<U>, HashPtr<U>>,
        allocator<pair<U, V>>,
        T,
        tuple_0,
        __hash_table<
            __hash_value_type<U, V>,
            __unordered_map_hasher<U, pair<U, V>, HashPtr<U>, equal_to<U>>,
            __unordered_map_equal<U, pair<U, V>, equal_to<U>, HashPtr<U>>,
            pair<U, V>,
        >,
    >
where
    __priority_tag_1: TryKeyExtractionImplEmplaceUniqueClosureClosureWithPc<
            U,
            V,
            HashPtr<U>,
            equal_to<U>,
            allocator<pair<U, V>>,
            T,
            tuple_0,
            __hash_table<
                __hash_value_type<U, V>,
                __unordered_map_hasher<U, pair<U, V>, HashPtr<U>, equal_to<U>>,
                __unordered_map_equal<U, pair<U, V>, equal_to<U>, HashPtr<U>>,
                pair<U, V>,
            >,
            *const piecewise_construct_t,
            *mut T,
            *mut tuple_0,
            pair<__hash_iterator<*mut __hash_node<__hash_value_type<U, V>, pair<U, V>>>, bool>,
            Self,
            W,
        >,
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            *const piecewise_construct_t,
            *mut T,
            *mut tuple_0,
        )
            -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<U, V>, pair<U, V>>>, bool>
        + Copy,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<U, V>, pair<U, V>>>, bool> {
        __try_key_extraction_piecewise_construct_t_tuple::<
            U,
            T,
            tuple_0,
            V,
            HashPtr<U>,
            equal_to<U>,
            allocator<pair<U, V>>,
            __hash_table<
                __hash_value_type<U, V>,
                __unordered_map_hasher<U, pair<U, V>, HashPtr<U>, equal_to<U>>,
                __unordered_map_equal<U, pair<U, V>, equal_to<U>, HashPtr<U>>,
                pair<U, V>,
            >,
            *const piecewise_construct_t,
            *mut T,
            *mut tuple_0,
            W,
        >(__with_key, __without_key, __args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    TryKeyExtractionPiecewiseConstructT<*const piecewise_construct_t, *mut T, *mut U, V, W, T, U, X>
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<V, W>,
        __unordered_map_hasher<V, pair<V, W>, functional::hash<V>, equal_to<V>>,
        __unordered_map_equal<V, pair<V, W>, equal_to<V>, functional::hash<V>>,
        allocator<pair<V, W>>,
        T,
        U,
        __hash_table<
            __hash_value_type<V, W>,
            __unordered_map_hasher<V, pair<V, W>, functional::hash<V>, equal_to<V>>,
            __unordered_map_equal<V, pair<V, W>, equal_to<V>, functional::hash<V>>,
            pair<V, W>,
        >,
    >
where
    __priority_tag_1: TryKeyExtractionImplEmplaceUniqueClosureClosureWithPc<
            V,
            W,
            functional::hash<V>,
            equal_to<V>,
            allocator<pair<V, W>>,
            T,
            U,
            __hash_table<
                __hash_value_type<V, W>,
                __unordered_map_hasher<V, pair<V, W>, functional::hash<V>, equal_to<V>>,
                __unordered_map_equal<V, pair<V, W>, equal_to<V>, functional::hash<V>>,
                pair<V, W>,
            >,
            *const piecewise_construct_t,
            *mut T,
            *mut U,
            pair<__hash_iterator<*mut __hash_node<__hash_value_type<V, W>, pair<V, W>>>, bool>,
            Self,
            X,
        >,
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            *const piecewise_construct_t,
            *mut T,
            *mut U,
        )
            -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<V, W>, pair<V, W>>>, bool>
        + Copy,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut U,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<V, W>, pair<V, W>>>, bool> {
        __try_key_extraction_piecewise_construct_t_tuple::<
            V,
            T,
            U,
            W,
            functional::hash<V>,
            equal_to<V>,
            allocator<pair<V, W>>,
            __hash_table<
                __hash_value_type<V, W>,
                __unordered_map_hasher<V, pair<V, W>, functional::hash<V>, equal_to<V>>,
                __unordered_map_equal<V, pair<V, W>, equal_to<V>, functional::hash<V>>,
                pair<V, W>,
            >,
            *const piecewise_construct_t,
            *mut T,
            *mut U,
            X,
        >(__with_key, __without_key, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "redline")]
rt::forward!(HashTableEmplaceUniqueClosureStringView as TryKeyExtractionPiecewiseConstructT<*const piecewise_construct_t, *mut tuple_1_2<*mut string_view>, *mut tuple_1_2<*mut BindingInfo>, string_view, BindingInfo, tuple_1_2<*mut string_view>, tuple_1_2<*mut BindingInfo>, ()>: __try_key_extraction(__with_key: Self, __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut string_view>, *mut tuple_1_2<*mut BindingInfo>) -> pair<__hash_iterator<*mut HashNodeBindingInfo>, bool> + Copy, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut string_view>, __args_3: *mut tuple_1_2<*mut BindingInfo>) -> pair<__hash_iterator<*mut HashNodeBindingInfo>, bool> = __try_key_extraction_piecewise_construct_t_tuple::<string_view, tuple_1_2<*mut string_view>, tuple_1_2<*mut BindingInfo>, BindingInfo, HashStringView, equal_to<string_view>, allocator<pair<string_view, BindingInfo>>, HashTableBindingInfo, *const piecewise_construct_t, *mut tuple_1_2<*mut string_view>, *mut tuple_1_2<*mut BindingInfo>, ()>);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureCodeEntryAndPosition as TryKeyExtractionPiecewiseConstructT<piecewise_construct_t, tuple_1_2<*mut CodeEntryAndPosition>, tuple_0, CodeEntryAndPosition, *mut ProfileNode, tuple_1_2<*mut CodeEntryAndPosition>, tuple_0, ()>: __try_key_extraction(__with_key: Self, __without_key: impl Fn(piecewise_construct_t, tuple_1_2<*mut CodeEntryAndPosition>, tuple_0) -> pair<__hash_iterator<*mut HashNodeProfileNode>, bool> + Copy, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut CodeEntryAndPosition>, __args_3: *mut tuple_0) -> pair<__hash_iterator<*mut HashNodeProfileNode>, bool> = __try_key_extraction_piecewise_construct_t_tuple::<CodeEntryAndPosition, tuple_1_2<*mut CodeEntryAndPosition>, tuple_0, *mut ProfileNode, ProfileNodeHasher, ProfileNodeEquals, allocator<pair<CodeEntryAndPosition, *mut ProfileNode>>, HashTableProfileNode, piecewise_construct_t, tuple_1_2<*mut CodeEntryAndPosition>, tuple_0, ()>);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureMemoryChunkTuple as TryKeyExtractionPiecewiseConstructT<*const piecewise_construct_t, *mut tuple_1<*const *mut MemoryChunk>, *mut tuple_0, *mut MemoryChunk, VectorUsizePairUsize, tuple_1<*const *mut MemoryChunk>, tuple_0, ()>: __try_key_extraction(__with_key: Self, __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const *mut MemoryChunk>, *mut tuple_0) -> pair<__hash_iterator<*mut HashNodeUsizePair>, bool> + Copy, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const *mut MemoryChunk>, __args_3: *mut tuple_0) -> pair<__hash_iterator<*mut HashNodeUsizePair>, bool> = __try_key_extraction_piecewise_construct_t_tuple::<*mut MemoryChunk, tuple_1<*const *mut MemoryChunk>, tuple_0, VectorUsizePairUsize, HashMemoryChunk_2, equal_to<*mut MemoryChunk>, allocator<pair<*mut MemoryChunk, VectorUsizePairUsize>>, HashTableUsizePair, *const piecewise_construct_t, *mut tuple_1<*const *mut MemoryChunk>, *mut tuple_0, *const *mut MemoryChunk>);

#[cfg(feature = "v8")]
impl<_KeyT: Copy, T: Copy, U: Copy, V: Copy>
    TryKeyExtractionPiecewiseConstructT<
        piecewise_construct_t,
        tuple_1_2<*mut _KeyT>,
        tuple_0,
        _KeyT,
        T,
        tuple_1_2<*mut _KeyT>,
        tuple_0,
        V,
    >
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        allocator<pair<_KeyT, T>>,
        tuple_1_2<*mut _KeyT>,
        tuple_0,
        __hash_table<
            __hash_value_type<_KeyT, T>,
            __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
            __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
            pair<_KeyT, T>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>: hashing::Call<_KeyT, ()>,
    __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>: small_map::Call<pair<_KeyT, T>, _KeyT>,
    *mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>,
            piecewise_construct_t,
            tuple_1_2<*mut _KeyT>,
            tuple_0,
            V,
        >,
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            piecewise_construct_t,
            tuple_1_2<*mut _KeyT>,
            tuple_0,
        )
            -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
        + Copy,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut _KeyT>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool> {
        __try_key_extraction_piecewise_construct_t_move_2::<_KeyT, T, U, V>(
            __with_key,
            __without_key,
            __args,
            __args_2,
            __args_3,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    TryKeyExtraction<*mut pair<T, weak_ptr<U>>, __hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>, T>
    for HashTableEmplaceUniqueClosure<
        __hash_value_type<T, weak_ptr<U>>,
        __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, weak_ptr<U>>, equal_to<T>, V>,
        allocator<pair<T, weak_ptr<U>>>,
        pair<T, weak_ptr<U>>,
        __hash_table<
            __hash_value_type<T, weak_ptr<U>>,
            __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, weak_ptr<U>>, equal_to<T>, V>,
            pair<T, weak_ptr<U>>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, equal_to<T>>: hashing::Call<T, ()>,
    equal_to<T>: small_map::Call<T, T>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            *mut pair<T, weak_ptr<U>>,
        ) -> pair<
            __hash_iterator<*mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
            bool,
        > + Copy,
        __args: *mut pair<T, weak_ptr<U>>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>, bool> {
        __try_key_extraction_pair_2::<T, weak_ptr<U>, V, (), false, (), ()>(__with_key, __without_key, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(HashTableEmplaceUniqueClosureUsizeHashValueTypeString as TryKeyExtraction<*mut pair<usize, string>, __hash_value_type<usize, string>, pair<usize, string>, usize>: __try_key_extraction(__with_key: Self, __without_key: impl Fn(*mut pair<usize, string>) -> pair<__hash_iterator<*mut HashNodeStringBasicStringUsize>, bool> + Copy, __args: *mut pair<usize, string>) -> pair<__hash_iterator<*mut HashNodeStringBasicStringUsize>, bool> = __try_key_extraction_pair_2::<usize, string, functional::hash<usize>, (), false, (), ()>);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureEphemeronHashTable as TryKeyExtraction<*mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>, __hash_value_type<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>, pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>, Tagged<EphemeronHashTable>>: __try_key_extraction(__with_key: Self, __without_key: impl Fn(*mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>) -> pair<__hash_iterator<*mut HashNodeI32FlatHashSet>, bool> + Copy, __args: *mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>) -> pair<__hash_iterator<*mut HashNodeI32FlatHashSet>, bool> = __try_key_extraction_pair_2::<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator, ObjectHasher, i32, true, Hash<i32>, equal_to<i32>>);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureI32PairMove as TryKeyExtractionPiecewiseConstructTJsDispatchHandle<tuple_1_2<*mut pair<i32, i32>>, tuple_0, pair<i32, i32>, i32>: __try_key_extraction(__with_key: Self, __without_key: impl Fn(piecewise_construct_t, tuple_1_2<*mut pair<i32, i32>>, tuple_0) -> pair<__hash_iterator<*mut HashNodeI32I32Pair>, bool> + Copy, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut pair<i32, i32>>, __args_3: *mut tuple_0) -> pair<__hash_iterator<*mut HashNodeI32I32Pair>, bool> = __try_key_extraction_i32_pair_move);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureIsizePair as TryKeyExtractionPiecewiseConstructTIsize<pair<isize, i8>, Node>: __try_key_extraction(__with_key: Self, __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const pair<isize, i8>>, *mut tuple_0) -> pair<__hash_iterator<*mut HashNodeNodeIsizePair>, bool> + Copy, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const pair<isize, i8>>, __args_3: *mut tuple_0) -> pair<__hash_iterator<*mut HashNodeNodeIsizePair>, bool> = __try_key_extraction_isize);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TryKeyExtractionPiecewiseConstructT<
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
        string,
        T,
        tuple_1<*const string>,
        tuple_0,
        U,
    >
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<string, T>,
        __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
        __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
        allocator<pair<string, T>>,
        tuple_1<*const string>,
        tuple_0,
        __hash_table<
            __hash_value_type<string, T>,
            __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
            __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
            pair<string, T>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<string, T>, pair<string, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>,
    >: rt::Destroy,
    __hash_table<
        __hash_value_type<string, T>,
        __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
        __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
        pair<string, T>,
    >: ConstructNodeHashPiecewiseConstructT<tuple_1<*const string>, tuple_0, string, T, U>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            *const piecewise_construct_t,
            *mut tuple_1<*const string>,
            *mut tuple_0,
        ) -> pair<
            __hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>,
            bool,
        > + Copy,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>, bool> {
        __try_key_extraction_piecewise_construct_t_tuple_tuple::<string, T, HashBasicString, U>(
            __with_key,
            __without_key,
            __args,
            __args_2,
            __args_3,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureImportWrapperCacheKey as TryKeyExtractionPiecewiseConstructT<*const piecewise_construct_t, *mut tuple_1<*const ImportWrapperCacheKey>, *mut tuple_0, ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>, tuple_1<*const ImportWrapperCacheKey>, tuple_0, ()>: __try_key_extraction(__with_key: Self, __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const ImportWrapperCacheKey>, *mut tuple_0) -> pair<__hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>, bool> + Copy, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const ImportWrapperCacheKey>, __args_3: *mut tuple_0) -> pair<__hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey>, bool> = __try_key_extraction_piecewise_construct_t_tuple_tuple::<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>, ImportWrapperCacheKeyHash, *const ImportWrapperCacheKey>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TryKeyExtractionPiecewiseConstructT<
        *const piecewise_construct_t,
        *mut tuple_1<*const String16>,
        *mut tuple_0,
        String16,
        T,
        tuple_1<*const String16>,
        tuple_0,
        U,
    >
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<String16, T>,
        __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>,
        __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>,
        allocator<pair<String16, T>>,
        tuple_1<*const String16>,
        tuple_0,
        __hash_table<
            __hash_value_type<String16, T>,
            __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>,
            __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>,
            pair<String16, T>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<String16, T>, pair<String16, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<String16, T>, pair<String16, T>>>>,
    >: rt::Destroy,
    __hash_table<
        __hash_value_type<String16, T>,
        __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>,
        __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>,
        pair<String16, T>,
    >: ConstructNodeHashPiecewiseConstructT<tuple_1<*const String16>, tuple_0, String16, T, U>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            *const piecewise_construct_t,
            *mut tuple_1<*const String16>,
            *mut tuple_0,
        ) -> pair<
            __hash_iterator<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>,
            bool,
        > + Copy,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const String16>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>, bool> {
        __try_key_extraction_piecewise_construct_t_tuple_tuple::<String16, T, HashString16, U>(
            __with_key,
            __without_key,
            __args,
            __args_2,
            __args_3,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TryKeyExtractionPiecewiseConstructT<
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
        string,
        T,
        tuple_1_2<*mut string>,
        tuple_0,
        U,
    >
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<string, T>,
        __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
        __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
        allocator<pair<string, T>>,
        tuple_1_2<*mut string>,
        tuple_0,
        __hash_table<
            __hash_value_type<string, T>,
            __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
            __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
            pair<string, T>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<string, T>, pair<string, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>,
    >: rt::Destroy,
    __hash_table<
        __hash_value_type<string, T>,
        __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
        __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
        pair<string, T>,
    >: ConstructNodeHashPiecewiseConstructT<tuple_1_2<*mut string>, tuple_0, string, T, U>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            *const piecewise_construct_t,
            *mut tuple_1_2<*mut string>,
            *mut tuple_0,
        ) -> pair<
            __hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>,
            bool,
        > + Copy,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut string>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>, bool> {
        __try_key_extraction_piecewise_construct_t_move::<string, T, HashBasicString, U>(
            __with_key,
            __without_key,
            __args,
            __args_2,
            __args_3,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureString16Move as TryKeyExtractionPiecewiseConstructT<*const piecewise_construct_t, *mut tuple_1_2<*mut String16>, *mut tuple_0, String16, *mut PropertyPreview, tuple_1_2<*mut String16>, tuple_0, ()>: __try_key_extraction(__with_key: Self, __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut String16>, *mut tuple_0) -> pair<__hash_iterator<*mut HashNodePropertyPreview>, bool> + Copy, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut String16>, __args_3: *mut tuple_0) -> pair<__hash_iterator<*mut HashNodePropertyPreview>, bool> = __try_key_extraction_piecewise_construct_t_move::<String16, *mut PropertyPreview, HashString16, *mut String16>);
#[cfg(feature = "unittests")]
rt::forward!(HashTableEmplaceUniqueClosureStringHashValueTypeStringConst as TryKeyExtraction<*mut pair<string, i32>, __hash_value_type<string, i32>, pair<string, i32>, string>: __try_key_extraction(__with_key: Self, __without_key: impl Fn(*mut pair<string, i32>) -> pair<__hash_iterator<*mut HashNodeI32String>, bool> + Copy, __args: *mut pair<string, i32>) -> pair<__hash_iterator<*mut HashNodeI32String>, bool> = crate::test_::unittests::copies::lib::utility::__try_key_extraction_string);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureValueNodeTuple as TryKeyExtractionPiecewiseConstructTIsize<TupleValueNode, maglev_ir::Node>: __try_key_extraction(__with_key: Self, __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const TupleValueNode>, *mut tuple_0) -> pair<__hash_iterator<*mut HashNodeNodeValueNode>, bool> + Copy, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const TupleValueNode>, __args_3: *mut tuple_0) -> pair<__hash_iterator<*mut HashNodeNodeValueNode>, bool> = __try_key_extraction_value_node);

#[cfg(feature = "v8")]
impl<_Args2: Copy>
    TryKeyExtractionPiecewiseConstructTJsDispatchHandle<tuple_1<*const JSDispatchHandle>, _Args2, JSDispatchHandle, u32>
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<JSDispatchHandle, u32>,
        UnorderedMapHasherU32JSDispatchHandle,
        UnorderedMapEqualU32JSDispatchHandle,
        allocator<pair<JSDispatchHandle, u32>>,
        tuple_1<*const JSDispatchHandle>,
        _Args2,
        HashTableU32JSDispatchHandle,
    >
where
    HashTableU32JSDispatchHandle:
        ConstructNodeHashPiecewiseConstructT_2<tuple_1<*const JSDispatchHandle>, _Args2, JSDispatchHandle, u32, ()>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            piecewise_construct_t,
            tuple_1<*const JSDispatchHandle>,
            _Args2,
        ) -> pair<__hash_iterator<*mut HashNodeU32JSDispatchHandle>, bool>
        + Copy,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const JSDispatchHandle>,
        __args_3: *mut _Args2,
    ) -> pair<__hash_iterator<*mut HashNodeU32JSDispatchHandle>, bool> {
        __try_key_extraction_piecewise_construct_t_js_dispatch_handle::<_Args2>(
            __with_key,
            __without_key,
            __args,
            __args_2,
            __args_3,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosurePropertyAccessTarget as TryKeyExtractionBlock<PropertyAccessTarget, PropertyAccessInfo>: __try_key_extraction(__with_key: Self, __without_key: impl Fn(*mut pair<PropertyAccessTarget, PropertyAccessInfo>) -> pair<__hash_iterator<*mut HashNodePropertyAccessInfo>, bool> + Copy, __args: *mut pair<PropertyAccessTarget, PropertyAccessInfo>) -> pair<__hash_iterator<*mut HashNodePropertyAccessInfo>, bool> = __try_key_extraction_property_access_target);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey as TryKeyExtractionPiecewiseConstructT<*const piecewise_construct_t, *mut tuple_1<*const StackEntryWrapperCacheKey>, *mut tuple_0, StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>, tuple_1<*const StackEntryWrapperCacheKey>, tuple_0, ()>: __try_key_extraction(__with_key: Self, __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const StackEntryWrapperCacheKey>, *mut tuple_0) -> pair<__hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>, bool> + Copy, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const StackEntryWrapperCacheKey>, __args_3: *mut tuple_0) -> pair<__hash_iterator<*mut HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey>, bool> = __try_key_extraction_stack_entry_wrapper_cache_key);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureString16 as TryKeyExtraction<*const String16, String16, String16, String16>: __try_key_extraction(__with_key: Self, __without_key: impl Fn(*const String16) -> PairString16HashNodeHashIterator + Copy, __args: *const String16) -> PairString16HashNodeHashIterator = __try_key_extraction_string16);

#[inline]
pub unsafe fn __libcpp_unreachable() -> ! { rt::unreachable() }

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/utility.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
