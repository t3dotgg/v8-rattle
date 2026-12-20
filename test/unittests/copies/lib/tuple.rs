// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple

use crate::experimental::fuzztests::modules_fuzztest::{DefaultExportKind, ModuleGraphSpec, OpKind, ThenSettleKind};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::array::{array, get_a};
use crate::lib::filesystem::path;
use crate::lib::future::__async_assoc_state;
use crate::lib::json::value::Value;
use crate::lib::list::{
    ListCopyableAny, ListElementOfImplCorpusTypeAllocator,
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType, ListElementOfImplCorpusTypeTupleAllocatorU8,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListI32Allocator, ListString,
    ListU8TupleAllocator, ListU8TupleListTupleAllocator, ListVariant,
};
use crate::lib::memory::{UniquePtrIdleTask, UniquePtrTask, UniquePtrThreadStruct};
use crate::lib::optional::{
    OptionalCopyableAnyTuple, OptionalCopyableAnyTupleCopyableAny, OptionalMoveBaseU8TupleListTupleListTuple,
    OptionalMoveBaseU8Vector, OptionalStringBasicString, OptionalU8Array, optional, optional_2,
};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::basic_string;
use crate::lib::tuple::{
    TupleBoolArbitraryImpl, TupleBoolElementOfImpl, TupleBoolElementOfImplCorpusType, TupleBoolOptional,
    TupleBoolParamGeneratorValueType, TupleBoolParamIteratorValueType, TupleCopyableAny, TupleCopyableAnyASTNode_2,
    TupleCopyableAnyCopyableAnyCopyableAny_2, TupleCopyableAnyCopyableAnyTupleCopyableAny,
    TupleCopyableAnyCopyableAny_2, TupleCopyableAnyElementOfImplCorpusType_2, TupleCopyableAnyOptionalASTNode,
    TupleCopyableAnyOptionalBool, TupleCopyableAnyOptionalCopyableAny, TupleCopyableAnyOptionalCopyableAnyOptional,
    TupleCopyableAnyOptionalCopyableAny_2, TupleCopyableAnyOptionalElementOfImplCorpusType,
    TupleCopyableAnyOptionalElementOfImplCorpusType_2, TupleCopyableAnyOptionalString,
    TupleCopyableAnyStringBasicString, TupleCopyableAnyTupleCopyableAny, TupleCopyableAnyTupleOptional,
    TupleDefaultExportKindElementOfImpl, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAny_2, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
    TupleElementOfImplCorpusTypeListOptional, TupleElementOfImplCorpusTypeListU8,
    TupleElementOfImplCorpusTypeOptionalCopyableAnyOptional,
    TupleElementOfImplCorpusTypeOptionalCopyableAnyTupleOptional,
    TupleElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeOptional,
    TupleElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeTupleOptional,
    TupleElementOfImplCorpusTypeOptionalVariant, TupleElementOfImplCorpusTypeTupleVariantTupleListOptional,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType, TupleElementOfImplCorpusTypeU8U8,
    TupleF64Task, TupleFlagsFlagsU16, TupleFlagsFlagsU8, TupleFloat32Domain, TupleFloat32DomainFloat32, TupleFnBool,
    TupleFnFlagAndName, TupleFnMapImpl, TupleFuzzExtMulPairwiseOp, TupleFuzzExtMulPairwiseTreeDomain,
    TupleFuzzExtMulPairwiseTreeSimd128, TupleGtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure,
    TupleHeapTypeIndependentHeapType, TupleI32ArbitraryImplBool, TupleI32ListOptional, TupleI32Optional,
    TupleI32OptionalBool, TupleI32OptionalI32Vector, TupleI32U8U8, TupleI32U8U8Allocator, TupleImplBoolArbitraryImpl,
    TupleImplBoolElementOfImpl, TupleImplBoolElementOfImplCorpusType, TupleImplBoolOptional,
    TupleImplBoolParamIteratorValueType, TupleImplCopyableAnyASTNode_2, TupleImplCopyableAnyCopyableAnyCopyableAny_2,
    TupleImplCopyableAnyCopyableAnyIntegerSequence_2, TupleImplCopyableAnyCopyableAnyTupleCopyableAny,
    TupleImplCopyableAnyElementOfImplCorpusType_2, TupleImplCopyableAnyOptional2CopyableAnyTupleOptional,
    TupleImplCopyableAnyStringBasicString, TupleImplCopyableAnyTupleCopyableAny,
    TupleImplDefaultExportKindElementOfImpl, TupleImplElementOfImplCorpusType2U8,
    TupleImplElementOfImplCorpusType3CopyableAny_2, TupleImplElementOfImplCorpusTypeIntegerSequenceCopyableAny,
    TupleImplElementOfImplCorpusTypeListOptional, TupleImplElementOfImplCorpusTypeListU8,
    TupleImplElementOfImplCorpusTypeOptionalCopyableAnyTupleOptional,
    TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeOptional,
    TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeTupleOptional, TupleImplElementOfImplCorpusTypeU8,
    TupleImplElementOfImplCorpusTypeU8ArrayCopyableAny, TupleImplF64Task, TupleImplFloat32DomainFloat32,
    TupleImplFloat32DomainIntegerSequence, TupleImplFnMapImpl, TupleImplFuzzExtMulPairwiseTreeDomain,
    TupleImplFuzzExtMulPairwiseTreeSimd128, TupleImplGtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure,
    TupleImplGtestMicrotaskQueueTestEvalGenerateNameClosure, TupleImplHeapTypeHeapType, TupleImplI32ArbitraryImplBool,
    TupleImplI32OptionalBool, TupleImplI32OptionalIntegerSequence, TupleImplI32U8U8, TupleImplI32U8_2_2,
    TupleImplIntegerSequence,
    TupleImplIntegerSequenceElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
    TupleImplIntegerSequenceTuple, TupleImplIntegerSequenceU8TupleListTupleListTupleOptional,
    TupleImplMachineRepresentationParamGeneratorCartesianProductHolder, TupleImplMember,
    TupleImplOpKindElementOfImplThenSettleKind, TupleImplSharedFlagElementOfImpl, TupleImplSharedFlagParamGenerator,
    TupleImplSharedFlagValueArray, TupleImplSimd128ArrayAggregateOfImpl, TupleImplSimd128ArraySimd128,
    TupleImplSimd128DomainIntegerSequence, TupleImplSimd128DomainSimd128, TupleImplSimd128DomainUsize,
    TupleImplStrObject, TupleImplStringHasSubstrMatcherPolymorphicMatcherStringEndsWithMatcherPolymorphicMatcher,
    TupleImplStringHasSubstrMatcherPolymorphicMatcherStringHasSubstrMatcherPolymorphicMatcher,
    TupleImplStructTypeAggregateOfImpl, TupleImplSyntheticModuleKindVectorSequenceContainerOfImpl,
    TupleImplTestCaseDataParamGeneratorI32ParamGenerator, TupleImplTestCaseDataParamGeneratorI32ValueArray,
    TupleImplValueDomainString, TupleImplWasmOpcodeElementOfImplFuzzBinopOp, TupleImplWasmOpcodeElementOfImplSimd128,
    TupleImplWasmOpcodeElementOfImplU8, TupleImplWasmOpcodeElementOfImplWasmOpcode,
    TupleImplWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleImplWasmOpcodeSimd128Simd128, TupleImplWasmOpcodeWasmOpcodeSimd128,
    TupleImplWriteBarrierKindValueArray, TupleIndependentHeapType, TupleLeafBoolElementOfImpl, TupleLeafBoolOptional1,
    TupleLeafBoolOptional11, TupleLeafBoolOptional3, TupleLeafBoolOptional8, TupleLeafBoolParamGenerator1,
    TupleLeafBoolParamIterator1, TupleLeafCopyableAnyOptional1, TupleLeafCopyableAnyTuple4CopyableAny,
    TupleLeafCopyableAnyTupleOptional0, TupleLeafCopyableAnyTupleOptional3, TupleLeafDefaultExportKind,
    TupleLeafElementOfImplCorpusTypeListOptional, TupleLeafElementOfImplCorpusTypeOptional0,
    TupleLeafElementOfImplCorpusTypeOptional1, TupleLeafElementOfImplCorpusTypeOptional2,
    TupleLeafElementOfImplCorpusTypeOptional3, TupleLeafElementOfImplCorpusTypeTupleListOptional2,
    TupleLeafElementOfImplCorpusTypeTupleListOptional4, TupleLeafElementOfImplCorpusTypeTupleOptional,
    TupleLeafElementOfImplCorpusTypeTupleVariantTupleVariantOptional,
    TupleLeafElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
    TupleLeafElementOfImplCorpusTypeVariantOptional, TupleLeafFloat32_1, TupleLeafFloat32_2, TupleLeafFuzzBinopOp,
    TupleLeafFuzzExtMulPairwiseTreeDomain, TupleLeafI32ArbitraryImpl0, TupleLeafI32ArbitraryImpl1,
    TupleLeafI32InRangeImpl10, TupleLeafI32InRangeImpl2, TupleLeafI32InRangeImpl7, TupleLeafI32Optional0,
    TupleLeafI32Optional1, TupleLeafI32Optional10, TupleLeafI32Optional2, TupleLeafI32Optional7,
    TupleLeafI32ParamGenerator0, TupleLeafIndependentValueTypeIndependentHeapType,
    TupleLeafMachineRepresentationParamGenerator, TupleLeafMicrotaskQueueTestConfig, TupleLeafNullability,
    TupleLeafObjectHandle, TupleLeafOpKind1, TupleLeafPath, TupleLeafSimd128Array0Simd128,
    TupleLeafSimd128Array1Simd128, TupleLeafSimd128Array3Simd128, TupleLeafSimd128Array4Simd128,
    TupleLeafSimd128Domain0, TupleLeafSimd128Domain1, TupleLeafSimd128Domain2, TupleLeafSimd128Domain3,
    TupleLeafStringBasicString0, TupleLeafStringEndsWithMatcherPolymorphicMatcher,
    TupleLeafStringHasSubstrMatcherPolymorphicMatcher1, TupleLeafStringHasSubstrMatcherPolymorphicMatcher2,
    TupleLeafStringHasSubstrMatcherPolymorphicMatcher3, TupleLeafTestCaseDataParamGenerator, TupleLeafThenSettleKind,
    TupleLeafTrue, TupleLeafTupleVariantTupleVariantTupleListOptional, TupleLeafU8ArbitraryImpl2, TupleLeafU8Array4U8,
    TupleLeafU8Array5U8, TupleLeafU8Array6U8, TupleLeafU8Array7U8, TupleLeafU8Array8U8, TupleLeafU8Array9U8,
    TupleLeafU8InRangeImpl0, TupleLeafU8InRangeImpl1, TupleLeafU8InRangeImpl10, TupleLeafU8InRangeImpl11,
    TupleLeafU8InRangeImpl12, TupleLeafU8InRangeImpl13, TupleLeafU8InRangeImpl14, TupleLeafU8InRangeImpl15,
    TupleLeafU8InRangeImpl2, TupleLeafU8InRangeImpl3, TupleLeafU8InRangeImpl4, TupleLeafU8InRangeImpl5,
    TupleLeafU8InRangeImpl6, TupleLeafU8InRangeImpl7, TupleLeafU8InRangeImpl8, TupleLeafU8InRangeImpl9,
    TupleLeafU8Optional0, TupleLeafU8Optional1, TupleLeafU8Optional10, TupleLeafU8Optional11, TupleLeafU8Optional12,
    TupleLeafU8Optional13, TupleLeafU8Optional14, TupleLeafU8Optional15, TupleLeafU8Optional2, TupleLeafU8Optional3,
    TupleLeafU8Optional4, TupleLeafU8Optional5, TupleLeafU8Optional6, TupleLeafU8Optional7, TupleLeafU8Optional8,
    TupleLeafU8Optional9, TupleLeafU8TupleListOptional, TupleLeafU8TupleListTupleListOptional,
    TupleLeafU8TupleListTupleListTupleOptional, TupleLeafU8VectorOptional, TupleLeafValueDomain0,
    TupleLeafValueDomain1, TupleLeafValueTypeParamGenerator, TupleLeafValueTypeParamIterator,
    TupleLeafWriteBarrierKindParamGenerator, TupleLeafWriteBarrierKindValueArray,
    TupleMachineRepresentationParamGeneratorCartesianProductHolder, TupleMachineRepresentationTupleParamGenerator,
    TupleMember, TupleNodePtrMatcher, TupleNodePtrMatcherNode, TupleNodePtrNodeNode_2, TupleObjectLocalMatcher,
    TupleOpKindElementOfImplThenSettleKind, TupleSharedArrayBufferLocalMatcher, TupleSharedFlagElementOfImpl,
    TupleSharedFlagParamGenerator, TupleSharedFlagValueArray, TupleSimd128ArrayAggregateOfImpl,
    TupleSimd128ArraySimd128, TupleSimd128Domain, TupleSimd128DomainSimd128, TupleSimd128DomainSimd128Domain,
    TupleSourceLocationTask, TupleStrSmi, TupleStringBasicStringString,
    TupleStringHasSubstrMatcherPolymorphicMatcherStringEndsWithMatcherPolymorphicMatcher,
    TupleStringHasSubstrMatcherPolymorphicMatcherStringHasSubstrMatcherPolymorphicMatcher,
    TupleStructTypeAggregateOfImpl, TupleSyntheticModuleKindVectorSequenceContainerOfImpl,
    TupleTestCaseDataParamGeneratorI32ParamGenerator, TupleTestCaseDataParamGeneratorI32ValueArray, TupleTuple,
    TupleU32Matcher, TupleU8TupleListTupleListTupleOptional, TupleValueDomainString, TupleVariant,
    TupleWasmOpcodeElementOfImplFuzzBinopOp, TupleWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeElementOfImplU8,
    TupleWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128,
    TupleWasmOpcodeWasmOpcodeSimd128, TupleWriteBarrierKindParamGenerator, TupleWriteBarrierKindValueArray,
    __forward_args, __from_tuple, __tuple_compare_equal, __tuple_impl, __tuple_impl_3, __tuple_leaf, get, get_0_10,
    get_0_3, get_0_6, get_0_9, get_0_tuple_ref, get_0_tuple_ref_4, get_10_2, get_10_tuple_ref, get_11_2,
    get_11_tuple_ref, get_12_tuple_ref, get_1_2, get_1_5, get_1_8, get_1_9, get_1_tuple_ref, get_1_tuple_ref_4,
    get_2_2, get_2_5, get_2_8, get_2_9, get_2_tuple_ref_2, get_3_2, get_3_5, get_3_6, get_3_tuple_ref_2, get_4_2,
    get_4_4, get_4_6, get_4_tuple_ref_2, get_5_3, get_5_tuple_ref, get_5_tuple_ref_3, get_6_2, get_6_tuple_ref,
    get_6_tuple_ref_3, get_7_2, get_7_tuple_ref, get_7_tuple_ref_3, get_8_2, get_8_tuple_ref, get_8_tuple_ref_3,
    get_9_2, get_9_tuple_ref, get_t_0_tuple_2, get_t_0_tuple_3, get_t_1_tuple_2, get_t_1_tuple_3, tuple, tuple_13,
    tuple_2, tuple_5,
};
use crate::lib::type_traits::{__invoke_6, __invoke_move_3};
use crate::lib::utility::{IntegerSequence0_2, IntegerSequence0_2_4, IntegerSequenceUsize, integer_sequence_3};
use crate::lib::variant::{VariantI32, VariantTupleVariantTupleVariantTupleListTuple, VariantU32ElementOfImplCorpusType};
use crate::lib::vector::{VectorFuzzBinopOpAllocator, VectorI32Allocator, VectorModuleAllocator, VectorWasmType};
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::register_allocator::LifetimePosition;
use crate::src::compiler::node::Node;
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::utility::{IntegerSequenceUsize1_6, IntegerSequenceUsize1_6_2};
use crate::src::handles::handles::Handle;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::objects::smi::Smi;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{HeapType, IndependentHeapType, IndependentValueType, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::compiler::js_operator_unittest;
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::lib::utility;
use crate::test_::unittests::copies::lib::list::ListTuple;
use crate::test_::unittests::copies::lib::type_traits::{
    __invoke_edge_spec, __invoke_field_type, __invoke_i32, __invoke_module_graph_spec, __invoke_num_type, __invoke_u8,
    __invoke_wasm_opcode_element_of_impl_ref_simd128, __invoke_wasm_opcode_element_of_impl_ref_u8,
    __invoke_wasm_opcode_element_of_impl_ref_wasm_opcode, __invoke_wasm_opcode_ref,
};
use crate::test_::unittests::copies::lib::variant::{
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    EndsWithMatcher, HasSubstrMatcher,
};
use crate::test_::unittests::execution::microtask_queue_unittest::{
    GtestMicrotaskQueueTestEvalGenerateNameClosure, MicrotaskQueueTestConfig,
};
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::interpreter::bytecode_generator_unittest::GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure;
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    FuzzExtMulPairwiseOp, FuzzExtMulPairwiseTree, SimdCrossCompilerDeterminismTest,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplFieldTypeAggregateOfImpl,
    AggregateOfImplFieldTypeVectorSequenceContainerOfImpl, AggregateOfImplInitClosureU8InRangeImplSourceModuleSpec,
    AggregateOfImplInitClosureWasmOpcodeElementOfImplSimd128,
    AggregateOfImplInitClosureWasmOpcodeElementOfImplWasmOpcode, AggregateOfImplInitClosureYes,
    AggregateOfImplSimd128Domain, AggregateOfImplSimd128DomainSimd128, AggregateOfImplSimd128DomainSimd128Domain,
    AggregateOfImplSubType, AggregateOfImplThenSettleKind, AggregateOfImplU8InRangeImpl, AggregateOfImplValType,
    AggregateOfImplValueType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    SequenceContainerOfImplConstructorOfClosureSubType, SequenceContainerOfImplDriverActionSpec,
    SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType, SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplStmtSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType, ElementOfImplSharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplInitClosureNumTypeVariant, MapImplInitClosureWasmOpcode, MapImplNullability, MapImplNumType,
    MapImplNumTypeVariant, MapImplStringMap, MapImplValue, MapImplValueVector,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplFlag, OneOfImplI32, OneOfImplU32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{
    FixtureDriverTestClosure, FixtureDriverTestClosureI32TupleDomain, FixtureDriverTestClosureModuleGraphSpec,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{
    IRObject, IRObjectFromCorpusClosureI32Array, IRObjectFromCorpusClosureU8,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{Matcher, PolymorphicMatcher};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductHolderBoolParamGenerator, CartesianProductHolderI32, CartesianProductHolderMachineRepresentation,
    CartesianProductHolderMachineType, CartesianProductHolderTestCaseData, CartesianProductHolderWriteBarrierKind,
    ParamGenerator, ParamGeneratorMachineRepresentationWriteBarrierKind, ParamGeneratorSharedFlag, ParamIterator,
    ParamIteratorSharedFlag, TestParamInfo, TestParamInfoBool, ValueArray, ValueArraySharedFlagTag, ValueArray_2,
    ValueArray_3, ValueArray_4,
};

#[inline]
pub unsafe fn __tuple_compare_equal_1(
    __x: *const tuple_2<*const LifetimePosition, *const LifetimePosition>,
    __y: *const tuple_2<*const LifetimePosition, *const LifetimePosition>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple_2<*const LifetimePosition, *const LifetimePosition>,
        *const tuple_2<*const LifetimePosition, *const LifetimePosition>,
    >(__x, __y)
        && (*get_t_0_tuple_3::<*const LifetimePosition, *const LifetimePosition>(__x))
            .eq(*get_t_0_tuple_3::<*const LifetimePosition, *const LifetimePosition>(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_2(
    __x: *const tuple_2<*const LifetimePosition, *const LifetimePosition>,
    __y: *const tuple_2<*const LifetimePosition, *const LifetimePosition>,
) -> bool {
    __tuple_compare_equal_1(__x, __y)
        && (*get_t_1_tuple_3::<*const LifetimePosition, *const LifetimePosition>(__x))
            .eq(*get_t_1_tuple_3::<*const LifetimePosition, *const LifetimePosition>(__y))
}

impl __tuple_leaf<0, AggregateOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn destroy_field_type(this: *mut Self) {
        AggregateOfImplConstructorOfClosure::destroy(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<0, AggregateOfImplValType> {
    #[inline]
    pub unsafe fn destroy_function_type(this: *mut Self) {
        AggregateOfImplValType::destroy_3(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<0, AggregateOfImplValueType> {
    #[inline]
    pub unsafe fn destroy_num_type(this: *mut Self) { AggregateOfImplValueType::destroy(&raw mut (*this).__value); }
}

impl __tuple_leaf<0, OneOfImplFlag> {
    #[inline]
    pub unsafe fn destroy_flag(this: *mut Self) { OneOfImplFlag::destroy_flag(&raw mut (*this).__value); }
}

impl __tuple_leaf<0, SequenceContainerOfImplConstructorOfClosureSubType> {
    #[inline]
    pub unsafe fn destroy_sub_type(this: *mut Self) {
        SequenceContainerOfImplConstructorOfClosureSubType::destroy_sub_type(&raw mut (*this).__value);
    }
}

impl TupleLeafU8TupleListTupleListTupleOptional {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple_optional(this: *mut Self) {
        optional_2::<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>::destroy_u8_tuple_list_tuple_list_tuple(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<0, TupleElementOfImplCorpusTypeListU8> {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple(this: *mut Self) {
        TupleElementOfImplCorpusTypeListU8::destroy_u8_tuple_list_tuple_list(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<0, VectorModuleAllocator> {
    #[inline]
    pub unsafe fn destroy_module(this: *mut Self) { VectorModuleAllocator::destroy_2(&raw mut (*this).__value); }
}

impl __tuple_leaf<1, MapImplNumType> {
    #[inline]
    pub unsafe fn destroy_constructor_of_closure(this: *mut Self) {
        MapImplNumType::destroy_constructor_of_closure(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<1, MapImplValueVector> {
    #[inline]
    pub unsafe fn destroy_fn_map_impl(this: *mut Self) { MapImplValueVector::destroy_fn(&raw mut (*this).__value); }
}

impl __tuple_leaf<1, CartesianProductHolderWriteBarrierKind> {
    #[inline]
    pub unsafe fn destroy_machine_representation(this: *mut Self) {
        CartesianProductHolderWriteBarrierKind::destroy_write_barrier_kind(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<2, AggregateOfImplFieldTypeAggregateOfImpl> {
    #[inline]
    pub unsafe fn destroy_array_type(this: *mut Self) {
        AggregateOfImplFieldTypeAggregateOfImpl::destroy_field_type_aggregate_of_impl(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<3, AggregateOfImplThenSettleKind> {
    #[inline]
    pub unsafe fn destroy_then_export_spec(this: *mut Self) {
        AggregateOfImplThenSettleKind::destroy_then_export_spec(&raw mut (*this).__value);
    }
}

impl TupleLeafI32ParamGenerator0 {
    #[inline]
    pub unsafe fn construct_with_t_i32(this: *mut Self, __t: *const ValueArray_2<i32>) {
        ValueArray_2::<i32>::to_i32_param_generator(&raw mut (*this).__value, __t);
    }
}

impl TupleLeafBoolParamGenerator1 {
    #[inline]
    pub unsafe fn construct_with_t_bool(this: *mut Self, __t: *const ValueArray<bool>) {
        ValueArray::<bool>::to_bool_param_generator(&raw mut (*this).__value, __t);
    }
}

impl __tuple_leaf<1, ParamGeneratorMachineRepresentationWriteBarrierKind> {
    #[inline]
    pub unsafe fn construct_with_t_machine_representation(
        this: *mut Self,
        __t: *const CartesianProductHolderWriteBarrierKind,
    ) {
        CartesianProductHolderWriteBarrierKind::to_machine_representation_tuple_param_generator_write_barrier_kind(
            &raw mut (*this).__value,
            __t,
        );
    }
}

impl TupleLeafWriteBarrierKindParamGenerator {
    #[inline]
    pub unsafe fn construct_with_t_write_barrier_kind(this: *mut Self, __t: *const ValueArray<WriteBarrierKind>) {
        ValueArray::<WriteBarrierKind>::to_write_barrier_kind_param_generator(&raw mut (*this).__value, __t);
    }
}

impl TupleLeafFuzzBinopOp {
    #[inline]
    pub unsafe fn construct_copy_3(this: *mut Self, __t: *const Self) {
        FilterImpl::<VectorFuzzBinopOpAllocator>::construct_copy(&raw mut (*this).__value, &raw const (*__t).__value);
    }

    #[inline]
    pub unsafe fn construct_move_3(this: *mut Self, __t: *mut Self) {
        FilterImpl::<VectorFuzzBinopOpAllocator>::construct_move(&raw mut (*this).__value, &raw mut (*__t).__value);
    }
}

impl __tuple_impl_3<InRangeImpl<u8>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleLeafU8InRangeImpl15::destroy(&raw mut (*this).base___tuple_leaf_______________);
        TupleLeafU8InRangeImpl14::destroy(&raw mut (*this).base___tuple_leaf______________);
        TupleLeafU8InRangeImpl13::destroy(&raw mut (*this).base___tuple_leaf_____________);
        TupleLeafU8InRangeImpl12::destroy(&raw mut (*this).base___tuple_leaf____________);
        TupleLeafU8InRangeImpl11::destroy(&raw mut (*this).base___tuple_leaf___________);
        TupleLeafU8InRangeImpl10::destroy(&raw mut (*this).base___tuple_leaf__________);
        TupleLeafU8InRangeImpl9::destroy(&raw mut (*this).base___tuple_leaf_________);
        TupleLeafU8InRangeImpl8::destroy(&raw mut (*this).base___tuple_leaf________);
        TupleLeafU8InRangeImpl7::destroy(&raw mut (*this).base___tuple_leaf_______);
        TupleLeafU8InRangeImpl6::destroy(&raw mut (*this).base___tuple_leaf______);
        TupleLeafU8InRangeImpl5::destroy(&raw mut (*this).base___tuple_leaf_____);
        TupleLeafU8InRangeImpl4::destroy(&raw mut (*this).base___tuple_leaf____);
        TupleLeafU8InRangeImpl3::destroy(&raw mut (*this).base___tuple_leaf___);
        TupleLeafU8InRangeImpl2::destroy(&raw mut (*this).base___tuple_leaf__);
        TupleLeafU8InRangeImpl1::destroy(&raw mut (*this).base___tuple_leaf_);
        TupleLeafU8InRangeImpl0::destroy(this as *mut TupleLeafU8InRangeImpl0);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut InRangeImpl<u8>,
        __args_3: *mut InRangeImpl<u8>,
        __args_4: *mut InRangeImpl<u8>,
        __args_5: *mut InRangeImpl<u8>,
        __args_6: *mut InRangeImpl<u8>,
        __args_7: *mut InRangeImpl<u8>,
        __args_8: *mut InRangeImpl<u8>,
        __args_9: *mut InRangeImpl<u8>,
        __args_10: *mut InRangeImpl<u8>,
        __args_11: *mut InRangeImpl<u8>,
        __args_12: *mut InRangeImpl<u8>,
        __args_13: *mut InRangeImpl<u8>,
        __args_14: *mut InRangeImpl<u8>,
        __args_15: *mut InRangeImpl<u8>,
        __args_16: *mut InRangeImpl<u8>,
        __args_17: *mut InRangeImpl<u8>,
    ) {
        TupleLeafU8InRangeImpl0::construct_with_t(this as *mut TupleLeafU8InRangeImpl0, __args);
        TupleLeafU8InRangeImpl1::construct_with_t(&raw mut (*this).base___tuple_leaf_, __args_3);
        TupleLeafU8InRangeImpl2::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_4);
        TupleLeafU8InRangeImpl3::construct_with_t(&raw mut (*this).base___tuple_leaf___, __args_5);
        TupleLeafU8InRangeImpl4::construct_with_t(&raw mut (*this).base___tuple_leaf____, __args_6);
        TupleLeafU8InRangeImpl5::construct_with_t(&raw mut (*this).base___tuple_leaf_____, __args_7);
        TupleLeafU8InRangeImpl6::construct_with_t(&raw mut (*this).base___tuple_leaf______, __args_8);
        TupleLeafU8InRangeImpl7::construct_with_t(&raw mut (*this).base___tuple_leaf_______, __args_9);
        TupleLeafU8InRangeImpl8::construct_with_t(&raw mut (*this).base___tuple_leaf________, __args_10);
        TupleLeafU8InRangeImpl9::construct_with_t(&raw mut (*this).base___tuple_leaf_________, __args_11);
        TupleLeafU8InRangeImpl10::construct_with_t(&raw mut (*this).base___tuple_leaf__________, __args_12);
        TupleLeafU8InRangeImpl11::construct_with_t(&raw mut (*this).base___tuple_leaf___________, __args_13);
        TupleLeafU8InRangeImpl12::construct_with_t(&raw mut (*this).base___tuple_leaf____________, __args_14);
        TupleLeafU8InRangeImpl13::construct_with_t(&raw mut (*this).base___tuple_leaf_____________, __args_15);
        TupleLeafU8InRangeImpl14::construct_with_t(&raw mut (*this).base___tuple_leaf______________, __args_16);
        TupleLeafU8InRangeImpl15::construct_with_t(&raw mut (*this).base___tuple_leaf_______________, __args_17);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        TupleLeafU8InRangeImpl0::construct_copy(
            this as *mut TupleLeafU8InRangeImpl0,
            p1 as *const TupleLeafU8InRangeImpl0,
        );
        TupleLeafU8InRangeImpl1::construct_copy(
            &raw mut (*this).base___tuple_leaf_,
            &raw const (*p1).base___tuple_leaf_,
        );
        TupleLeafU8InRangeImpl2::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*p1).base___tuple_leaf__,
        );
        TupleLeafU8InRangeImpl3::construct_copy(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*p1).base___tuple_leaf___,
        );
        TupleLeafU8InRangeImpl4::construct_copy(
            &raw mut (*this).base___tuple_leaf____,
            &raw const (*p1).base___tuple_leaf____,
        );
        TupleLeafU8InRangeImpl5::construct_copy(
            &raw mut (*this).base___tuple_leaf_____,
            &raw const (*p1).base___tuple_leaf_____,
        );
        TupleLeafU8InRangeImpl6::construct_copy(
            &raw mut (*this).base___tuple_leaf______,
            &raw const (*p1).base___tuple_leaf______,
        );
        TupleLeafU8InRangeImpl7::construct_copy(
            &raw mut (*this).base___tuple_leaf_______,
            &raw const (*p1).base___tuple_leaf_______,
        );
        TupleLeafU8InRangeImpl8::construct_copy(
            &raw mut (*this).base___tuple_leaf________,
            &raw const (*p1).base___tuple_leaf________,
        );
        TupleLeafU8InRangeImpl9::construct_copy(
            &raw mut (*this).base___tuple_leaf_________,
            &raw const (*p1).base___tuple_leaf_________,
        );
        TupleLeafU8InRangeImpl10::construct_copy(
            &raw mut (*this).base___tuple_leaf__________,
            &raw const (*p1).base___tuple_leaf__________,
        );
        TupleLeafU8InRangeImpl11::construct_copy(
            &raw mut (*this).base___tuple_leaf___________,
            &raw const (*p1).base___tuple_leaf___________,
        );
        TupleLeafU8InRangeImpl12::construct_copy(
            &raw mut (*this).base___tuple_leaf____________,
            &raw const (*p1).base___tuple_leaf____________,
        );
        TupleLeafU8InRangeImpl13::construct_copy(
            &raw mut (*this).base___tuple_leaf_____________,
            &raw const (*p1).base___tuple_leaf_____________,
        );
        TupleLeafU8InRangeImpl14::construct_copy(
            &raw mut (*this).base___tuple_leaf______________,
            &raw const (*p1).base___tuple_leaf______________,
        );
        TupleLeafU8InRangeImpl15::construct_copy(
            &raw mut (*this).base___tuple_leaf_______________,
            &raw const (*p1).base___tuple_leaf_______________,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        TupleLeafU8InRangeImpl0::construct_move(
            this as *mut TupleLeafU8InRangeImpl0,
            p1 as *mut TupleLeafU8InRangeImpl0,
        );
        TupleLeafU8InRangeImpl1::construct_move(&raw mut (*this).base___tuple_leaf_, &raw mut (*p1).base___tuple_leaf_);
        TupleLeafU8InRangeImpl2::construct_move(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*p1).base___tuple_leaf__,
        );
        TupleLeafU8InRangeImpl3::construct_move(
            &raw mut (*this).base___tuple_leaf___,
            &raw mut (*p1).base___tuple_leaf___,
        );
        TupleLeafU8InRangeImpl4::construct_move(
            &raw mut (*this).base___tuple_leaf____,
            &raw mut (*p1).base___tuple_leaf____,
        );
        TupleLeafU8InRangeImpl5::construct_move(
            &raw mut (*this).base___tuple_leaf_____,
            &raw mut (*p1).base___tuple_leaf_____,
        );
        TupleLeafU8InRangeImpl6::construct_move(
            &raw mut (*this).base___tuple_leaf______,
            &raw mut (*p1).base___tuple_leaf______,
        );
        TupleLeafU8InRangeImpl7::construct_move(
            &raw mut (*this).base___tuple_leaf_______,
            &raw mut (*p1).base___tuple_leaf_______,
        );
        TupleLeafU8InRangeImpl8::construct_move(
            &raw mut (*this).base___tuple_leaf________,
            &raw mut (*p1).base___tuple_leaf________,
        );
        TupleLeafU8InRangeImpl9::construct_move(
            &raw mut (*this).base___tuple_leaf_________,
            &raw mut (*p1).base___tuple_leaf_________,
        );
        TupleLeafU8InRangeImpl10::construct_move(
            &raw mut (*this).base___tuple_leaf__________,
            &raw mut (*p1).base___tuple_leaf__________,
        );
        TupleLeafU8InRangeImpl11::construct_move(
            &raw mut (*this).base___tuple_leaf___________,
            &raw mut (*p1).base___tuple_leaf___________,
        );
        TupleLeafU8InRangeImpl12::construct_move(
            &raw mut (*this).base___tuple_leaf____________,
            &raw mut (*p1).base___tuple_leaf____________,
        );
        TupleLeafU8InRangeImpl13::construct_move(
            &raw mut (*this).base___tuple_leaf_____________,
            &raw mut (*p1).base___tuple_leaf_____________,
        );
        TupleLeafU8InRangeImpl14::construct_move(
            &raw mut (*this).base___tuple_leaf______________,
            &raw mut (*p1).base___tuple_leaf______________,
        );
        TupleLeafU8InRangeImpl15::construct_move(
            &raw mut (*this).base___tuple_leaf_______________,
            &raw mut (*p1).base___tuple_leaf_______________,
        );
    }
}

impl TupleImplWasmOpcodeElementOfImplU8 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_leaf::<12, ArbitraryImplBool>::destroy(&raw mut (*this).base___tuple_leaf____________);
        __tuple_leaf::<11, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf___________);
        __tuple_leaf::<10, ArbitraryImplBool>::destroy(&raw mut (*this).base___tuple_leaf__________);
        TupleLeafU8InRangeImpl9::destroy(&raw mut (*this).base___tuple_leaf_________);
        __tuple_leaf::<8, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf________);
        TupleLeafU8InRangeImpl7::destroy(&raw mut (*this).base___tuple_leaf_______);
        TupleLeafU8InRangeImpl6::destroy(&raw mut (*this).base___tuple_leaf______);
        __tuple_leaf::<5, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf_____);
        __tuple_leaf::<4, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf____);
        TupleLeafU8InRangeImpl3::destroy(&raw mut (*this).base___tuple_leaf___);
        TupleLeafU8InRangeImpl2::destroy(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::destroy(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ElementOfImplWasmOpcode,
        __args_3: *mut ElementOfImplWasmOpcode,
        __args_4: *mut InRangeImpl<u8>,
        __args_5: *mut InRangeImpl<u8>,
        __args_6: *mut ElementOfImplWasmOpcode,
        __args_7: *mut ElementOfImplWasmOpcode,
        __args_8: *mut InRangeImpl<u8>,
        __args_9: *mut InRangeImpl<u8>,
        __args_10: *mut ElementOfImplWasmOpcode,
        __args_11: *mut InRangeImpl<u8>,
        __args_12: *mut ArbitraryImplBool,
        __args_13: *mut ElementOfImplWasmOpcode,
        __args_14: *mut ArbitraryImplBool,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_t_move(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            __args,
        );
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::construct_with_t_move(
            &raw mut (*this).base___tuple_leaf_,
            __args_3,
        );
        TupleLeafU8InRangeImpl2::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_4);
        TupleLeafU8InRangeImpl3::construct_with_t(&raw mut (*this).base___tuple_leaf___, __args_5);
        __tuple_leaf::<4, ElementOfImplWasmOpcode>::construct_with_t_move(
            &raw mut (*this).base___tuple_leaf____,
            __args_6,
        );
        __tuple_leaf::<5, ElementOfImplWasmOpcode>::construct_with_t_move(
            &raw mut (*this).base___tuple_leaf_____,
            __args_7,
        );
        TupleLeafU8InRangeImpl6::construct_with_t(&raw mut (*this).base___tuple_leaf______, __args_8);
        TupleLeafU8InRangeImpl7::construct_with_t(&raw mut (*this).base___tuple_leaf_______, __args_9);
        __tuple_leaf::<8, ElementOfImplWasmOpcode>::construct_with_t_move(
            &raw mut (*this).base___tuple_leaf________,
            __args_10,
        );
        TupleLeafU8InRangeImpl9::construct_with_t(&raw mut (*this).base___tuple_leaf_________, __args_11);
        (*this).base___tuple_leaf__________ =
            __tuple_leaf::<10, ArbitraryImplBool>::with_t_3::<*mut ArbitraryImplBool>(__args_12);
        __tuple_leaf::<11, ElementOfImplWasmOpcode>::construct_with_t_move(
            &raw mut (*this).base___tuple_leaf___________,
            __args_13,
        );
        (*this).base___tuple_leaf____________ =
            __tuple_leaf::<12, ArbitraryImplBool>::with_t_3::<*mut ArbitraryImplBool>(__args_14);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_copy(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            p1 as *const __tuple_leaf<0, ElementOfImplWasmOpcode>,
        );
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::construct_copy(
            &raw mut (*this).base___tuple_leaf_,
            &raw const (*p1).base___tuple_leaf_,
        );
        TupleLeafU8InRangeImpl2::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*p1).base___tuple_leaf__,
        );
        TupleLeafU8InRangeImpl3::construct_copy(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*p1).base___tuple_leaf___,
        );
        __tuple_leaf::<4, ElementOfImplWasmOpcode>::construct_copy(
            &raw mut (*this).base___tuple_leaf____,
            &raw const (*p1).base___tuple_leaf____,
        );
        __tuple_leaf::<5, ElementOfImplWasmOpcode>::construct_copy(
            &raw mut (*this).base___tuple_leaf_____,
            &raw const (*p1).base___tuple_leaf_____,
        );
        TupleLeafU8InRangeImpl6::construct_copy(
            &raw mut (*this).base___tuple_leaf______,
            &raw const (*p1).base___tuple_leaf______,
        );
        TupleLeafU8InRangeImpl7::construct_copy(
            &raw mut (*this).base___tuple_leaf_______,
            &raw const (*p1).base___tuple_leaf_______,
        );
        __tuple_leaf::<8, ElementOfImplWasmOpcode>::construct_copy(
            &raw mut (*this).base___tuple_leaf________,
            &raw const (*p1).base___tuple_leaf________,
        );
        TupleLeafU8InRangeImpl9::construct_copy(
            &raw mut (*this).base___tuple_leaf_________,
            &raw const (*p1).base___tuple_leaf_________,
        );
        __tuple_leaf::<10, ArbitraryImplBool>::construct_copy(
            &raw mut (*this).base___tuple_leaf__________,
            &raw const (*p1).base___tuple_leaf__________,
        );
        __tuple_leaf::<11, ElementOfImplWasmOpcode>::construct_copy(
            &raw mut (*this).base___tuple_leaf___________,
            &raw const (*p1).base___tuple_leaf___________,
        );
        __tuple_leaf::<12, ArbitraryImplBool>::construct_copy(
            &raw mut (*this).base___tuple_leaf____________,
            &raw const (*p1).base___tuple_leaf____________,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) =
            __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move(p1 as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
        (*this).base___tuple_leaf_ =
            __tuple_leaf::<1, ElementOfImplWasmOpcode>::new_move(&raw mut (*p1).base___tuple_leaf_);
        TupleLeafU8InRangeImpl2::construct_move(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*p1).base___tuple_leaf__,
        );
        TupleLeafU8InRangeImpl3::construct_move(
            &raw mut (*this).base___tuple_leaf___,
            &raw mut (*p1).base___tuple_leaf___,
        );
        (*this).base___tuple_leaf____ =
            __tuple_leaf::<4, ElementOfImplWasmOpcode>::new_move(&raw mut (*p1).base___tuple_leaf____);
        (*this).base___tuple_leaf_____ =
            __tuple_leaf::<5, ElementOfImplWasmOpcode>::new_move(&raw mut (*p1).base___tuple_leaf_____);
        TupleLeafU8InRangeImpl6::construct_move(
            &raw mut (*this).base___tuple_leaf______,
            &raw mut (*p1).base___tuple_leaf______,
        );
        TupleLeafU8InRangeImpl7::construct_move(
            &raw mut (*this).base___tuple_leaf_______,
            &raw mut (*p1).base___tuple_leaf_______,
        );
        (*this).base___tuple_leaf________ =
            __tuple_leaf::<8, ElementOfImplWasmOpcode>::new_move(&raw mut (*p1).base___tuple_leaf________);
        TupleLeafU8InRangeImpl9::construct_move(
            &raw mut (*this).base___tuple_leaf_________,
            &raw mut (*p1).base___tuple_leaf_________,
        );
        (*this).base___tuple_leaf__________ =
            __tuple_leaf::<10, ArbitraryImplBool>::new_move(&raw mut (*p1).base___tuple_leaf__________);
        (*this).base___tuple_leaf___________ =
            __tuple_leaf::<11, ElementOfImplWasmOpcode>::new_move(&raw mut (*p1).base___tuple_leaf___________);
        (*this).base___tuple_leaf____________ =
            __tuple_leaf::<12, ArbitraryImplBool>::new_move(&raw mut (*p1).base___tuple_leaf____________);
    }
}

impl TupleImplWasmOpcodeElementOfImplSimd128 {
    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) {
        __tuple_leaf::<11, ArbitraryImplBool>::destroy(&raw mut (*this).base___tuple_leaf___________);
        TupleLeafI32InRangeImpl10::destroy(&raw mut (*this).base___tuple_leaf__________);
        __tuple_leaf::<9, AggregateOfImplU8InRangeImpl>::destroy(&raw mut (*this).base___tuple_leaf_________);
        __tuple_leaf::<8, AggregateOfImplU8InRangeImpl>::destroy(&raw mut (*this).base___tuple_leaf________);
        __tuple_leaf::<7, AggregateOfImplU8InRangeImpl>::destroy(&raw mut (*this).base___tuple_leaf_______);
        __tuple_leaf::<6, AggregateOfImplU8InRangeImpl>::destroy(&raw mut (*this).base___tuple_leaf______);
        __tuple_leaf::<5, AggregateOfImplU8InRangeImpl>::destroy(&raw mut (*this).base___tuple_leaf_____);
        __tuple_leaf::<4, AggregateOfImplU8InRangeImpl>::destroy(&raw mut (*this).base___tuple_leaf____);
        __tuple_leaf::<3, AggregateOfImplSimd128DomainSimd128Domain>::destroy(&raw mut (*this).base___tuple_leaf___);
        __tuple_leaf::<2, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::destroy(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
    }

    #[inline]
    pub unsafe fn construct_with___forward_args(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ElementOfImplWasmOpcode,
        __args_3: *mut ElementOfImplWasmOpcode,
        __args_4: *mut ElementOfImplWasmOpcode,
        __args_5: *mut AggregateOfImplSimd128DomainSimd128Domain,
        __args_6: *mut AggregateOfImplU8InRangeImpl,
        __args_7: *mut AggregateOfImplU8InRangeImpl,
        __args_8: *mut AggregateOfImplU8InRangeImpl,
        __args_9: *mut AggregateOfImplU8InRangeImpl,
        __args_10: *mut AggregateOfImplU8InRangeImpl,
        __args_11: *mut AggregateOfImplU8InRangeImpl,
        __args_12: *mut InRangeImpl<i32>,
        __args_13: *mut ArbitraryImplBool,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_t_move(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            __args,
        );
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::construct_with_t_move(
            &raw mut (*this).base___tuple_leaf_,
            __args_3,
        );
        __tuple_leaf::<2, ElementOfImplWasmOpcode>::construct_with_t_move(
            &raw mut (*this).base___tuple_leaf__,
            __args_4,
        );
        __tuple_leaf::<3, AggregateOfImplSimd128DomainSimd128Domain>::construct_with_t(
            &raw mut (*this).base___tuple_leaf___,
            __args_5,
        );
        __tuple_leaf::<4, AggregateOfImplU8InRangeImpl>::construct_with_t(
            &raw mut (*this).base___tuple_leaf____,
            __args_6,
        );
        __tuple_leaf::<5, AggregateOfImplU8InRangeImpl>::construct_with_t(
            &raw mut (*this).base___tuple_leaf_____,
            __args_7,
        );
        __tuple_leaf::<6, AggregateOfImplU8InRangeImpl>::construct_with_t(
            &raw mut (*this).base___tuple_leaf______,
            __args_8,
        );
        __tuple_leaf::<7, AggregateOfImplU8InRangeImpl>::construct_with_t(
            &raw mut (*this).base___tuple_leaf_______,
            __args_9,
        );
        __tuple_leaf::<8, AggregateOfImplU8InRangeImpl>::construct_with_t(
            &raw mut (*this).base___tuple_leaf________,
            __args_10,
        );
        __tuple_leaf::<9, AggregateOfImplU8InRangeImpl>::construct_with_t(
            &raw mut (*this).base___tuple_leaf_________,
            __args_11,
        );
        TupleLeafI32InRangeImpl10::construct_with_t(&raw mut (*this).base___tuple_leaf__________, __args_12);
        (*this).base___tuple_leaf___________ =
            __tuple_leaf::<11, ArbitraryImplBool>::with_t_3::<*mut ArbitraryImplBool>(__args_13);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_copy(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            p1 as *const __tuple_leaf<0, ElementOfImplWasmOpcode>,
        );
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::construct_copy(
            &raw mut (*this).base___tuple_leaf_,
            &raw const (*p1).base___tuple_leaf_,
        );
        __tuple_leaf::<2, ElementOfImplWasmOpcode>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*p1).base___tuple_leaf__,
        );
        __tuple_leaf::<3, AggregateOfImplSimd128DomainSimd128Domain>::construct_copy(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*p1).base___tuple_leaf___,
        );
        __tuple_leaf::<4, AggregateOfImplU8InRangeImpl>::construct_copy(
            &raw mut (*this).base___tuple_leaf____,
            &raw const (*p1).base___tuple_leaf____,
        );
        __tuple_leaf::<5, AggregateOfImplU8InRangeImpl>::construct_copy(
            &raw mut (*this).base___tuple_leaf_____,
            &raw const (*p1).base___tuple_leaf_____,
        );
        __tuple_leaf::<6, AggregateOfImplU8InRangeImpl>::construct_copy(
            &raw mut (*this).base___tuple_leaf______,
            &raw const (*p1).base___tuple_leaf______,
        );
        __tuple_leaf::<7, AggregateOfImplU8InRangeImpl>::construct_copy(
            &raw mut (*this).base___tuple_leaf_______,
            &raw const (*p1).base___tuple_leaf_______,
        );
        __tuple_leaf::<8, AggregateOfImplU8InRangeImpl>::construct_copy(
            &raw mut (*this).base___tuple_leaf________,
            &raw const (*p1).base___tuple_leaf________,
        );
        __tuple_leaf::<9, AggregateOfImplU8InRangeImpl>::construct_copy(
            &raw mut (*this).base___tuple_leaf_________,
            &raw const (*p1).base___tuple_leaf_________,
        );
        TupleLeafI32InRangeImpl10::construct_copy(
            &raw mut (*this).base___tuple_leaf__________,
            &raw const (*p1).base___tuple_leaf__________,
        );
        __tuple_leaf::<11, ArbitraryImplBool>::construct_copy(
            &raw mut (*this).base___tuple_leaf___________,
            &raw const (*p1).base___tuple_leaf___________,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) =
            __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move(p1 as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
        (*this).base___tuple_leaf_ =
            __tuple_leaf::<1, ElementOfImplWasmOpcode>::new_move(&raw mut (*p1).base___tuple_leaf_);
        (*this).base___tuple_leaf__ =
            __tuple_leaf::<2, ElementOfImplWasmOpcode>::new_move(&raw mut (*p1).base___tuple_leaf__);
        __tuple_leaf::<3, AggregateOfImplSimd128DomainSimd128Domain>::construct_move(
            &raw mut (*this).base___tuple_leaf___,
            &raw mut (*p1).base___tuple_leaf___,
        );
        __tuple_leaf::<4, AggregateOfImplU8InRangeImpl>::construct_move(
            &raw mut (*this).base___tuple_leaf____,
            &raw mut (*p1).base___tuple_leaf____,
        );
        __tuple_leaf::<5, AggregateOfImplU8InRangeImpl>::construct_move(
            &raw mut (*this).base___tuple_leaf_____,
            &raw mut (*p1).base___tuple_leaf_____,
        );
        __tuple_leaf::<6, AggregateOfImplU8InRangeImpl>::construct_move(
            &raw mut (*this).base___tuple_leaf______,
            &raw mut (*p1).base___tuple_leaf______,
        );
        __tuple_leaf::<7, AggregateOfImplU8InRangeImpl>::construct_move(
            &raw mut (*this).base___tuple_leaf_______,
            &raw mut (*p1).base___tuple_leaf_______,
        );
        __tuple_leaf::<8, AggregateOfImplU8InRangeImpl>::construct_move(
            &raw mut (*this).base___tuple_leaf________,
            &raw mut (*p1).base___tuple_leaf________,
        );
        __tuple_leaf::<9, AggregateOfImplU8InRangeImpl>::construct_move(
            &raw mut (*this).base___tuple_leaf_________,
            &raw mut (*p1).base___tuple_leaf_________,
        );
        TupleLeafI32InRangeImpl10::construct_move(
            &raw mut (*this).base___tuple_leaf__________,
            &raw mut (*p1).base___tuple_leaf__________,
        );
        (*this).base___tuple_leaf___________ =
            __tuple_leaf::<11, ArbitraryImplBool>::new_move(&raw mut (*p1).base___tuple_leaf___________);
    }
}

impl TupleImplWasmOpcodeElementOfImplWasmOpcode {
    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) {
        __tuple_leaf::<8, ArbitraryImplBool>::destroy(&raw mut (*this).base___tuple_leaf________);
        TupleLeafI32InRangeImpl7::destroy(&raw mut (*this).base___tuple_leaf_______);
        TupleLeafU8InRangeImpl6::destroy(&raw mut (*this).base___tuple_leaf______);
        __tuple_leaf::<5, OneOfImplI32>::destroy(&raw mut (*this).base___tuple_leaf_____);
        __tuple_leaf::<4, AggregateOfImplSimd128DomainSimd128>::destroy(&raw mut (*this).base___tuple_leaf____);
        __tuple_leaf::<3, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf___);
        __tuple_leaf::<2, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::destroy(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
    }

    #[inline]
    pub unsafe fn construct_with___forward_args(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ElementOfImplWasmOpcode,
        __args_3: *mut ElementOfImplWasmOpcode,
        __args_4: *mut ElementOfImplWasmOpcode,
        __args_5: *mut ElementOfImplWasmOpcode,
        __args_6: *mut AggregateOfImplSimd128DomainSimd128,
        __args_7: *mut OneOfImplI32,
        __args_8: *mut InRangeImpl<u8>,
        __args_9: *mut InRangeImpl<i32>,
        __args_10: *mut ArbitraryImplBool,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_t_move(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            __args,
        );
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::construct_with_t_move(
            &raw mut (*this).base___tuple_leaf_,
            __args_3,
        );
        __tuple_leaf::<2, ElementOfImplWasmOpcode>::construct_with_t_move(
            &raw mut (*this).base___tuple_leaf__,
            __args_4,
        );
        __tuple_leaf::<3, ElementOfImplWasmOpcode>::construct_with_t_move(
            &raw mut (*this).base___tuple_leaf___,
            __args_5,
        );
        __tuple_leaf::<4, AggregateOfImplSimd128DomainSimd128>::construct_with_t(
            &raw mut (*this).base___tuple_leaf____,
            __args_6,
        );
        __tuple_leaf::<5, OneOfImplI32>::construct_with_t(&raw mut (*this).base___tuple_leaf_____, __args_7);
        TupleLeafU8InRangeImpl6::construct_with_t(&raw mut (*this).base___tuple_leaf______, __args_8);
        TupleLeafI32InRangeImpl7::construct_with_t(&raw mut (*this).base___tuple_leaf_______, __args_9);
        (*this).base___tuple_leaf________ =
            __tuple_leaf::<8, ArbitraryImplBool>::with_t_3::<*mut ArbitraryImplBool>(__args_10);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_copy(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            p1 as *const __tuple_leaf<0, ElementOfImplWasmOpcode>,
        );
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::construct_copy(
            &raw mut (*this).base___tuple_leaf_,
            &raw const (*p1).base___tuple_leaf_,
        );
        __tuple_leaf::<2, ElementOfImplWasmOpcode>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*p1).base___tuple_leaf__,
        );
        __tuple_leaf::<3, ElementOfImplWasmOpcode>::construct_copy(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*p1).base___tuple_leaf___,
        );
        __tuple_leaf::<4, AggregateOfImplSimd128DomainSimd128>::construct_copy(
            &raw mut (*this).base___tuple_leaf____,
            &raw const (*p1).base___tuple_leaf____,
        );
        __tuple_leaf::<5, OneOfImplI32>::construct_copy(
            &raw mut (*this).base___tuple_leaf_____,
            &raw const (*p1).base___tuple_leaf_____,
        );
        TupleLeafU8InRangeImpl6::construct_copy(
            &raw mut (*this).base___tuple_leaf______,
            &raw const (*p1).base___tuple_leaf______,
        );
        TupleLeafI32InRangeImpl7::construct_copy(
            &raw mut (*this).base___tuple_leaf_______,
            &raw const (*p1).base___tuple_leaf_______,
        );
        __tuple_leaf::<8, ArbitraryImplBool>::construct_copy(
            &raw mut (*this).base___tuple_leaf________,
            &raw const (*p1).base___tuple_leaf________,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) =
            __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move(p1 as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
        (*this).base___tuple_leaf_ =
            __tuple_leaf::<1, ElementOfImplWasmOpcode>::new_move(&raw mut (*p1).base___tuple_leaf_);
        (*this).base___tuple_leaf__ =
            __tuple_leaf::<2, ElementOfImplWasmOpcode>::new_move(&raw mut (*p1).base___tuple_leaf__);
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ElementOfImplWasmOpcode>::new_move(&raw mut (*p1).base___tuple_leaf___);
        __tuple_leaf::<4, AggregateOfImplSimd128DomainSimd128>::construct_move(
            &raw mut (*this).base___tuple_leaf____,
            &raw mut (*p1).base___tuple_leaf____,
        );
        __tuple_leaf::<5, OneOfImplI32>::construct_move(
            &raw mut (*this).base___tuple_leaf_____,
            &raw mut (*p1).base___tuple_leaf_____,
        );
        TupleLeafU8InRangeImpl6::construct_move(
            &raw mut (*this).base___tuple_leaf______,
            &raw mut (*p1).base___tuple_leaf______,
        );
        TupleLeafI32InRangeImpl7::construct_move(
            &raw mut (*this).base___tuple_leaf_______,
            &raw mut (*p1).base___tuple_leaf_______,
        );
        (*this).base___tuple_leaf________ =
            __tuple_leaf::<8, ArbitraryImplBool>::new_move(&raw mut (*p1).base___tuple_leaf________);
    }
}

impl TupleImplDefaultExportKindElementOfImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_leaf::<4, SequenceContainerOfImplStmtSpec>::destroy(&raw mut (*this).base___tuple_leaf____);
        __tuple_leaf::<3, AggregateOfImplThenSettleKind>::destroy_then_export_spec(
            &raw mut (*this).base___tuple_leaf___,
        );
        TupleLeafU8InRangeImpl2::destroy(&raw mut (*this).base___tuple_leaf__);
        TupleLeafDefaultExportKind::destroy(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, SequenceContainerOfImplEdgeSpec>::destroy_7(
            this as *mut __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut SequenceContainerOfImplEdgeSpec,
        __args_3: *mut ElementOfImpl<DefaultExportKind>,
        __args_4: *mut InRangeImpl<u8>,
        __args_5: *mut AggregateOfImplThenSettleKind,
        __args_6: *mut SequenceContainerOfImplStmtSpec,
    ) {
        __tuple_leaf::<0, SequenceContainerOfImplEdgeSpec>::construct_with_t(
            this as *mut __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>,
            __args,
        );
        TupleLeafDefaultExportKind::construct_with_t_move(&raw mut (*this).base___tuple_leaf_, __args_3);
        TupleLeafU8InRangeImpl2::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_4);
        __tuple_leaf::<3, AggregateOfImplThenSettleKind>::construct_with_t(
            &raw mut (*this).base___tuple_leaf___,
            __args_5,
        );
        __tuple_leaf::<4, SequenceContainerOfImplStmtSpec>::construct_with_t(
            &raw mut (*this).base___tuple_leaf____,
            __args_6,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        __tuple_leaf::<0, SequenceContainerOfImplEdgeSpec>::construct_copy(
            this as *mut __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>,
            p1 as *const __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>,
        );
        TupleLeafDefaultExportKind::construct_copy(
            &raw mut (*this).base___tuple_leaf_,
            &raw const (*p1).base___tuple_leaf_,
        );
        TupleLeafU8InRangeImpl2::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*p1).base___tuple_leaf__,
        );
        __tuple_leaf::<3, AggregateOfImplThenSettleKind>::construct_copy(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*p1).base___tuple_leaf___,
        );
        __tuple_leaf::<4, SequenceContainerOfImplStmtSpec>::construct_copy(
            &raw mut (*this).base___tuple_leaf____,
            &raw const (*p1).base___tuple_leaf____,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        __tuple_leaf::<0, SequenceContainerOfImplEdgeSpec>::construct_move(
            this as *mut __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>,
            p1 as *mut __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>,
        );
        (*this).base___tuple_leaf_ = TupleLeafDefaultExportKind::new_move(&raw mut (*p1).base___tuple_leaf_);
        TupleLeafU8InRangeImpl2::construct_move(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*p1).base___tuple_leaf__,
        );
        __tuple_leaf::<3, AggregateOfImplThenSettleKind>::construct_move(
            &raw mut (*this).base___tuple_leaf___,
            &raw mut (*p1).base___tuple_leaf___,
        );
        __tuple_leaf::<4, SequenceContainerOfImplStmtSpec>::construct_move(
            &raw mut (*this).base___tuple_leaf____,
            &raw mut (*p1).base___tuple_leaf____,
        );
    }
}

impl TupleImplElementOfImplCorpusType2U8 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_leaf::<4, ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>::destroy_8(
            &raw mut (*this).base___tuple_leaf____,
        );
        __tuple_leaf::<0, ListU8TupleAllocator>::destroy_8(this as *mut __tuple_leaf<0, ListU8TupleAllocator>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ListU8TupleAllocator,
        __args_3: *mut ElementOfImplCorpusType,
        __args_4: *mut u8,
        __args_5: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
        __args_6: *mut ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
    ) {
        __tuple_leaf::<0, ListU8TupleAllocator>::construct_with_t(
            this as *mut __tuple_leaf<0, ListU8TupleAllocator>,
            __args,
        );
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, usize>::with_t(*__args_3);
        (*this).base___tuple_leaf__ = __tuple_leaf::<2, u8>::with_t(*__args_4);
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, TupleElementOfImplCorpusTypeElementOfImplCorpusType_3>::with_t_2(__args_5);
        __tuple_leaf::<4, ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>::construct_with_t(
            &raw mut (*this).base___tuple_leaf____,
            __args_6,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        __tuple_leaf::<0, ListU8TupleAllocator>::construct_copy(
            this as *mut __tuple_leaf<0, ListU8TupleAllocator>,
            p1 as *const __tuple_leaf<0, ListU8TupleAllocator>,
        );
        (*this).base___tuple_leaf_ = (*p1).base___tuple_leaf_;
        (*this).base___tuple_leaf__ = (*p1).base___tuple_leaf__;
        (*this).base___tuple_leaf___ = (*p1).base___tuple_leaf___;
        __tuple_leaf::<4, ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>::construct_copy(
            &raw mut (*this).base___tuple_leaf____,
            &raw const (*p1).base___tuple_leaf____,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        __tuple_leaf::<0, ListU8TupleAllocator>::construct_move(
            this as *mut __tuple_leaf<0, ListU8TupleAllocator>,
            p1 as *mut __tuple_leaf<0, ListU8TupleAllocator>,
        );
        (*this).base___tuple_leaf_ = (*p1).base___tuple_leaf_;
        (*this).base___tuple_leaf__ = (*p1).base___tuple_leaf__;
        (*this).base___tuple_leaf___ = (*p1).base___tuple_leaf___;
        __tuple_leaf::<4, ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>::construct_move(
            &raw mut (*this).base___tuple_leaf____,
            &raw mut (*p1).base___tuple_leaf____,
        );
    }
}

impl TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeTupleOptional {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleLeafElementOfImplCorpusTypeTupleListOptional4::destroy_9(&raw mut (*this).base___tuple_leaf____);
        TupleLeafU8TupleListOptional::destroy_9(this as *mut TupleLeafU8TupleListOptional);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base___tuple_leaf: TupleLeafU8TupleListOptional::new_2(),
            base___tuple_leaf_: TupleLeafElementOfImplCorpusTypeOptional1::new_3(),
            base___tuple_leaf__: TupleLeafU8Optional2::new(),
            base___tuple_leaf___: TupleLeafElementOfImplCorpusTypeTupleOptional::new_2(),
            base___tuple_leaf____: TupleLeafElementOfImplCorpusTypeTupleListOptional4::new_2(),
        }
    }
}

impl TupleImplSimd128DomainSimd128 {
    #[inline]
    pub unsafe fn destroy_simd128_domain(this: *mut Self) {
        TupleLeafSimd128Domain3::destroy_2(&raw mut (*this).base___tuple_leaf___);
        TupleLeafSimd128Domain2::destroy_2(&raw mut (*this).base___tuple_leaf__);
        TupleLeafSimd128Domain1::destroy_2(&raw mut (*this).base___tuple_leaf_);
        TupleLeafSimd128Domain0::destroy_2(this as *mut TupleLeafSimd128Domain0);
    }
}

impl TupleImplFuzzExtMulPairwiseTreeDomain {
    #[inline]
    pub unsafe fn destroy_simd128_array_aggregate_of_impl(this: *mut Self) {
        __tuple_leaf::<3, ArbitraryImplBool>::destroy(&raw mut (*this).base___tuple_leaf___);
        TupleLeafI32InRangeImpl2::destroy(&raw mut (*this).base___tuple_leaf__);
        TupleLeafFuzzExtMulPairwiseTreeDomain::destroy_2(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, AggregateOfImplSimd128DomainSimd128Domain>::destroy(
            this as *mut __tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>,
        );
    }

    #[inline]
    pub unsafe fn construct_fuzz_ext_mul_pairwise_tree(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut AggregateOfImplSimd128DomainSimd128Domain,
        __args_3: *mut Domain<FuzzExtMulPairwiseTree>,
        __args_4: *mut InRangeImpl<i32>,
        __args_5: *mut ArbitraryImplBool,
    ) {
        __tuple_leaf::<0, AggregateOfImplSimd128DomainSimd128Domain>::construct_with_t(
            this as *mut __tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>,
            __args,
        );
        TupleLeafFuzzExtMulPairwiseTreeDomain::construct_with_t_2(&raw mut (*this).base___tuple_leaf_, __args_3);
        TupleLeafI32InRangeImpl2::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_4);
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ArbitraryImplBool>::with_t_3::<*mut ArbitraryImplBool>(__args_5);
    }

    #[inline]
    pub unsafe fn construct_move_fuzz_ext_mul_pairwise_tree(this: *mut Self, p1: *mut Self) {
        __tuple_leaf::<0, AggregateOfImplSimd128DomainSimd128Domain>::construct_move(
            this as *mut __tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>,
            p1 as *mut __tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>,
        );
        TupleLeafFuzzExtMulPairwiseTreeDomain::construct_move_tuple_leaf(
            &raw mut (*this).base___tuple_leaf_,
            &raw mut (*p1).base___tuple_leaf_,
        );
        TupleLeafI32InRangeImpl2::construct_move(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*p1).base___tuple_leaf__,
        );
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ArbitraryImplBool>::new_move(&raw mut (*p1).base___tuple_leaf___);
    }
}

impl TupleImplWasmOpcodeElementOfImplFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_wasm_opcode_element_of_impl(this: *mut Self) {
        TupleLeafFuzzBinopOp::destroy(&raw mut (*this).base___tuple_leaf___);
        TupleLeafSimd128Domain2::destroy_2(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::destroy(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
    }

    #[inline]
    pub unsafe fn construct_wasm_opcode(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ElementOfImplWasmOpcode,
        __args_3: *mut ElementOfImplWasmOpcode,
        __args_4: *mut Domain<Simd128>,
        __args_5: *mut FilterImpl<VectorFuzzBinopOpAllocator>,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_t_move(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            __args,
        );
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::construct_with_t_move(
            &raw mut (*this).base___tuple_leaf_,
            __args_3,
        );
        TupleLeafSimd128Domain2::construct_with_t_2(&raw mut (*this).base___tuple_leaf__, __args_4);
        TupleLeafFuzzBinopOp::construct_with_t(&raw mut (*this).base___tuple_leaf___, __args_5);
    }

    #[inline]
    pub unsafe fn construct_copy_wasm_opcode(this: *mut Self, p1: *const Self) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_copy(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            p1 as *const __tuple_leaf<0, ElementOfImplWasmOpcode>,
        );
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::construct_copy(
            &raw mut (*this).base___tuple_leaf_,
            &raw const (*p1).base___tuple_leaf_,
        );
        TupleLeafSimd128Domain2::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*p1).base___tuple_leaf__,
        );
        TupleLeafFuzzBinopOp::construct_copy_3(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*p1).base___tuple_leaf___,
        );
    }

    #[inline]
    pub unsafe fn construct_move_wasm_opcode(this: *mut Self, p1: *mut Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) =
            __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move(p1 as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
        (*this).base___tuple_leaf_ =
            __tuple_leaf::<1, ElementOfImplWasmOpcode>::new_move(&raw mut (*p1).base___tuple_leaf_);
        TupleLeafSimd128Domain2::construct_move_tuple_leaf(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*p1).base___tuple_leaf__,
        );
        TupleLeafFuzzBinopOp::construct_move_3(
            &raw mut (*this).base___tuple_leaf___,
            &raw mut (*p1).base___tuple_leaf___,
        );
    }
}

impl TupleImplWasmOpcodeFuzzBinopOpFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        __tuple_leaf::<3, VectorFuzzBinopOpAllocator>::destroy(&raw mut (*this).base___tuple_leaf___);
    }

    #[inline]
    pub unsafe fn with_forward_args_wasm_opcode(
        p1: __forward_args,
        __args: WasmOpcode,
        __args_3: WasmOpcode,
        __args_4: Simd128,
        __args_5: *mut VectorFuzzBinopOpAllocator,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, u32>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, u32>::with_t(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, Simd128>::with_t(__args_4),
            base___tuple_leaf___: __tuple_leaf::<3, VectorFuzzBinopOpAllocator>::with_t_3::<
                *mut VectorFuzzBinopOpAllocator,
            >(__args_5),
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*p1).base___tuple_leaf,
            base___tuple_leaf_: (*p1).base___tuple_leaf_,
            base___tuple_leaf__: (*p1).base___tuple_leaf__,
            base___tuple_leaf___: __tuple_leaf::<3, VectorFuzzBinopOpAllocator>::new_move(
                &raw mut (*p1).base___tuple_leaf___,
            ),
        }
    }
}

impl TupleImplFnMapImpl {
    #[inline]
    pub unsafe fn destroy_value(this: *mut Self) {
        __tuple_leaf::<2, MapImplStringMap>::destroy_5(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, MapImplValueVector>::destroy_fn_map_impl(&raw mut (*this).base___tuple_leaf_);
        TupleLeafValueDomain0::destroy(this as *mut TupleLeafValueDomain0);
    }

    #[inline]
    pub unsafe fn construct_with_forward_args_value(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut Domain<Value>,
        __args_3: *mut MapImplValueVector,
        __args_4: *mut MapImplStringMap,
    ) {
        TupleLeafValueDomain0::construct_with_t_2(this as *mut TupleLeafValueDomain0, __args);
        __tuple_leaf::<1, MapImplValueVector>::construct_with_t(&raw mut (*this).base___tuple_leaf_, __args_3);
        __tuple_leaf::<2, MapImplStringMap>::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_4);
    }

    #[inline]
    pub unsafe fn construct_move_value(this: *mut Self, p1: *mut Self) {
        TupleLeafValueDomain0::construct_move_tuple_leaf(
            this as *mut TupleLeafValueDomain0,
            p1 as *mut TupleLeafValueDomain0,
        );
        __tuple_leaf::<1, MapImplValueVector>::construct_move(
            &raw mut (*this).base___tuple_leaf_,
            &raw mut (*p1).base___tuple_leaf_,
        );
        __tuple_leaf::<2, MapImplStringMap>::construct_move(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*p1).base___tuple_leaf__,
        );
    }
}

impl TupleImplSimd128DomainIntegerSequence {
    #[inline]
    pub unsafe fn destroy_simd128(this: *mut Self) {
        TupleLeafSimd128Domain2::destroy_2(&raw mut (*this).base___tuple_leaf__);
        TupleLeafSimd128Domain1::destroy_2(&raw mut (*this).base___tuple_leaf_);
        TupleLeafSimd128Domain0::destroy_2(this as *mut TupleLeafSimd128Domain0);
    }

    #[inline]
    pub unsafe fn construct_with_forward_args_simd128(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut Domain<Simd128>,
        __args_3: *mut Domain<Simd128>,
        __args_4: *mut Domain<Simd128>,
    ) {
        TupleLeafSimd128Domain0::construct_with_t_2(this as *mut TupleLeafSimd128Domain0, __args);
        TupleLeafSimd128Domain1::construct_with_t_2(&raw mut (*this).base___tuple_leaf_, __args_3);
        TupleLeafSimd128Domain2::construct_with_t_2(&raw mut (*this).base___tuple_leaf__, __args_4);
    }

    #[inline]
    pub unsafe fn construct_move_simd128(this: *mut Self, p1: *mut Self) {
        TupleLeafSimd128Domain0::construct_move_tuple_leaf(
            this as *mut TupleLeafSimd128Domain0,
            p1 as *mut TupleLeafSimd128Domain0,
        );
        TupleLeafSimd128Domain1::construct_move_tuple_leaf(
            &raw mut (*this).base___tuple_leaf_,
            &raw mut (*p1).base___tuple_leaf_,
        );
        TupleLeafSimd128Domain2::construct_move_tuple_leaf(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*p1).base___tuple_leaf__,
        );
    }
}

impl TupleImplStructTypeAggregateOfImpl {
    #[inline]
    pub unsafe fn destroy_function_type(this: *mut Self) {
        __tuple_leaf::<2, AggregateOfImplFieldTypeAggregateOfImpl>::destroy_array_type(
            &raw mut (*this).base___tuple_leaf__,
        );
        __tuple_leaf::<1, AggregateOfImplFieldTypeVectorSequenceContainerOfImpl>::destroy(
            &raw mut (*this).base___tuple_leaf_,
        );
        __tuple_leaf::<0, AggregateOfImplValType>::destroy_function_type(
            this as *mut __tuple_leaf<0, AggregateOfImplValType>,
        );
    }
}

impl TupleImplFloat32DomainFloat32 {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        TupleLeafFloat32_2::destroy_2(&raw mut (*this).base___tuple_leaf__);
        TupleLeafFloat32_1::destroy_2(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::destroy(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
    }

    #[inline]
    pub unsafe fn construct_with_forward_args_wasm_opcode(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ElementOfImplWasmOpcode,
        __args_3: *mut Domain<Float32>,
        __args_4: *mut Domain<Float32>,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_t_move(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            __args,
        );
        TupleLeafFloat32_1::construct_with_t_2(&raw mut (*this).base___tuple_leaf_, __args_3);
        TupleLeafFloat32_2::construct_with_t_2(&raw mut (*this).base___tuple_leaf__, __args_4);
    }
}

impl TupleImplSyntheticModuleKindVectorSequenceContainerOfImpl {
    #[inline]
    pub unsafe fn destroy_source_module_spec(this: *mut Self) {
        __tuple_leaf::<2, SequenceContainerOfImplDriverActionSpec>::destroy_7(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, SequenceContainerOfImplSyntheticModuleKind>::destroy(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, SequenceContainerOfImplSourceModuleSpec>::destroy_6(
            this as *mut __tuple_leaf<0, SequenceContainerOfImplSourceModuleSpec>,
        );
    }
}

impl TupleImplElementOfImplCorpusTypeListU8 {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list(this: *mut Self) {
        __tuple_leaf::<2, ListElementOfImplCorpusTypeTupleAllocatorU8>::destroy_8(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, ListElementOfImplCorpusTypeAllocator>::destroy_8(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, ListU8TupleListTupleAllocator>::destroy(
            this as *mut __tuple_leaf<0, ListU8TupleListTupleAllocator>,
        );
    }
}

impl TupleImplElementOfImplCorpusTypeListOptional {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_optional(this: *mut Self) {
        TupleLeafElementOfImplCorpusTypeTupleListOptional2::destroy_9(&raw mut (*this).base___tuple_leaf__);
        TupleLeafElementOfImplCorpusTypeListOptional::destroy_9(&raw mut (*this).base___tuple_leaf_);
        TupleLeafU8TupleListTupleListOptional::destroy(this as *mut TupleLeafU8TupleListTupleListOptional);
    }
}

impl TupleImplSimd128DomainUsize {
    #[inline]
    pub unsafe fn destroy_simd128(this: *mut Self) {
        TupleLeafSimd128Domain1::destroy_2(&raw mut (*this).base___tuple_leaf_);
        TupleLeafSimd128Domain0::destroy_2(this as *mut TupleLeafSimd128Domain0);
    }

    #[inline]
    pub unsafe fn construct_move_simd128(this: *mut Self, p1: *mut Self) {
        TupleLeafSimd128Domain0::construct_move_tuple_leaf(
            this as *mut TupleLeafSimd128Domain0,
            p1 as *mut TupleLeafSimd128Domain0,
        );
        TupleLeafSimd128Domain1::construct_move_tuple_leaf(
            &raw mut (*this).base___tuple_leaf_,
            &raw mut (*p1).base___tuple_leaf_,
        );
    }
}

impl __tuple_impl<AggregateOfImplValueType, MapImplNullability> {
    #[inline]
    pub unsafe fn destroy_num_type(this: *mut Self) {
        __tuple_leaf::<1, MapImplNullability>::destroy(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, AggregateOfImplValueType>::destroy_num_type(
            this as *mut __tuple_leaf<0, AggregateOfImplValueType>,
        );
    }
}

impl __tuple_impl<AggregateOfImplSubType, AggregateOfImplSubType> {
    #[inline]
    pub unsafe fn destroy_recursion_group(this: *mut Self) {
        __tuple_leaf::<1, AggregateOfImplSubType>::destroy_3(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, AggregateOfImplSubType>::destroy_3(this as *mut __tuple_leaf<0, AggregateOfImplSubType>);
    }
}

impl TupleImplFloat32DomainIntegerSequence {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        TupleLeafFloat32_1::destroy_2(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::destroy(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
    }

    #[inline]
    pub unsafe fn construct_with_forward_args_float32(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ElementOfImplWasmOpcode,
        __args_3: *mut Domain<Float32>,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_t_move(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            __args,
        );
        TupleLeafFloat32_1::construct_with_t_2(&raw mut (*this).base___tuple_leaf_, __args_3);
    }

    #[inline]
    pub unsafe fn construct_move_wasm_opcode(this: *mut Self, p1: *mut Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) =
            __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move(p1 as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
        TupleLeafFloat32_1::construct_move_tuple_leaf(
            &raw mut (*this).base___tuple_leaf_,
            &raw mut (*p1).base___tuple_leaf_,
        );
    }
}

impl __tuple_impl<MapImplNumTypeVariant, MapImplNumType> {
    #[inline]
    pub unsafe fn destroy_constructor_of_closure(this: *mut Self) {
        __tuple_leaf::<1, MapImplNumType>::destroy_constructor_of_closure(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, MapImplNumTypeVariant>::destroy(this as *mut __tuple_leaf<0, MapImplNumTypeVariant>);
    }
}

impl TupleImplBoolElementOfImpl {
    #[inline]
    pub unsafe fn destroy_sub_type(this: *mut Self) {
        TupleLeafBoolElementOfImpl::destroy(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, SequenceContainerOfImplConstructorOfClosureSubType>::destroy_sub_type(
            this as *mut __tuple_leaf<0, SequenceContainerOfImplConstructorOfClosureSubType>,
        );
    }
}

impl TupleImplGtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleLeafPath::destroy(this as *mut TupleLeafPath); }

    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: *mut ParamGenerator<path>,
        __args_3: *mut GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure,
    ) -> Self {
        let this = Self { base: TupleLeafPath::with_t_move(__args), _of: std::marker::PhantomData };
        _ = TupleLeafTrue::<1, GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure>::new::<
            *mut GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure,
        >(__args_3);
        this
    }
}

impl TupleImplMachineRepresentationParamGeneratorCartesianProductHolder {
    #[inline]
    pub unsafe fn destroy_machine_representation(this: *mut Self) {
        __tuple_leaf::<1, CartesianProductHolderWriteBarrierKind>::destroy_machine_representation(
            &raw mut (*this).base___tuple_leaf_,
        );
        TupleLeafMachineRepresentationParamGenerator::destroy(
            this as *mut TupleLeafMachineRepresentationParamGenerator,
        );
    }

    #[inline]
    pub unsafe fn new_move_machine_representation(p1: *mut Self) -> Self {
        Self {
            base___tuple_leaf: TupleLeafMachineRepresentationParamGenerator::new_move_2(
                p1 as *mut TupleLeafMachineRepresentationParamGenerator,
            ),
            base___tuple_leaf_: __tuple_leaf::<1, CartesianProductHolderWriteBarrierKind>::new_move(
                &raw mut (*p1).base___tuple_leaf_,
            ),
        }
    }
}

impl TupleImplIntegerSequence<AggregateOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn destroy_field_type_aggregate_of_impl(this: *mut Self) {
        __tuple_leaf::<0, AggregateOfImplConstructorOfClosure>::destroy_field_type(
            this as *mut __tuple_leaf<0, AggregateOfImplConstructorOfClosure>,
        );
    }
}

impl TupleImplIntegerSequence<AggregateOfImplValueType> {
    #[inline]
    pub unsafe fn destroy_num_type(this: *mut Self) {
        __tuple_leaf::<0, AggregateOfImplValueType>::destroy_num_type(
            this as *mut __tuple_leaf<0, AggregateOfImplValueType>,
        );
    }
}

impl TupleImplIntegerSequence<MapImplValue> {
    #[inline]
    pub unsafe fn destroy_fn(this: *mut Self) {
        __tuple_leaf::<0, MapImplValue>::destroy_5(this as *mut __tuple_leaf<0, MapImplValue>);
    }
}

impl TupleImplIntegerSequence<OneOfImplFlag> {
    #[inline]
    pub unsafe fn destroy_flag(this: *mut Self) {
        __tuple_leaf::<0, OneOfImplFlag>::destroy_flag(this as *mut __tuple_leaf<0, OneOfImplFlag>);
    }
}

impl TupleImplIntegerSequence<SequenceContainerOfImplFieldType> {
    #[inline]
    pub unsafe fn destroy_field_type_vector_sequence_container_of_impl(this: *mut Self) {
        __tuple_leaf::<0, SequenceContainerOfImplFieldType>::destroy_7(
            this as *mut __tuple_leaf<0, SequenceContainerOfImplFieldType>,
        );
    }
}

impl TupleImplIntegerSequence<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        __tuple_leaf::<0, ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>::destroy_8(
            this as *mut __tuple_leaf<0, ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
        );
    }
}

impl TupleImplIntegerSequenceTuple {
    #[inline]
    pub unsafe fn destroy_tuple(this: *mut Self) {
        TupleLeafTupleVariantTupleVariantTupleListOptional::destroy_9(
            this as *mut TupleLeafTupleVariantTupleVariantTupleListOptional,
        );
    }
}

impl TupleImplIntegerSequenceU8TupleListTupleListTupleOptional {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple_optional(this: *mut Self) {
        TupleLeafU8TupleListTupleListTupleOptional::destroy_u8_tuple_list_tuple_list_tuple_optional(
            this as *mut TupleLeafU8TupleListTupleListTupleOptional,
        );
    }
}

impl TupleImplIntegerSequence<TupleElementOfImplCorpusTypeListU8> {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple(this: *mut Self) {
        __tuple_leaf::<0, TupleElementOfImplCorpusTypeListU8>::destroy_u8_tuple_list_tuple_list_tuple(
            this as *mut __tuple_leaf<0, TupleElementOfImplCorpusTypeListU8>,
        );
    }
}

impl TupleImplIntegerSequence<VectorModuleAllocator> {
    #[inline]
    pub unsafe fn destroy_module(this: *mut Self) {
        __tuple_leaf::<0, VectorModuleAllocator>::destroy_module(this as *mut __tuple_leaf<0, VectorModuleAllocator>);
    }
}

impl __tuple_impl_3<optional<u8>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base___tuple_leaf: TupleLeafU8Optional0::new(),
            base___tuple_leaf_: TupleLeafU8Optional1::new(),
            base___tuple_leaf__: TupleLeafU8Optional2::new(),
            base___tuple_leaf___: TupleLeafU8Optional3::new(),
            base___tuple_leaf____: TupleLeafU8Optional4::new(),
            base___tuple_leaf_____: TupleLeafU8Optional5::new(),
            base___tuple_leaf______: TupleLeafU8Optional6::new(),
            base___tuple_leaf_______: TupleLeafU8Optional7::new(),
            base___tuple_leaf________: TupleLeafU8Optional8::new(),
            base___tuple_leaf_________: TupleLeafU8Optional9::new(),
            base___tuple_leaf__________: TupleLeafU8Optional10::new(),
            base___tuple_leaf___________: TupleLeafU8Optional11::new(),
            base___tuple_leaf____________: TupleLeafU8Optional12::new(),
            base___tuple_leaf_____________: TupleLeafU8Optional13::new(),
            base___tuple_leaf______________: TupleLeafU8Optional14::new(),
            base___tuple_leaf_______________: TupleLeafU8Optional15::new(),
        }
    }
}

impl TupleImplElementOfImplCorpusTypeOptionalCopyableAnyTupleOptional {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut TupleLeafElementOfImplCorpusTypeOptional0) = TupleLeafElementOfImplCorpusTypeOptional0::new_3();
        (*this).base___tuple_leaf_ = TupleLeafElementOfImplCorpusTypeOptional1::new_3();
        (*this).base___tuple_leaf__ = TupleLeafElementOfImplCorpusTypeOptional2::new_3();
        TupleLeafCopyableAnyTupleOptional3::construct_2(&raw mut (*this).base___tuple_leaf___);
        (*this).base___tuple_leaf____ = __tuple_leaf::<4, OptionalU8Array>::new_2();
        (*this).base___tuple_leaf_____ = __tuple_leaf::<5, OptionalU8Array>::new_2();
        (*this).base___tuple_leaf______ = __tuple_leaf::<6, OptionalU8Array>::new_2();
        (*this).base___tuple_leaf_______ = __tuple_leaf::<7, OptionalU8Array>::new_2();
        (*this).base___tuple_leaf________ = __tuple_leaf::<8, OptionalU8Array>::new_2();
        (*this).base___tuple_leaf_________ = __tuple_leaf::<9, OptionalU8Array>::new_2();
        (*this).base___tuple_leaf__________ = TupleLeafI32Optional10::new_4();
        (*this).base___tuple_leaf___________ = TupleLeafBoolOptional11::new_6();
    }
}

impl TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeOptional {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut TupleLeafElementOfImplCorpusTypeOptional0) = TupleLeafElementOfImplCorpusTypeOptional0::new_3();
        (*this).base___tuple_leaf_ = TupleLeafElementOfImplCorpusTypeOptional1::new_3();
        (*this).base___tuple_leaf__ = TupleLeafElementOfImplCorpusTypeOptional2::new_3();
        (*this).base___tuple_leaf___ = TupleLeafElementOfImplCorpusTypeOptional3::new_3();
        (*this).base___tuple_leaf____ = __tuple_leaf::<4, OptionalCopyableAnyTupleCopyableAny>::new_2();
        (*this).base___tuple_leaf_____ = TupleLeafElementOfImplCorpusTypeVariantOptional::new_2();
        (*this).base___tuple_leaf______ = TupleLeafU8Optional6::new();
        (*this).base___tuple_leaf_______ = TupleLeafI32Optional7::new_4();
        (*this).base___tuple_leaf________ = TupleLeafBoolOptional8::new_6();
    }
}

impl TupleImplCopyableAnyOptional2CopyableAnyTupleOptional {
    #[inline]
    pub unsafe fn new_usize() -> Self {
        let mut this = Self {
            base___tuple_leaf: rt::room!(TupleLeafCopyableAnyTupleOptional0),
            base___tuple_leaf_: rt::room!(TupleLeafCopyableAnyOptional1),
            base___tuple_leaf__: rt::room!(TupleLeafI32Optional2),
            base___tuple_leaf___: rt::room!(TupleLeafBoolOptional3),
        };
        TupleLeafCopyableAnyTupleOptional0::construct_2(&raw mut this as *mut TupleLeafCopyableAnyTupleOptional0);
        this.base___tuple_leaf_ = TupleLeafCopyableAnyOptional1::new_2();
        this.base___tuple_leaf__ = TupleLeafI32Optional2::new_4();
        this.base___tuple_leaf___ = TupleLeafBoolOptional3::new_6();
        this
    }
}

impl TupleImplBoolOptional {
    #[inline]
    pub unsafe fn new_usize() -> Self {
        let mut this = Self {
            base___tuple_leaf: rt::room!(TupleLeafElementOfImplCorpusTypeTupleVariantTupleVariantOptional),
            base___tuple_leaf_: rt::room!(TupleLeafBoolOptional1),
        };
        TupleLeafElementOfImplCorpusTypeTupleVariantTupleVariantOptional::construct_2(
            &raw mut this as *mut TupleLeafElementOfImplCorpusTypeTupleVariantTupleVariantOptional,
        );
        this.base___tuple_leaf_ = TupleLeafBoolOptional1::new_6();
        this
    }
}

impl TupleImplElementOfImplCorpusTypeU8 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_3: ElementOfImplCorpusType,
        __args_4: u8,
        __args_5: u8,
        __args_6: ElementOfImplCorpusType,
        __args_7: ElementOfImplCorpusType,
        __args_8: u8,
        __args_9: u8,
        __args_10: ElementOfImplCorpusType,
        __args_11: u8,
        __args_12: bool,
        __args_13: ElementOfImplCorpusType,
        __args_14: bool,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, usize>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, usize>::with_t(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, u8>::with_t(__args_4),
            base___tuple_leaf___: __tuple_leaf::<3, u8>::with_t(__args_5),
            base___tuple_leaf____: __tuple_leaf::<4, ElementOfImplCorpusType>::with_t(__args_6),
            base___tuple_leaf_____: __tuple_leaf::<5, ElementOfImplCorpusType>::with_t(__args_7),
            base___tuple_leaf______: __tuple_leaf::<6, u8>::with_t(__args_8),
            base___tuple_leaf_______: __tuple_leaf::<7, u8>::with_t(__args_9),
            base___tuple_leaf________: __tuple_leaf::<8, ElementOfImplCorpusType>::with_t(__args_10),
            base___tuple_leaf_________: __tuple_leaf::<9, u8>::with_t(__args_11),
            base___tuple_leaf__________: __tuple_leaf::<10, bool>::with_t(__args_12),
            base___tuple_leaf___________: __tuple_leaf::<11, ElementOfImplCorpusType>::with_t(__args_13),
            base___tuple_leaf____________: __tuple_leaf::<12, bool>::with_t(__args_14),
        }
    }
}

impl TupleImplElementOfImplCorpusTypeU8ArrayCopyableAny {
    #[inline]
    pub unsafe fn construct_with___forward_args(
        this: *mut Self,
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_3: ElementOfImplCorpusType,
        __args_4: ElementOfImplCorpusType,
        __args_5: *mut TupleCopyableAnyCopyableAnyCopyableAny_2,
        __args_6: *mut array<u8, 16>,
        __args_7: *mut array<u8, 16>,
        __args_8: *mut array<u8, 16>,
        __args_9: *mut array<u8, 16>,
        __args_10: *mut array<u8, 16>,
        __args_11: *mut array<u8, 16>,
        __args_12: *mut i32,
        __args_13: *mut bool,
    ) {
        *(this as *mut __tuple_leaf<0, usize>) = __tuple_leaf::<0, usize>::with_t(__args);
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, usize>::with_t(__args_3);
        (*this).base___tuple_leaf__ = __tuple_leaf::<2, usize>::with_t(__args_4);
        __tuple_leaf::<3, TupleCopyableAnyCopyableAnyCopyableAny_2>::construct_with_t_move(
            &raw mut (*this).base___tuple_leaf___,
            __args_5,
        );
        (*this).base___tuple_leaf____ = TupleLeafU8Array4U8::with_t(*__args_6);
        (*this).base___tuple_leaf_____ = TupleLeafU8Array5U8::with_t(*__args_7);
        (*this).base___tuple_leaf______ = TupleLeafU8Array6U8::with_t(*__args_8);
        (*this).base___tuple_leaf_______ = TupleLeafU8Array7U8::with_t(*__args_9);
        (*this).base___tuple_leaf________ = TupleLeafU8Array8U8::with_t(*__args_10);
        (*this).base___tuple_leaf_________ = TupleLeafU8Array9U8::with_t(*__args_11);
        (*this).base___tuple_leaf__________ = __tuple_leaf::<10, i32>::with_t(*__args_12);
        (*this).base___tuple_leaf___________ = __tuple_leaf::<11, bool>::with_t(*__args_13);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut __tuple_leaf<0, usize>) = (*p1).base___tuple_leaf;
        (*this).base___tuple_leaf_ = (*p1).base___tuple_leaf_;
        (*this).base___tuple_leaf__ = (*p1).base___tuple_leaf__;
        (*this).base___tuple_leaf___ = __tuple_leaf::<3, TupleCopyableAnyCopyableAnyCopyableAny_2>::new_copy(
            &raw const (*p1).base___tuple_leaf___,
        );
        (*this).base___tuple_leaf____ = (*p1).base___tuple_leaf____;
        (*this).base___tuple_leaf_____ = (*p1).base___tuple_leaf_____;
        (*this).base___tuple_leaf______ = (*p1).base___tuple_leaf______;
        (*this).base___tuple_leaf_______ = (*p1).base___tuple_leaf_______;
        (*this).base___tuple_leaf________ = (*p1).base___tuple_leaf________;
        (*this).base___tuple_leaf_________ = (*p1).base___tuple_leaf_________;
        (*this).base___tuple_leaf__________ = (*p1).base___tuple_leaf__________;
        (*this).base___tuple_leaf___________ = (*p1).base___tuple_leaf___________;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut __tuple_leaf<0, usize>) = (*p1).base___tuple_leaf;
        (*this).base___tuple_leaf_ = (*p1).base___tuple_leaf_;
        (*this).base___tuple_leaf__ = (*p1).base___tuple_leaf__;
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, TupleCopyableAnyCopyableAnyCopyableAny_2>::new_move(&raw mut (*p1).base___tuple_leaf___);
        (*this).base___tuple_leaf____ = (*p1).base___tuple_leaf____;
        (*this).base___tuple_leaf_____ = (*p1).base___tuple_leaf_____;
        (*this).base___tuple_leaf______ = (*p1).base___tuple_leaf______;
        (*this).base___tuple_leaf_______ = (*p1).base___tuple_leaf_______;
        (*this).base___tuple_leaf________ = (*p1).base___tuple_leaf________;
        (*this).base___tuple_leaf_________ = (*p1).base___tuple_leaf_________;
        (*this).base___tuple_leaf__________ = (*p1).base___tuple_leaf__________;
        (*this).base___tuple_leaf___________ = (*p1).base___tuple_leaf___________;
    }
}

impl TupleImplWasmOpcodeSimd128Simd128 {
    #[inline]
    pub unsafe fn construct_with___forward_args(
        this: *mut Self,
        p1: __forward_args,
        __args: WasmOpcode,
        __args_3: WasmOpcode,
        __args_4: WasmOpcode,
        __args_5: *mut array<Simd128, 4>,
        __args_6: array<u8, 16>,
        __args_7: array<u8, 16>,
        __args_8: array<u8, 16>,
        __args_9: array<u8, 16>,
        __args_10: array<u8, 16>,
        __args_11: array<u8, 16>,
        __args_12: i32,
        __args_13: bool,
    ) {
        *(this as *mut __tuple_leaf<0, u32>) = __tuple_leaf::<0, u32>::with_t(__args);
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, u32>::with_t(__args_3);
        (*this).base___tuple_leaf__ = __tuple_leaf::<2, u32>::with_t(__args_4);
        TupleLeafSimd128Array3Simd128::construct_with_t_move_2(&raw mut (*this).base___tuple_leaf___, __args_5);
        (*this).base___tuple_leaf____ = TupleLeafU8Array4U8::with_t(__args_6);
        (*this).base___tuple_leaf_____ = TupleLeafU8Array5U8::with_t(__args_7);
        (*this).base___tuple_leaf______ = TupleLeafU8Array6U8::with_t(__args_8);
        (*this).base___tuple_leaf_______ = TupleLeafU8Array7U8::with_t(__args_9);
        (*this).base___tuple_leaf________ = TupleLeafU8Array8U8::with_t(__args_10);
        (*this).base___tuple_leaf_________ = TupleLeafU8Array9U8::with_t(__args_11);
        (*this).base___tuple_leaf__________ = __tuple_leaf::<10, i32>::with_t(__args_12);
        (*this).base___tuple_leaf___________ = __tuple_leaf::<11, bool>::with_t(__args_13);
    }
}

impl TupleImplElementOfImplCorpusTypeIntegerSequenceCopyableAny {
    #[inline]
    pub unsafe fn new_element_of_impl_corpus_type(
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_3: ElementOfImplCorpusType,
        __args_4: ElementOfImplCorpusType,
        __args_5: ElementOfImplCorpusType,
        __args_6: *mut tuple_2<CopyableAny, CopyableAny>,
        __args_7: *mut VariantI32,
        __args_8: *mut u8,
        __args_9: *mut i32,
        __args_10: *mut bool,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, usize>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, usize>::with_t(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, usize>::with_t(__args_4),
            base___tuple_leaf___: __tuple_leaf::<3, ElementOfImplCorpusType>::with_t(__args_5),
            base___tuple_leaf____: TupleLeafCopyableAnyTuple4CopyableAny::with_t_3::<
                *mut tuple_2<CopyableAny, CopyableAny>,
            >(__args_6),
            base___tuple_leaf_____: __tuple_leaf::<5, VariantI32>::with_t(*__args_7),
            base___tuple_leaf______: __tuple_leaf::<6, u8>::with_t(*__args_8),
            base___tuple_leaf_______: __tuple_leaf::<7, i32>::with_t(*__args_9),
            base___tuple_leaf________: __tuple_leaf::<8, bool>::with_t(*__args_10),
        }
    }

    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self {
            base___tuple_leaf: (*p1).base___tuple_leaf,
            base___tuple_leaf_: (*p1).base___tuple_leaf_,
            base___tuple_leaf__: (*p1).base___tuple_leaf__,
            base___tuple_leaf___: (*p1).base___tuple_leaf___,
            base___tuple_leaf____: TupleLeafCopyableAnyTuple4CopyableAny::new_copy(
                &raw const (*p1).base___tuple_leaf____,
            ),
            base___tuple_leaf_____: (*p1).base___tuple_leaf_____,
            base___tuple_leaf______: (*p1).base___tuple_leaf______,
            base___tuple_leaf_______: (*p1).base___tuple_leaf_______,
            base___tuple_leaf________: (*p1).base___tuple_leaf________,
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*p1).base___tuple_leaf,
            base___tuple_leaf_: (*p1).base___tuple_leaf_,
            base___tuple_leaf__: (*p1).base___tuple_leaf__,
            base___tuple_leaf___: (*p1).base___tuple_leaf___,
            base___tuple_leaf____: TupleLeafCopyableAnyTuple4CopyableAny::new_move(
                &raw mut (*p1).base___tuple_leaf____,
            ),
            base___tuple_leaf_____: (*p1).base___tuple_leaf_____,
            base___tuple_leaf______: (*p1).base___tuple_leaf______,
            base___tuple_leaf_______: (*p1).base___tuple_leaf_______,
            base___tuple_leaf________: (*p1).base___tuple_leaf________,
        }
    }
}

impl TupleImplWasmOpcodeWasmOpcodeSimd128 {
    #[inline]
    pub unsafe fn new_wasm_opcode(
        p1: __forward_args,
        __args: WasmOpcode,
        __args_3: WasmOpcode,
        __args_4: WasmOpcode,
        __args_5: WasmOpcode,
        __args_6: *mut array<Simd128, 2>,
        __args_7: i32,
        __args_8: u8,
        __args_9: i32,
        __args_10: bool,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, u32>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, u32>::with_t(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, u32>::with_t(__args_4),
            base___tuple_leaf___: __tuple_leaf::<3, u32>::with_t(__args_5),
            base___tuple_leaf____: TupleLeafSimd128Array4Simd128::with_t_2(__args_6),
            base___tuple_leaf_____: __tuple_leaf::<5, i32>::with_t(__args_7),
            base___tuple_leaf______: __tuple_leaf::<6, u8>::with_t(__args_8),
            base___tuple_leaf_______: __tuple_leaf::<7, i32>::with_t(__args_9),
            base___tuple_leaf________: __tuple_leaf::<8, bool>::with_t(__args_10),
        }
    }
}

impl TupleImplI32ArbitraryImplBool {
    #[inline]
    pub unsafe fn construct_i32_arbitrary_impl(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ArbitraryImpl<i32>,
        __args_3: *mut ArbitraryImpl<i32>,
        __args_4: *mut SequenceContainerOfImplU8,
        __args_5: *mut ArbitraryImplBool,
    ) {
        TupleLeafI32ArbitraryImpl0::construct_with_t_move(this as *mut TupleLeafI32ArbitraryImpl0, __args);
        TupleLeafI32ArbitraryImpl1::construct_with_t_move(&raw mut (*this).base___tuple_leaf_, __args_3);
        __tuple_leaf::<2, SequenceContainerOfImplU8>::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_4);
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ArbitraryImplBool>::with_t_3::<*mut ArbitraryImplBool>(__args_5);
    }

    #[inline]
    pub unsafe fn construct_move_i32(this: *mut Self, p1: *mut Self) {
        *(this as *mut TupleLeafI32ArbitraryImpl0) =
            TupleLeafI32ArbitraryImpl0::new_move(p1 as *mut TupleLeafI32ArbitraryImpl0);
        (*this).base___tuple_leaf_ = TupleLeafI32ArbitraryImpl1::new_move(&raw mut (*p1).base___tuple_leaf_);
        __tuple_leaf::<2, SequenceContainerOfImplU8>::construct_move(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*p1).base___tuple_leaf__,
        );
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ArbitraryImplBool>::new_move(&raw mut (*p1).base___tuple_leaf___);
    }
}

impl TupleImplSimd128ArrayAggregateOfImpl {
    #[inline]
    pub unsafe fn construct_simd128(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ElementOfImplWasmOpcode,
        __args_3: *mut AggregateOfImplSimd128Domain,
        __args_4: *mut InRangeImpl<i32>,
        __args_5: *mut ArbitraryImplBool,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_t_move(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            __args,
        );
        __tuple_leaf::<1, AggregateOfImplSimd128Domain>::construct_with_t(
            &raw mut (*this).base___tuple_leaf_,
            __args_3,
        );
        TupleLeafI32InRangeImpl2::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_4);
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ArbitraryImplBool>::with_t_3::<*mut ArbitraryImplBool>(__args_5);
    }

    #[inline]
    pub unsafe fn construct_move_simd128(this: *mut Self, p1: *mut Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) =
            __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move(p1 as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
        __tuple_leaf::<1, AggregateOfImplSimd128Domain>::construct_move(
            &raw mut (*this).base___tuple_leaf_,
            &raw mut (*p1).base___tuple_leaf_,
        );
        TupleLeafI32InRangeImpl2::construct_move(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*p1).base___tuple_leaf__,
        );
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ArbitraryImplBool>::new_move(&raw mut (*p1).base___tuple_leaf___);
    }
}

impl TupleImplElementOfImplCorpusType3CopyableAny_2 {
    #[inline]
    pub unsafe fn with_forward_args_element_of_impl_corpus_type(
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_3: ElementOfImplCorpusType,
        __args_4: *mut CopyableAny,
        __args_5: *mut CopyableAny,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, usize>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, usize>::with_t(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::with_t_3::<*mut CopyableAny>(__args_4),
            base___tuple_leaf___: __tuple_leaf::<3, CopyableAny>::with_t_3::<*mut CopyableAny>(__args_5),
        }
    }

    #[inline]
    pub unsafe fn new_copy_element_of_impl_corpus_type(p1: *const Self) -> Self {
        Self {
            base___tuple_leaf: (*p1).base___tuple_leaf,
            base___tuple_leaf_: (*p1).base___tuple_leaf_,
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::new_copy(&raw const (*p1).base___tuple_leaf__),
            base___tuple_leaf___: __tuple_leaf::<3, CopyableAny>::new_copy(&raw const (*p1).base___tuple_leaf___),
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*p1).base___tuple_leaf,
            base___tuple_leaf_: (*p1).base___tuple_leaf_,
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::new_move(&raw mut (*p1).base___tuple_leaf__),
            base___tuple_leaf___: __tuple_leaf::<3, CopyableAny>::new_move(&raw mut (*p1).base___tuple_leaf___),
        }
    }
}

impl TupleImplCopyableAnyTupleCopyableAny {
    #[inline]
    pub unsafe fn with_forward_args_copyable_any_tuple(
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_3: *mut TupleCopyableAnyCopyableAny_2,
        __args_4: *mut i32,
        __args_5: *mut bool,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, usize>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, TupleCopyableAnyCopyableAny_2>::with_t_3::<
                *mut TupleCopyableAnyCopyableAny_2,
            >(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, i32>::with_t(*__args_4),
            base___tuple_leaf___: __tuple_leaf::<3, bool>::with_t(*__args_5),
        }
    }

    #[inline]
    pub unsafe fn new_copy_copyable_any_tuple(p1: *const Self) -> Self {
        Self {
            base___tuple_leaf: (*p1).base___tuple_leaf,
            base___tuple_leaf_: __tuple_leaf::<1, TupleCopyableAnyCopyableAny_2>::new_copy(
                &raw const (*p1).base___tuple_leaf_,
            ),
            base___tuple_leaf__: (*p1).base___tuple_leaf__,
            base___tuple_leaf___: (*p1).base___tuple_leaf___,
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*p1).base___tuple_leaf,
            base___tuple_leaf_: __tuple_leaf::<1, TupleCopyableAnyCopyableAny_2>::new_move(
                &raw mut (*p1).base___tuple_leaf_,
            ),
            base___tuple_leaf__: (*p1).base___tuple_leaf__,
            base___tuple_leaf___: (*p1).base___tuple_leaf___,
        }
    }
}

impl TupleImplI32U8_2_2 {
    #[inline]
    pub unsafe fn with___forward_args_i32(
        p1: __forward_args,
        __args: i32,
        __args_3: i32,
        __args_4: *mut VectorWasmType,
        __args_5: *mut bool,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, i32>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, i32>::with_t(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, VectorWasmType>::with_t_3::<*mut VectorWasmType>(__args_4),
            base___tuple_leaf___: __tuple_leaf::<3, bool>::with_t(*__args_5),
        }
    }

    #[inline]
    pub unsafe fn construct_copy_i32(this: *mut Self, p1: *const Self) {
        *(this as *mut __tuple_leaf<0, i32>) = (*p1).base___tuple_leaf;
        (*this).base___tuple_leaf_ = (*p1).base___tuple_leaf_;
        __tuple_leaf::<2, VectorWasmType>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*p1).base___tuple_leaf__,
        );
        (*this).base___tuple_leaf___ = (*p1).base___tuple_leaf___;
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*p1).base___tuple_leaf,
            base___tuple_leaf_: (*p1).base___tuple_leaf_,
            base___tuple_leaf__: __tuple_leaf::<2, VectorWasmType>::new_move(&raw mut (*p1).base___tuple_leaf__),
            base___tuple_leaf___: (*p1).base___tuple_leaf___,
        }
    }
}

impl TupleImplFuzzExtMulPairwiseTreeSimd128 {
    #[inline]
    pub unsafe fn with_forward_args_fuzz_ext_mul_pairwise_tree(
        p1: __forward_args,
        __args: *mut array<Simd128, 4>,
        __args_3: *mut FuzzExtMulPairwiseTree,
        __args_4: i32,
        __args_5: bool,
    ) -> Self {
        let mut this = Self {
            base___tuple_leaf: rt::room!(TupleLeafSimd128Array0Simd128),
            base___tuple_leaf_: rt::room!(__tuple_leaf<1, FuzzExtMulPairwiseTree>),
            base___tuple_leaf__: rt::room!(__tuple_leaf<2, i32>),
            base___tuple_leaf___: rt::room!(__tuple_leaf<3, bool>),
        };
        TupleLeafSimd128Array0Simd128::construct_with_t_move_2(
            &raw mut this as *mut TupleLeafSimd128Array0Simd128,
            __args,
        );
        this.base___tuple_leaf_ = __tuple_leaf::<1, FuzzExtMulPairwiseTree>::with_t_2(__args_3);
        this.base___tuple_leaf__ = __tuple_leaf::<2, i32>::with_t(__args_4);
        this.base___tuple_leaf___ = __tuple_leaf::<3, bool>::with_t(__args_5);
        this
    }
}

impl TupleImplI32OptionalBool {
    #[inline]
    pub unsafe fn construct_i32_optional(
        this: *mut Self,
        p1: __forward_args,
        __args: optional<i32>,
        __args_3: optional<i32>,
        __args_4: *mut optional_2<VectorWasmType, OptionalMoveBaseU8Vector>,
        __args_5: *mut optional<bool>,
    ) {
        *(this as *mut TupleLeafI32Optional0) = TupleLeafI32Optional0::with_t(__args);
        (*this).base___tuple_leaf_ = TupleLeafI32Optional1::with_t(__args_3);
        TupleLeafU8VectorOptional::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_4);
        (*this).base___tuple_leaf___ = TupleLeafBoolOptional3::with_t(*__args_5);
    }
}

impl TupleImplCopyableAnyCopyableAnyTupleCopyableAny {
    #[inline]
    pub unsafe fn with_forward_args_copyable_any(
        p1: __forward_args,
        __args: *mut TupleCopyableAnyCopyableAnyCopyableAny_2,
        __args_3: *mut CopyableAny,
        __args_4: *mut i32,
        __args_5: *mut bool,
    ) -> Self {
        let mut this = Self {
            base___tuple_leaf: rt::room!(__tuple_leaf<0, TupleCopyableAnyCopyableAnyCopyableAny_2>),
            base___tuple_leaf_: rt::room!(__tuple_leaf<1, CopyableAny>),
            base___tuple_leaf__: rt::room!(__tuple_leaf<2, i32>),
            base___tuple_leaf___: rt::room!(__tuple_leaf<3, bool>),
        };
        __tuple_leaf::<0, TupleCopyableAnyCopyableAnyCopyableAny_2>::construct_with_t_move(
            &raw mut this as *mut __tuple_leaf<0, TupleCopyableAnyCopyableAnyCopyableAny_2>,
            __args,
        );
        this.base___tuple_leaf_ = __tuple_leaf::<1, CopyableAny>::with_t_3::<*mut CopyableAny>(__args_3);
        this.base___tuple_leaf__ = __tuple_leaf::<2, i32>::with_t(*__args_4);
        this.base___tuple_leaf___ = __tuple_leaf::<3, bool>::with_t(*__args_5);
        this
    }

    #[inline]
    pub unsafe fn new_copy_copyable_any(p1: *const Self) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, TupleCopyableAnyCopyableAnyCopyableAny_2>::new_copy(
                p1 as *const __tuple_leaf<0, TupleCopyableAnyCopyableAnyCopyableAny_2>,
            ),
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_copy(&raw const (*p1).base___tuple_leaf_),
            base___tuple_leaf__: (*p1).base___tuple_leaf__,
            base___tuple_leaf___: (*p1).base___tuple_leaf___,
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, TupleCopyableAnyCopyableAnyCopyableAny_2>::new_move(
                p1 as *mut __tuple_leaf<0, TupleCopyableAnyCopyableAnyCopyableAny_2>,
            ),
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_move(&raw mut (*p1).base___tuple_leaf_),
            base___tuple_leaf__: (*p1).base___tuple_leaf__,
            base___tuple_leaf___: (*p1).base___tuple_leaf___,
        }
    }
}

impl TupleImplStringHasSubstrMatcherPolymorphicMatcherStringEndsWithMatcherPolymorphicMatcher {
    #[inline]
    pub unsafe fn construct_string(
        this: *mut Self,
        p1: __forward_args,
        __args: *const PolymorphicMatcher<EndsWithMatcher>,
        __args_3: *const PolymorphicMatcher<HasSubstrMatcher>,
        __args_4: *const PolymorphicMatcher<HasSubstrMatcher>,
        __args_5: *const PolymorphicMatcher<HasSubstrMatcher>,
    ) {
        TupleLeafStringEndsWithMatcherPolymorphicMatcher::construct_with_t_3(
            this as *mut TupleLeafStringEndsWithMatcherPolymorphicMatcher,
            __args,
        );
        TupleLeafStringHasSubstrMatcherPolymorphicMatcher1::construct_with_t_3(
            &raw mut (*this).base___tuple_leaf_,
            __args_3,
        );
        TupleLeafStringHasSubstrMatcherPolymorphicMatcher2::construct_with_t_3(
            &raw mut (*this).base___tuple_leaf__,
            __args_4,
        );
        TupleLeafStringHasSubstrMatcherPolymorphicMatcher3::construct_with_t_3(
            &raw mut (*this).base___tuple_leaf___,
            __args_5,
        );
    }
}

impl TupleImplSimd128ArraySimd128 {
    #[inline]
    pub unsafe fn with_forward_args_simd128(
        p1: __forward_args,
        __args: WasmOpcode,
        __args_3: *mut array<Simd128, 3>,
        __args_4: i32,
        __args_5: bool,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, u32>::with_t(__args),
            base___tuple_leaf_: TupleLeafSimd128Array1Simd128::with_t_2(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, i32>::with_t(__args_4),
            base___tuple_leaf___: __tuple_leaf::<3, bool>::with_t(__args_5),
        }
    }
}

impl TupleImplCopyableAnyCopyableAnyIntegerSequence_2 {
    #[inline]
    pub unsafe fn with_forward_args_copyable_any(
        p1: __forward_args,
        __args: *mut CopyableAny,
        __args_3: *mut CopyableAny,
        __args_4: *mut CopyableAny,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, CopyableAny>::with_t_3::<*mut CopyableAny>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::with_t_3::<*mut CopyableAny>(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::with_t_3::<*mut CopyableAny>(__args_4),
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, CopyableAny>::new_move(p1 as *mut __tuple_leaf<0, CopyableAny>),
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_move(&raw mut (*p1).base___tuple_leaf_),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::new_move(&raw mut (*p1).base___tuple_leaf__),
        }
    }
}

impl TupleImplOpKindElementOfImplThenSettleKind {
    #[inline]
    pub unsafe fn construct_with_forward_args_then_settle_kind(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ElementOfImpl<ThenSettleKind>,
        __args_3: *mut ElementOfImpl<OpKind>,
        __args_4: *mut ArbitraryImpl<u8>,
    ) {
        TupleLeafThenSettleKind::construct_with_t_move(this as *mut TupleLeafThenSettleKind, __args);
        TupleLeafOpKind1::construct_with_t_move(&raw mut (*this).base___tuple_leaf_, __args_3);
        TupleLeafU8ArbitraryImpl2::construct_with_t_move(&raw mut (*this).base___tuple_leaf__, __args_4);
    }

    #[inline]
    pub unsafe fn construct_move_then_settle_kind(this: *mut Self, p1: *mut Self) {
        *(this as *mut TupleLeafThenSettleKind) = TupleLeafThenSettleKind::new_move(p1 as *mut TupleLeafThenSettleKind);
        (*this).base___tuple_leaf_ = TupleLeafOpKind1::new_move(&raw mut (*p1).base___tuple_leaf_);
        (*this).base___tuple_leaf__ = TupleLeafU8ArbitraryImpl2::new_move(&raw mut (*p1).base___tuple_leaf__);
    }
}

impl TupleImplCopyableAnyElementOfImplCorpusType_2 {
    #[inline]
    pub unsafe fn with_forward_args_copyable_any(
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_3: *mut CopyableAny,
        __args_4: *mut CopyableAny,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, usize>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::with_t_3::<*mut CopyableAny>(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::with_t_3::<*mut CopyableAny>(__args_4),
        }
    }

    #[inline]
    pub unsafe fn new_copy_usize(p1: *const Self) -> Self {
        Self {
            base___tuple_leaf: (*p1).base___tuple_leaf,
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_copy(&raw const (*p1).base___tuple_leaf_),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::new_copy(&raw const (*p1).base___tuple_leaf__),
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*p1).base___tuple_leaf,
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_move(&raw mut (*p1).base___tuple_leaf_),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::new_move(&raw mut (*p1).base___tuple_leaf__),
        }
    }
}

impl TupleImplSharedFlagElementOfImpl {
    #[inline]
    pub unsafe fn construct_with_forward_args_generic_kind(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut VariantOfImplGenericKind,
        __args_3: *mut ElementOfImplSharedFlag,
        __args_4: *mut ElementOfImpl<Nullability>,
    ) {
        __tuple_leaf::<0, VariantOfImplGenericKind>::construct_with_t(
            this as *mut __tuple_leaf<0, VariantOfImplGenericKind>,
            __args,
        );
        __tuple_leaf::<1, ElementOfImplSharedFlag>::construct_with_t_move(
            &raw mut (*this).base___tuple_leaf_,
            __args_3,
        );
        TupleLeafNullability::construct_with_t_move(&raw mut (*this).base___tuple_leaf__, __args_4);
    }
}

impl TupleImplBoolArbitraryImpl {
    #[inline]
    pub unsafe fn construct_with_forward_args_function_type(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut VariantOfImplFunctionType,
        __args_3: *mut ArbitraryImplBool,
        __args_4: *mut OneOfImplU32,
    ) {
        __tuple_leaf::<0, VariantOfImplFunctionType>::construct_with_t(
            this as *mut __tuple_leaf<0, VariantOfImplFunctionType>,
            __args,
        );
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, ArbitraryImplBool>::with_t_3::<*mut ArbitraryImplBool>(__args_3);
        __tuple_leaf::<2, OneOfImplU32>::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_4);
    }

    #[inline]
    pub unsafe fn construct_move_function_type(this: *mut Self, p1: *mut Self) {
        __tuple_leaf::<0, VariantOfImplFunctionType>::construct_move(
            this as *mut __tuple_leaf<0, VariantOfImplFunctionType>,
            p1 as *mut __tuple_leaf<0, VariantOfImplFunctionType>,
        );
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, ArbitraryImplBool>::new_move(&raw mut (*p1).base___tuple_leaf_);
        __tuple_leaf::<2, OneOfImplU32>::construct_move(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*p1).base___tuple_leaf__,
        );
    }
}

impl TupleImplCopyableAnyASTNode_2 {
    #[inline]
    pub unsafe fn construct_with_forward_args_ast_node(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ASTNode,
        __args_3: *mut CopyableAny,
        __args_4: *mut CopyableAny,
    ) {
        __tuple_leaf::<0, ASTNode>::construct_with_t(this as *mut __tuple_leaf<0, ASTNode>, __args);
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, CopyableAny>::with_t_3::<*mut CopyableAny>(__args_3);
        (*this).base___tuple_leaf__ = __tuple_leaf::<2, CopyableAny>::with_t_3::<*mut CopyableAny>(__args_4);
    }

    #[inline]
    pub unsafe fn construct_copy_ast_node(this: *mut Self, p1: *const Self) {
        __tuple_leaf::<0, ASTNode>::construct_copy(
            this as *mut __tuple_leaf<0, ASTNode>,
            p1 as *const __tuple_leaf<0, ASTNode>,
        );
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, CopyableAny>::new_copy(&raw const (*p1).base___tuple_leaf_);
        (*this).base___tuple_leaf__ = __tuple_leaf::<2, CopyableAny>::new_copy(&raw const (*p1).base___tuple_leaf__);
    }
}

impl TupleImplI32U8U8 {
    #[inline]
    pub unsafe fn with___forward_args_i32(
        p1: __forward_args,
        __args: i32,
        __args_3: i32,
        __args_4: *mut VectorWasmType,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, i32>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, i32>::with_t(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, VectorWasmType>::with_t_3::<*mut VectorWasmType>(__args_4),
        }
    }

    #[inline]
    pub unsafe fn construct_copy_i32(this: *mut Self, p1: *const Self) {
        *(this as *mut __tuple_leaf<0, i32>) = (*p1).base___tuple_leaf;
        (*this).base___tuple_leaf_ = (*p1).base___tuple_leaf_;
        __tuple_leaf::<2, VectorWasmType>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*p1).base___tuple_leaf__,
        );
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*p1).base___tuple_leaf,
            base___tuple_leaf_: (*p1).base___tuple_leaf_,
            base___tuple_leaf__: __tuple_leaf::<2, VectorWasmType>::new_move(&raw mut (*p1).base___tuple_leaf__),
        }
    }
}

impl TupleImplI32OptionalIntegerSequence {
    #[inline]
    pub unsafe fn construct_with___forward_args_i32(
        this: *mut Self,
        p1: __forward_args,
        __args: optional<i32>,
        __args_3: optional<i32>,
        __args_4: *mut optional_2<VectorWasmType, OptionalMoveBaseU8Vector>,
    ) {
        *(this as *mut TupleLeafI32Optional0) = TupleLeafI32Optional0::with_t(__args);
        (*this).base___tuple_leaf_ = TupleLeafI32Optional1::with_t(__args_3);
        TupleLeafU8VectorOptional::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_4);
    }
}

impl TupleImplMember {
    #[inline]
    pub unsafe fn with___forward_args_member(
        p1: __forward_args,
        __args: *mut UniquePtrThreadStruct,
        __args_3: *mut rt::MemberFn,
        __args_4: *mut *mut __async_assoc_state,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, UniquePtrThreadStruct>::with_t_3::<*mut UniquePtrThreadStruct>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, rt::MemberFn>::with_t_2(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, *mut __async_assoc_state>::with_t(*__args_4),
        }
    }
}

impl TupleImplF64Task {
    #[inline]
    pub unsafe fn with___forward_args_f64(
        p1: __forward_args,
        __args: *mut UniquePtrTask,
        __args_3: *mut f64,
        __args_4: *const SourceLocation,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, UniquePtrTask>::with_t_3::<*mut UniquePtrTask>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, f64>::with_t(*__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, *const SourceLocation>::with_t(__args_4),
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, UniquePtrTask>::new_move(p1 as *mut __tuple_leaf<0, UniquePtrTask>),
            base___tuple_leaf_: (*p1).base___tuple_leaf_,
            base___tuple_leaf__: (*p1).base___tuple_leaf__,
        }
    }
}

impl TupleImplBoolElementOfImplCorpusType {
    #[inline]
    pub unsafe fn construct_with_forward_args_element_of_impl_corpus_type(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut VariantTupleVariantTupleVariantTupleListTuple,
        __args_3: *mut bool,
        __args_4: *mut VariantU32ElementOfImplCorpusType,
    ) {
        __tuple_leaf::<0, VariantTupleVariantTupleVariantTupleListTuple>::construct_with_t(
            this as *mut __tuple_leaf<0, VariantTupleVariantTupleVariantTupleListTuple>,
            __args,
        );
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, bool>::with_t(*__args_3);
        (*this).base___tuple_leaf__ = __tuple_leaf::<2, VariantU32ElementOfImplCorpusType>::with_t(*__args_4);
    }

    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, p1: *const Self) {
        __tuple_leaf::<0, VariantTupleVariantTupleVariantTupleListTuple>::construct_copy(
            this as *mut __tuple_leaf<0, VariantTupleVariantTupleVariantTupleListTuple>,
            p1 as *const __tuple_leaf<0, VariantTupleVariantTupleVariantTupleListTuple>,
        );
        (*this).base___tuple_leaf_ = (*p1).base___tuple_leaf_;
        (*this).base___tuple_leaf__ = (*p1).base___tuple_leaf__;
    }

    #[inline]
    pub unsafe fn construct_move_element_of_impl_corpus_type(this: *mut Self, p1: *mut Self) {
        __tuple_leaf::<0, VariantTupleVariantTupleVariantTupleListTuple>::construct_move(
            this as *mut __tuple_leaf<0, VariantTupleVariantTupleVariantTupleListTuple>,
            p1 as *mut __tuple_leaf<0, VariantTupleVariantTupleVariantTupleListTuple>,
        );
        (*this).base___tuple_leaf_ = (*p1).base___tuple_leaf_;
        (*this).base___tuple_leaf__ = (*p1).base___tuple_leaf__;
    }
}

impl TupleImplBoolParamIteratorValueType {
    #[inline]
    pub unsafe fn with_forward_args_bool_param_iterator(
        p1: __forward_args,
        __args: *mut ParamIterator<ValueType>,
        __args_3: *mut ParamIterator<bool>,
        __args_4: *mut ParamIteratorSharedFlag,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafValueTypeParamIterator::with_t_move(__args),
            base___tuple_leaf_: TupleLeafBoolParamIterator1::with_t_move(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, ParamIteratorSharedFlag>::with_t_move(__args_4),
        }
    }
}

impl TupleImplValueDomainString {
    #[inline]
    pub unsafe fn construct_with_forward_args_value(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ArbitraryImplString,
        __args_3: *mut Domain<Value>,
    ) {
        __tuple_leaf::<0, ArbitraryImplString>::construct_with_t(
            this as *mut __tuple_leaf<0, ArbitraryImplString>,
            __args,
        );
        TupleLeafValueDomain1::construct_with_t_2(&raw mut (*this).base___tuple_leaf_, __args_3);
    }

    #[inline]
    pub unsafe fn construct_move_string(this: *mut Self, p1: *mut Self) {
        __tuple_leaf::<0, ArbitraryImplString>::construct_move(
            this as *mut __tuple_leaf<0, ArbitraryImplString>,
            p1 as *mut __tuple_leaf<0, ArbitraryImplString>,
        );
        TupleLeafValueDomain1::construct_move_tuple_leaf(
            &raw mut (*this).base___tuple_leaf_,
            &raw mut (*p1).base___tuple_leaf_,
        );
    }
}

impl TupleImplWriteBarrierKindValueArray {
    #[inline]
    pub unsafe fn with_forward_args_machine_representation(
        p1: __forward_args,
        __args: *const ParamGenerator<MachineRepresentation>,
        __args_3: *const ValueArray<WriteBarrierKind>,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafMachineRepresentationParamGenerator::with_t_3::<
                *const ParamGenerator<MachineRepresentation>,
            >(__args),
            base___tuple_leaf_: TupleLeafWriteBarrierKindValueArray::with_t(*__args_3),
        }
    }

    #[inline]
    pub unsafe fn new_copy_machine_representation(p1: *const Self) -> Self {
        Self {
            base___tuple_leaf: TupleLeafMachineRepresentationParamGenerator::new_copy(
                p1 as *const TupleLeafMachineRepresentationParamGenerator,
            ),
            base___tuple_leaf_: (*p1).base___tuple_leaf_,
        }
    }

    #[inline]
    pub unsafe fn new_move_machine_representation(p1: *mut Self) -> Self {
        Self {
            base___tuple_leaf: TupleLeafMachineRepresentationParamGenerator::new_move_2(
                p1 as *mut TupleLeafMachineRepresentationParamGenerator,
            ),
            base___tuple_leaf_: (*p1).base___tuple_leaf_,
        }
    }
}

impl TupleImplGtestMicrotaskQueueTestEvalGenerateNameClosure {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: ValueArray_3<MicrotaskQueueTestConfig>,
        __args_3: *mut GtestMicrotaskQueueTestEvalGenerateNameClosure,
    ) -> Self {
        let this = Self { base: TupleLeafMicrotaskQueueTestConfig::with_t(__args), _of: std::marker::PhantomData };
        _ = TupleLeafTrue::<1, GtestMicrotaskQueueTestEvalGenerateNameClosure>::new::<
            *mut GtestMicrotaskQueueTestEvalGenerateNameClosure,
        >(__args_3);
        this
    }
}

impl TupleImplSharedFlagValueArray {
    #[inline]
    pub unsafe fn with_forward_args_independent_value_type(
        p1: __forward_args,
        __args: *const ValueArray_4<IndependentValueType, IndependentHeapType>,
        __args_3: ValueArraySharedFlagTag,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafIndependentValueTypeIndependentHeapType::with_t_4(__args),
            base___tuple_leaf_: __tuple_leaf::<1, ValueArraySharedFlagTag>::with_t(__args_3),
        }
    }
}

impl TupleImplIntegerSequence<Domain<Value>> {
    #[inline]
    pub unsafe fn construct_with_forward_args_value(this: *mut Self, p1: __forward_args, __args: *mut Domain<Value>) {
        TupleLeafValueDomain0::construct_with_t_2(this as *mut TupleLeafValueDomain0, __args);
    }

    #[inline]
    pub unsafe fn construct_move_usize(this: *mut Self, p1: *mut Self) {
        TupleLeafValueDomain0::construct_move_tuple_leaf(
            this as *mut TupleLeafValueDomain0,
            p1 as *mut TupleLeafValueDomain0,
        );
    }
}

impl TupleImplIntegerSequence<*mut rt::c_void> {
    #[inline]
    pub unsafe fn with___forward_args_mutrtcvoid(p1: __forward_args, __args: *const *mut rt::c_void) -> Self {
        Self { base: __tuple_leaf::<0, *mut rt::c_void>::with_t_mutrtcvoid::<*const *mut rt::c_void>(__args) }
    }
}

impl TupleImplIntegerSequenceElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType {
    #[inline]
    pub unsafe fn with_forward_args_element_of_impl_corpus_type(
        p1: __forward_args,
        __args: *mut tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    ) -> Self {
        let mut this = Self {
            base: rt::room!(TupleLeafElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType),
        };
        TupleLeafElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType::construct_with_t_move_2(
            &raw mut this as *mut TupleLeafElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
            __args,
        );
        this
    }
}

impl TupleImplStrObject {
    #[inline]
    pub unsafe fn with___from_tuple_str(p1: __from_tuple, __t: *mut TupleStrSmi) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, *const i8>::with_t(*get_0_3::<*const i8, *const i8, Handle<Smi>>(__t)),
            base___tuple_leaf_: __tuple_leaf::<1, *const i8>::with_t(*get_1_2::<*const i8, *const i8, Handle<Smi>>(
                __t,
            )),
            base___tuple_leaf__: TupleLeafObjectHandle::with_t_5::<Handle<Smi>, Smi>(*get_2_2::<
                *const i8,
                *const i8,
                Handle<Smi>,
            >(__t)),
        }
    }
}

impl TupleImplHeapTypeHeapType {
    #[inline]
    pub unsafe fn with_from_tuple_independent_heap_type(
        p1: __from_tuple,
        __t: *mut TupleHeapTypeIndependentHeapType,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, HeapType>::with_t_independent_heap_type(*get_0_3::<
                IndependentHeapType,
                HeapType,
                bool,
            >(__t)),
            base___tuple_leaf_: __tuple_leaf::<1, HeapType>::with_t(*get_1_2::<IndependentHeapType, HeapType, bool>(
                __t,
            )),
            base___tuple_leaf__: __tuple_leaf::<2, bool>::with_t(*get_2_2::<IndependentHeapType, HeapType, bool>(__t)),
        }
    }

    #[inline]
    pub unsafe fn with_from_tuple_independent_heap_type_2(
        p1: __from_tuple,
        __t: *mut TupleIndependentHeapType,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, HeapType>::with_t_independent_heap_type(*get_0_3::<
                IndependentHeapType,
                IndependentHeapType,
                bool,
            >(__t)),
            base___tuple_leaf_: __tuple_leaf::<1, HeapType>::with_t_independent_heap_type(*get_1_2::<
                IndependentHeapType,
                IndependentHeapType,
                bool,
            >(__t)),
            base___tuple_leaf__: __tuple_leaf::<2, bool>::with_t(*get_2_2::<
                IndependentHeapType,
                IndependentHeapType,
                bool,
            >(__t)),
        }
    }
}

impl TupleImplTestCaseDataParamGeneratorI32ParamGenerator {
    #[inline]
    pub unsafe fn construct_with___from_tuple_i32(
        this: *mut Self,
        p1: __from_tuple,
        __t: *const TupleTestCaseDataParamGeneratorI32ValueArray,
    ) {
        TupleLeafI32ParamGenerator0::construct_with_t_i32(
            this as *mut TupleLeafI32ParamGenerator0,
            get_t_0_tuple_2::<ValueArray_2<i32>, ParamGenerator<TestCaseData>>(__t),
        );
        (*this).base___tuple_leaf_ =
            TupleLeafTestCaseDataParamGenerator::with_t_3::<*const ParamGenerator<TestCaseData>>(get_t_1_tuple_2::<
                ValueArray_2<i32>,
                ParamGenerator<TestCaseData>,
            >(__t));
    }
}

impl TupleImplSharedFlagParamGenerator {
    #[inline]
    pub unsafe fn construct_with_from_tuple_independent_value_type(
        this: *mut Self,
        p1: __from_tuple,
        __t: *const TupleSharedFlagValueArray,
    ) {
        TupleLeafValueTypeParamGenerator::construct_with_t_independent_value_type::<
            ValueArray_4<IndependentValueType, IndependentHeapType>,
        >(
            this as *mut TupleLeafValueTypeParamGenerator,
            get_t_0_tuple_2::<ValueArray_4<IndependentValueType, IndependentHeapType>, ValueArraySharedFlagTag>(__t),
        );
        __tuple_leaf::<1, ParamGeneratorSharedFlag>::construct_with_t_value_array::<StrongAlias<SharedFlagTag, bool>>(
            &raw mut (*this).base___tuple_leaf_,
            get_t_1_tuple_2::<ValueArray_4<IndependentValueType, IndependentHeapType>, ValueArraySharedFlagTag>(__t),
        );
    }
}

impl __tuple_impl<HeapType, HeapType> {
    #[inline]
    pub unsafe fn with_from_tuple_heap_type(
        p1: __from_tuple,
        __t: *mut tuple_2<HeapType, IndependentHeapType>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, HeapType>::with_t(*get_0_tuple_ref::<HeapType, IndependentHeapType>(
                __t,
            )),
            base___tuple_leaf_: __tuple_leaf::<1, HeapType>::with_t_independent_heap_type(*get_1_tuple_ref::<
                HeapType,
                IndependentHeapType,
            >(__t)),
        }
    }

    #[inline]
    pub unsafe fn with_from_tuple_independent_heap_type(
        p1: __from_tuple,
        __t: *mut tuple_2<IndependentHeapType, HeapType>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, HeapType>::with_t_independent_heap_type(*get_0_tuple_ref::<
                IndependentHeapType,
                HeapType,
            >(__t)),
            base___tuple_leaf_: __tuple_leaf::<1, HeapType>::with_t(*get_1_tuple_ref::<IndependentHeapType, HeapType>(
                __t,
            )),
        }
    }

    #[inline]
    pub unsafe fn with_from_tuple_independent_heap_type_2(
        p1: __from_tuple,
        __t: *mut tuple_2<IndependentHeapType, IndependentHeapType>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, HeapType>::with_t_independent_heap_type(*get_0_tuple_ref::<
                IndependentHeapType,
                IndependentHeapType,
            >(__t)),
            base___tuple_leaf_: __tuple_leaf::<1, HeapType>::with_t_independent_heap_type(*get_1_tuple_ref::<
                IndependentHeapType,
                IndependentHeapType,
            >(__t)),
        }
    }
}

impl __tuple_impl<ElementOfImplCorpusType, CopyableAny> {
    #[inline]
    pub unsafe fn new_copy_element_of_impl_corpus_type(p1: *const Self) -> Self {
        Self {
            base___tuple_leaf: (*p1).base___tuple_leaf,
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_copy(&raw const (*p1).base___tuple_leaf_),
        }
    }

    #[inline]
    pub unsafe fn new_move_element_of_impl_corpus_type(p1: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*p1).base___tuple_leaf,
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_move(&raw mut (*p1).base___tuple_leaf_),
        }
    }
}

impl TupleImplCopyableAnyStringBasicString {
    #[inline]
    pub unsafe fn construct_copy_usize___integer_sequence(this: *mut Self, p1: *const Self) {
        TupleLeafStringBasicString0::construct_copy(
            this as *mut TupleLeafStringBasicString0,
            p1 as *const TupleLeafStringBasicString0,
        );
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, CopyableAny>::new_copy(&raw const (*p1).base___tuple_leaf_);
    }
}

impl TupleImplCopyableAnyCopyableAnyCopyableAny_2 {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, CopyableAny>::new_move(p1 as *mut __tuple_leaf<0, CopyableAny>),
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_move(&raw mut (*p1).base___tuple_leaf_),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::new_move(&raw mut (*p1).base___tuple_leaf__),
            base___tuple_leaf___: __tuple_leaf::<3, CopyableAny>::new_move(&raw mut (*p1).base___tuple_leaf___),
        }
    }
}

impl __tuple_impl<CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn new_move_copyable_any(p1: *mut Self) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, CopyableAny>::new_move(p1 as *mut __tuple_leaf<0, CopyableAny>),
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_move(&raw mut (*p1).base___tuple_leaf_),
        }
    }
}

impl __tuple_impl<ListVariant, ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn construct_move_variant(this: *mut Self, p1: *mut Self) {
        __tuple_leaf::<0, ListVariant>::construct_move(
            this as *mut __tuple_leaf<0, ListVariant>,
            p1 as *mut __tuple_leaf<0, ListVariant>,
        );
        (*this).base___tuple_leaf_ = (*p1).base___tuple_leaf_;
    }
}

impl TupleImplTestCaseDataParamGeneratorI32ValueArray {
    #[inline]
    pub unsafe fn new_move_i32(p1: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*p1).base___tuple_leaf,
            base___tuple_leaf_: TupleLeafTestCaseDataParamGenerator::new_move_2(&raw mut (*p1).base___tuple_leaf_),
        }
    }
}

impl TupleFnMapImpl {
    #[inline]
    pub unsafe fn destroy_value(this: *mut Self) { TupleImplFnMapImpl::destroy_value(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn construct_with_u_value(
        this: *mut Self,
        __u: *mut Domain<Value>,
        __u_2: *mut MapImplValueVector,
        __u_3: *mut MapImplStringMap,
    ) {
        TupleImplFnMapImpl::construct_with_forward_args_value(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }

    #[inline]
    pub unsafe fn construct_move_value(this: *mut Self, p1: *mut Self) {
        TupleImplFnMapImpl::construct_move_value(&raw mut (*this).__base, &raw mut (*p1).__base);
    }
}

impl TupleSimd128DomainSimd128Domain {
    #[inline]
    pub unsafe fn destroy_simd128_domain(this: *mut Self) {
        TupleImplSimd128DomainSimd128::destroy_simd128_domain(&raw mut (*this).__base);
    }
}

impl TupleSimd128Domain {
    #[inline]
    pub unsafe fn destroy_simd128(this: *mut Self) {
        TupleImplSimd128DomainIntegerSequence::destroy_simd128(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct_with_u_simd128(
        this: *mut Self,
        __u: *mut Domain<Simd128>,
        __u_2: *mut Domain<Simd128>,
        __u_3: *mut Domain<Simd128>,
    ) {
        TupleImplSimd128DomainIntegerSequence::construct_with_forward_args_simd128(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }

    #[inline]
    pub unsafe fn construct_move_simd128(this: *mut Self, p1: *mut Self) {
        TupleImplSimd128DomainIntegerSequence::construct_move_simd128(&raw mut (*this).__base, &raw mut (*p1).__base);
    }
}

impl TupleSimd128DomainSimd128 {
    #[inline]
    pub unsafe fn destroy_simd128(this: *mut Self) {
        TupleImplSimd128DomainUsize::destroy_simd128(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct_move_simd128(this: *mut Self, p1: *mut Self) {
        TupleImplSimd128DomainUsize::construct_move_simd128(&raw mut (*this).__base, &raw mut (*p1).__base);
    }
}

impl TupleFuzzExtMulPairwiseTreeDomain {
    #[inline]
    pub unsafe fn destroy_simd128_array_aggregate_of_impl(this: *mut Self) {
        TupleImplFuzzExtMulPairwiseTreeDomain::destroy_simd128_array_aggregate_of_impl(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct_with_u_simd128(
        this: *mut Self,
        __u: *mut AggregateOfImplSimd128DomainSimd128Domain,
        __u_2: *mut Domain<FuzzExtMulPairwiseTree>,
        __u_3: *mut InRangeImpl<i32>,
        __u_4: *mut ArbitraryImplBool,
    ) {
        TupleImplFuzzExtMulPairwiseTreeDomain::construct_fuzz_ext_mul_pairwise_tree(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
            __u_4,
        );
    }
}

impl tuple<AggregateOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn destroy_field_type_aggregate_of_impl(this: *mut Self) {
        TupleImplIntegerSequence::<AggregateOfImplConstructorOfClosure>::destroy_field_type_aggregate_of_impl(
            &raw mut (*this).__base,
        );
    }
}

impl TupleStructTypeAggregateOfImpl {
    #[inline]
    pub unsafe fn destroy_function_type(this: *mut Self) {
        TupleImplStructTypeAggregateOfImpl::destroy_function_type(&raw mut (*this).__base);
    }
}

impl tuple_2<AggregateOfImplValueType, MapImplNullability> {
    #[inline]
    pub unsafe fn destroy_num_type(this: *mut Self) {
        __tuple_impl::<AggregateOfImplValueType, MapImplNullability>::destroy_num_type(&raw mut (*this).__base);
    }
}

impl tuple<AggregateOfImplValueType> {
    #[inline]
    pub unsafe fn destroy_num_type(this: *mut Self) {
        TupleImplIntegerSequence::<AggregateOfImplValueType>::destroy_num_type(&raw mut (*this).__base);
    }
}

impl tuple_2<AggregateOfImplSubType, AggregateOfImplSubType> {
    #[inline]
    pub unsafe fn destroy_recursion_group(this: *mut Self) {
        __tuple_impl::<AggregateOfImplSubType, AggregateOfImplSubType>::destroy_recursion_group(
            &raw mut (*this).__base,
        );
    }
}

impl TupleFloat32DomainFloat32 {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        TupleImplFloat32DomainFloat32::destroy_wasm_opcode(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct_with_u_wasm_opcode(
        this: *mut Self,
        __u: *mut ElementOfImplWasmOpcode,
        __u_2: *mut Domain<Float32>,
        __u_3: *mut Domain<Float32>,
    ) {
        TupleImplFloat32DomainFloat32::construct_with_forward_args_wasm_opcode(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }
}

impl TupleFloat32Domain {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        TupleImplFloat32DomainIntegerSequence::destroy_wasm_opcode(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct_with_u_float32(
        this: *mut Self,
        __u: *mut ElementOfImplWasmOpcode,
        __u_2: *mut Domain<Float32>,
    ) {
        TupleImplFloat32DomainIntegerSequence::construct_with_forward_args_float32(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_move_wasm_opcode(this: *mut Self, p1: *mut Self) {
        TupleImplFloat32DomainIntegerSequence::construct_move_wasm_opcode(
            &raw mut (*this).__base,
            &raw mut (*p1).__base,
        );
    }
}

impl TupleWasmOpcodeElementOfImplFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_wasm_opcode_element_of_impl(this: *mut Self) {
        TupleImplWasmOpcodeElementOfImplFuzzBinopOp::destroy_wasm_opcode_element_of_impl(&raw mut (*this).__base);
    }

    /// Copy and move constructors (including the allocator_arg_t variants)
    #[inline]
    pub unsafe fn construct_copy_wasm_opcode(this: *mut Self, p1: *const Self) {
        TupleImplWasmOpcodeElementOfImplFuzzBinopOp::construct_copy_wasm_opcode(
            &raw mut (*this).__base,
            &raw const (*p1).__base,
        );
    }
}

impl TupleWasmOpcodeElementOfImplSimd128 {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        TupleImplWasmOpcodeElementOfImplSimd128::destroy_usize(&raw mut (*this).__base);
    }
}

impl TupleWasmOpcodeElementOfImplWasmOpcode {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        TupleImplWasmOpcodeElementOfImplWasmOpcode::destroy_usize(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct_with_u(
        this: *mut Self,
        __u: *mut ElementOfImplWasmOpcode,
        __u_2: *mut ElementOfImplWasmOpcode,
        __u_3: *mut ElementOfImplWasmOpcode,
        __u_4: *mut ElementOfImplWasmOpcode,
        __u_5: *mut AggregateOfImplSimd128DomainSimd128,
        __u_6: *mut OneOfImplI32,
        __u_7: *mut InRangeImpl<u8>,
        __u_8: *mut InRangeImpl<i32>,
        __u_9: *mut ArbitraryImplBool,
    ) {
        TupleImplWasmOpcodeElementOfImplWasmOpcode::construct_with___forward_args(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
            __u_4,
            __u_5,
            __u_6,
            __u_7,
            __u_8,
            __u_9,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        TupleImplWasmOpcodeElementOfImplWasmOpcode::construct_copy(&raw mut (*this).__base, &raw const (*p1).__base);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        TupleImplWasmOpcodeElementOfImplWasmOpcode::construct_move(&raw mut (*this).__base, &raw mut (*p1).__base);
    }
}

impl TupleWasmOpcodeElementOfImplU8 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplWasmOpcodeElementOfImplU8::destroy(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __u: *mut ElementOfImplWasmOpcode,
        __u_2: *mut ElementOfImplWasmOpcode,
        __u_3: *mut InRangeImpl<u8>,
        __u_4: *mut InRangeImpl<u8>,
        __u_5: *mut ElementOfImplWasmOpcode,
        __u_6: *mut ElementOfImplWasmOpcode,
        __u_7: *mut InRangeImpl<u8>,
        __u_8: *mut InRangeImpl<u8>,
        __u_9: *mut ElementOfImplWasmOpcode,
        __u_10: *mut InRangeImpl<u8>,
        __u_11: *mut ArbitraryImplBool,
        __u_12: *mut ElementOfImplWasmOpcode,
        __u_13: *mut ArbitraryImplBool,
    ) {
        TupleImplWasmOpcodeElementOfImplU8::construct(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
            __u_4,
            __u_5,
            __u_6,
            __u_7,
            __u_8,
            __u_9,
            __u_10,
            __u_11,
            __u_12,
            __u_13,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        TupleImplWasmOpcodeElementOfImplU8::construct_copy(&raw mut (*this).__base, &raw const (*p1).__base);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        TupleImplWasmOpcodeElementOfImplU8::construct_move(&raw mut (*this).__base, &raw mut (*p1).__base);
    }
}

impl tuple_13<InRangeImpl<u8>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __tuple_impl_3::<InRangeImpl<u8>>::destroy(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __u: *mut InRangeImpl<u8>,
        __u_2: *mut InRangeImpl<u8>,
        __u_3: *mut InRangeImpl<u8>,
        __u_4: *mut InRangeImpl<u8>,
        __u_5: *mut InRangeImpl<u8>,
        __u_6: *mut InRangeImpl<u8>,
        __u_7: *mut InRangeImpl<u8>,
        __u_8: *mut InRangeImpl<u8>,
        __u_9: *mut InRangeImpl<u8>,
        __u_10: *mut InRangeImpl<u8>,
        __u_11: *mut InRangeImpl<u8>,
        __u_12: *mut InRangeImpl<u8>,
        __u_13: *mut InRangeImpl<u8>,
        __u_14: *mut InRangeImpl<u8>,
        __u_15: *mut InRangeImpl<u8>,
        __u_16: *mut InRangeImpl<u8>,
    ) {
        __tuple_impl_3::<InRangeImpl<u8>>::construct(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
            __u_4,
            __u_5,
            __u_6,
            __u_7,
            __u_8,
            __u_9,
            __u_10,
            __u_11,
            __u_12,
            __u_13,
            __u_14,
            __u_15,
            __u_16,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        __tuple_impl_3::<InRangeImpl<u8>>::construct_copy(&raw mut (*this).__base, &raw const (*p1).__base);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        __tuple_impl_3::<InRangeImpl<u8>>::construct_move(&raw mut (*this).__base, &raw mut (*p1).__base);
    }
}

impl tuple_2<MapImplNumTypeVariant, MapImplNumType> {
    #[inline]
    pub unsafe fn destroy_constructor_of_closure(this: *mut Self) {
        __tuple_impl::<MapImplNumTypeVariant, MapImplNumType>::destroy_constructor_of_closure(&raw mut (*this).__base);
    }
}

impl tuple<MapImplValue> {
    #[inline]
    pub unsafe fn destroy_fn(this: *mut Self) {
        TupleImplIntegerSequence::<MapImplValue>::destroy_fn(&raw mut (*this).__base);
    }
}

impl tuple<OneOfImplFlag> {
    #[inline]
    pub unsafe fn destroy_flag(this: *mut Self) {
        TupleImplIntegerSequence::<OneOfImplFlag>::destroy_flag(&raw mut (*this).__base);
    }
}

impl TupleDefaultExportKindElementOfImpl {
    #[inline]
    pub unsafe fn destroy_edge_spec(this: *mut Self) {
        TupleImplDefaultExportKindElementOfImpl::destroy(&raw mut (*this).__base);
    }
}

impl TupleSyntheticModuleKindVectorSequenceContainerOfImpl {
    #[inline]
    pub unsafe fn destroy_source_module_spec(this: *mut Self) {
        TupleImplSyntheticModuleKindVectorSequenceContainerOfImpl::destroy_source_module_spec(&raw mut (*this).__base);
    }
}

impl tuple<SequenceContainerOfImplFieldType> {
    #[inline]
    pub unsafe fn destroy_field_type_vector_sequence_container_of_impl(this: *mut Self) {
        TupleImplIntegerSequence::<SequenceContainerOfImplFieldType>::destroy_field_type_vector_sequence_container_of_impl(&raw mut (*this).__base);
    }
}

impl TupleBoolElementOfImpl {
    #[inline]
    pub unsafe fn destroy_sub_type(this: *mut Self) {
        TupleImplBoolElementOfImpl::destroy_sub_type(&raw mut (*this).__base);
    }
}

impl TupleElementOfImplCorpusTypeListU8 {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list(this: *mut Self) {
        TupleImplElementOfImplCorpusTypeListU8::destroy_u8_tuple_list_tuple_list(&raw mut (*this).__base);
    }
}

impl tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        TupleImplIntegerSequence::<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>::destroy_element_of_impl_corpus_type(&raw mut (*this).__base);
    }
}

impl TupleElementOfImplCorpusTypeListOptional {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_optional(this: *mut Self) {
        TupleImplElementOfImplCorpusTypeListOptional::destroy_u8_tuple_list_tuple_list_optional(
            &raw mut (*this).__base,
        );
    }
}

impl TupleTuple {
    #[inline]
    pub unsafe fn destroy_tuple(this: *mut Self) {
        TupleImplIntegerSequenceTuple::destroy_tuple(&raw mut (*this).__base);
    }
}

impl TupleU8TupleListTupleListTupleOptional {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple_optional(this: *mut Self) {
        TupleImplIntegerSequenceU8TupleListTupleListTupleOptional::destroy_u8_tuple_list_tuple_list_tuple_optional(
            &raw mut (*this).__base,
        );
    }
}

impl tuple<TupleElementOfImplCorpusTypeListU8> {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple(this: *mut Self) {
        TupleImplIntegerSequence::<TupleElementOfImplCorpusTypeListU8>::destroy_u8_tuple_list_tuple_list_tuple(
            &raw mut (*this).__base,
        );
    }
}

impl tuple<VectorModuleAllocator> {
    #[inline]
    pub unsafe fn destroy_module(this: *mut Self) {
        TupleImplIntegerSequence::<VectorModuleAllocator>::destroy_module(&raw mut (*this).__base);
    }
}

impl TupleGtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleImplGtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure::destroy(&raw mut (*this).__base);
    }
}

impl TupleMachineRepresentationParamGeneratorCartesianProductHolder {
    #[inline]
    pub unsafe fn destroy_machine_representation(this: *mut Self) {
        TupleImplMachineRepresentationParamGeneratorCartesianProductHolder::destroy_machine_representation(
            &raw mut (*this).__base,
        );
    }
}

impl TupleWasmOpcodeFuzzBinopOpFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        TupleImplWasmOpcodeFuzzBinopOpFuzzBinopOp::destroy_wasm_opcode(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn with_u_wasm_opcode(
        __u: WasmOpcode,
        __u_2: WasmOpcode,
        __u_3: Simd128,
        __u_4: *mut VectorFuzzBinopOpAllocator,
    ) -> Self {
        Self {
            __base: TupleImplWasmOpcodeFuzzBinopOpFuzzBinopOp::with_forward_args_wasm_opcode(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
                __u_4,
            ),
        }
    }
}

impl TupleElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeOptional {
    // [tuple.cnstr]

    /// tuple() constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeOptional::construct(&raw mut (*this).__base);
    }
}

impl TupleElementOfImplCorpusTypeOptionalCopyableAnyTupleOptional {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TupleImplElementOfImplCorpusTypeOptionalCopyableAnyTupleOptional::construct(&raw mut (*this).__base);
    }
}

impl TupleElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeTupleOptional {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __base: TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeTupleOptional::new() }
    }
}

impl TupleCopyableAnyOptionalBool {
    #[inline]
    pub unsafe fn new_copyable_any() -> Self {
        Self { __base: TupleImplCopyableAnyOptional2CopyableAnyTupleOptional::new_usize() }
    }
}

impl TupleBoolOptional {
    #[inline]
    pub unsafe fn new_element_of_impl_corpus_type() -> Self { Self { __base: TupleImplBoolOptional::new_usize() } }
}

impl tuple_13<optional<u8>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __base: __tuple_impl_3::<optional<u8>>::new() } }

    #[inline]
    pub unsafe fn with_u(
        __u: optional<u8>,
        __u_2: optional<u8>,
        __u_3: optional<u8>,
        __u_4: optional<u8>,
        __u_5: optional<u8>,
        __u_6: optional<u8>,
        __u_7: optional<u8>,
        __u_8: optional<u8>,
        __u_9: optional<u8>,
        __u_10: optional<u8>,
        __u_11: optional<u8>,
        __u_12: optional<u8>,
        __u_13: optional<u8>,
        __u_14: optional<u8>,
        __u_15: optional<u8>,
        __u_16: optional<u8>,
    ) -> Self {
        Self {
            __base: __tuple_impl_3::<optional<u8>>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
                __u_4,
                __u_5,
                __u_6,
                __u_7,
                __u_8,
                __u_9,
                __u_10,
                __u_11,
                __u_12,
                __u_13,
                __u_14,
                __u_15,
                __u_16,
            ),
        }
    }
}

impl tuple<*mut rt::c_void> {
    /// tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn from_t_mutrtcvoid(__t: *const *mut rt::c_void) -> Self {
        Self {
            __base: TupleImplIntegerSequence::<*mut rt::c_void>::with___forward_args_mutrtcvoid(
                __forward_args { _empty: 0 },
                __t,
            ),
        }
    }
}

impl tuple<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct_from_string(this: *mut Self, __t: *const basic_string<i8>) {
        TupleImplIntegerSequence::<basic_string<i8>>::construct_with___forward_args::<
            *const basic_string<i8>,
            *const basic_string<i8>,
        >(&raw mut (*this).__base, __forward_args { _empty: 0 }, __t);
    }
}

impl TupleStringHasSubstrMatcherPolymorphicMatcherStringEndsWithMatcherPolymorphicMatcher {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __t: *const PolymorphicMatcher<EndsWithMatcher>,
        __t_2: *const PolymorphicMatcher<HasSubstrMatcher>,
        __t_3: *const PolymorphicMatcher<HasSubstrMatcher>,
        __t_4: *const PolymorphicMatcher<HasSubstrMatcher>,
    ) {
        TupleImplStringHasSubstrMatcherPolymorphicMatcherStringEndsWithMatcherPolymorphicMatcher::construct_string(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __t,
            __t_2,
            __t_3,
            __t_4,
        );
    }
}

impl TupleStringHasSubstrMatcherPolymorphicMatcherStringHasSubstrMatcherPolymorphicMatcher {
    #[inline]
    pub unsafe fn construct_with_t(
        this: *mut Self,
        __t: *const PolymorphicMatcher<HasSubstrMatcher>,
        __t_2: *const PolymorphicMatcher<HasSubstrMatcher>,
    ) {
        TupleImplStringHasSubstrMatcherPolymorphicMatcherStringHasSubstrMatcherPolymorphicMatcher::construct_with___forward_args::<*const PolymorphicMatcher<HasSubstrMatcher>, *const PolymorphicMatcher<HasSubstrMatcher>, *const PolymorphicMatcher<HasSubstrMatcher>, *const PolymorphicMatcher<HasSubstrMatcher>>(&raw mut (*this).__base, __forward_args { _empty: 0 }, __t, __t_2);
    }
}

impl TupleWriteBarrierKindValueArray {
    #[inline]
    pub unsafe fn with_t_machine_representation(
        __t: *const ParamGenerator<MachineRepresentation>,
        __t_2: *const ValueArray<WriteBarrierKind>,
    ) -> Self {
        Self {
            __base: TupleImplWriteBarrierKindValueArray::with_forward_args_machine_representation(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy_machine_representation(p1: *const Self) -> Self {
        Self { __base: TupleImplWriteBarrierKindValueArray::new_copy_machine_representation(&raw const (*p1).__base) }
    }

    #[inline]
    pub unsafe fn new_move_machine_representation(p1: *mut Self) -> Self {
        Self { __base: TupleImplWriteBarrierKindValueArray::new_move_machine_representation(&raw mut (*p1).__base) }
    }
}

impl TupleTestCaseDataParamGeneratorI32ValueArray {
    #[inline]
    pub unsafe fn with_t_i32(__t: ValueArray_2<i32>, __t_2: *const ParamGenerator<TestCaseData>) -> Self {
        Self {
            __base: TupleImplTestCaseDataParamGeneratorI32ValueArray::with___forward_args_4::<
                *const ParamGenerator<TestCaseData>,
            >(__forward_args { _empty: 0 }, __t, __t_2),
        }
    }

    #[inline]
    pub unsafe fn new_move_i32(p1: *mut Self) -> Self {
        Self { __base: TupleImplTestCaseDataParamGeneratorI32ValueArray::new_move_i32(&raw mut (*p1).__base) }
    }
}

impl TupleSharedFlagValueArray {
    #[inline]
    pub unsafe fn with_t_independent_value_type(
        __t: *const ValueArray_4<IndependentValueType, IndependentHeapType>,
        __t_2: ValueArraySharedFlagTag,
    ) -> Self {
        Self {
            __base: TupleImplSharedFlagValueArray::with_forward_args_independent_value_type(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl tuple<Domain<Value>> {
    #[inline]
    pub unsafe fn construct_from_move_value(this: *mut Self, __u: *mut Domain<Value>) {
        TupleImplIntegerSequence::<Domain<Value>>::construct_with_forward_args_value(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
        );
    }

    #[inline]
    pub unsafe fn construct_move_value(this: *mut Self, p1: *mut Self) {
        TupleImplIntegerSequence::<Domain<Value>>::construct_move_usize(&raw mut (*this).__base, &raw mut (*p1).__base);
    }
}

impl TupleI32ArbitraryImplBool {
    #[inline]
    pub unsafe fn construct_with_u_i32_arbitrary_impl(
        this: *mut Self,
        __u: *mut ArbitraryImpl<i32>,
        __u_2: *mut ArbitraryImpl<i32>,
        __u_3: *mut SequenceContainerOfImplU8,
        __u_4: *mut ArbitraryImplBool,
    ) {
        TupleImplI32ArbitraryImplBool::construct_i32_arbitrary_impl(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
            __u_4,
        );
    }
}

impl TupleValueDomainString {
    #[inline]
    pub unsafe fn construct_with_u_value(this: *mut Self, __u: *mut ArbitraryImplString, __u_2: *mut Domain<Value>) {
        TupleImplValueDomainString::construct_with_forward_args_value(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_move_string(this: *mut Self, p1: *mut Self) {
        TupleImplValueDomainString::construct_move_string(&raw mut (*this).__base, &raw mut (*p1).__base);
    }
}

impl TupleCopyableAnyCopyableAny_2 {
    #[inline]
    pub unsafe fn with_u_copyable_any(__u: *mut CopyableAny, __u_2: *mut CopyableAny, __u_3: *mut CopyableAny) -> Self {
        Self {
            __base: TupleImplCopyableAnyCopyableAnyIntegerSequence_2::with_forward_args_copyable_any(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
            ),
        }
    }
}

impl TupleOpKindElementOfImplThenSettleKind {
    #[inline]
    pub unsafe fn construct_with_u_then_settle_kind(
        this: *mut Self,
        __u: *mut ElementOfImpl<ThenSettleKind>,
        __u_2: *mut ElementOfImpl<OpKind>,
        __u_3: *mut ArbitraryImpl<u8>,
    ) {
        TupleImplOpKindElementOfImplThenSettleKind::construct_with_forward_args_then_settle_kind(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }

    #[inline]
    pub unsafe fn construct_move_then_settle_kind(this: *mut Self, p1: *mut Self) {
        TupleImplOpKindElementOfImplThenSettleKind::construct_move_then_settle_kind(
            &raw mut (*this).__base,
            &raw mut (*p1).__base,
        );
    }
}

impl TupleSimd128ArrayAggregateOfImpl {
    #[inline]
    pub unsafe fn construct_with_u_wasm_opcode(
        this: *mut Self,
        __u: *mut ElementOfImplWasmOpcode,
        __u_2: *mut AggregateOfImplSimd128Domain,
        __u_3: *mut InRangeImpl<i32>,
        __u_4: *mut ArbitraryImplBool,
    ) {
        TupleImplSimd128ArrayAggregateOfImpl::construct_simd128(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
            __u_4,
        );
    }
}

impl TupleCopyableAnyElementOfImplCorpusType_2 {
    #[inline]
    pub unsafe fn with_u_copyable_any(
        __u: ElementOfImplCorpusType,
        __u_2: *mut CopyableAny,
        __u_3: *mut CopyableAny,
    ) -> Self {
        Self {
            __base: TupleImplCopyableAnyElementOfImplCorpusType_2::with_forward_args_copyable_any(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy_element_of_impl_corpus_type(p1: *const Self) -> Self {
        Self { __base: TupleImplCopyableAnyElementOfImplCorpusType_2::new_copy_usize(&raw const (*p1).__base) }
    }
}

impl tuple_2<ElementOfImplCorpusType, CopyableAny> {
    #[inline]
    pub unsafe fn with_u_element_of_impl_corpus_type(__u: ElementOfImplCorpusType, __u_2: *mut CopyableAny) -> Self {
        Self {
            __base: __tuple_impl::<ElementOfImplCorpusType, CopyableAny>::with___forward_args_4::<*mut CopyableAny>(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy_element_of_impl_corpus_type(p1: *const Self) -> Self {
        Self {
            __base: __tuple_impl::<ElementOfImplCorpusType, CopyableAny>::new_copy_element_of_impl_corpus_type(
                &raw const (*p1).__base,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_move_element_of_impl_corpus_type(p1: *mut Self) -> Self {
        Self {
            __base: __tuple_impl::<ElementOfImplCorpusType, CopyableAny>::new_move_element_of_impl_corpus_type(
                &raw mut (*p1).__base,
            ),
        }
    }
}

impl TupleElementOfImplCorpusTypeCopyableAny_2 {
    #[inline]
    pub unsafe fn with_u_element_of_impl_corpus_type(
        __u: ElementOfImplCorpusType,
        __u_2: ElementOfImplCorpusType,
        __u_3: *mut CopyableAny,
        __u_4: *mut CopyableAny,
    ) -> Self {
        Self {
            __base: TupleImplElementOfImplCorpusType3CopyableAny_2::with_forward_args_element_of_impl_corpus_type(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
                __u_4,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy_element_of_impl_corpus_type(p1: *const Self) -> Self {
        Self {
            __base: TupleImplElementOfImplCorpusType3CopyableAny_2::new_copy_element_of_impl_corpus_type(
                &raw const (*p1).__base,
            ),
        }
    }
}

impl TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny {
    #[inline]
    pub unsafe fn with_u(
        __u: ElementOfImplCorpusType,
        __u_2: ElementOfImplCorpusType,
        __u_3: ElementOfImplCorpusType,
        __u_4: ElementOfImplCorpusType,
        __u_5: *mut tuple_2<CopyableAny, CopyableAny>,
        __u_6: *mut VariantI32,
        __u_7: *mut u8,
        __u_8: *mut i32,
        __u_9: *mut bool,
    ) -> Self {
        Self {
            __base: TupleImplElementOfImplCorpusTypeIntegerSequenceCopyableAny::new_element_of_impl_corpus_type(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
                __u_4,
                __u_5,
                __u_6,
                __u_7,
                __u_8,
                __u_9,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self { __base: TupleImplElementOfImplCorpusTypeIntegerSequenceCopyableAny::new_copy(&raw const (*p1).__base) }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { __base: TupleImplElementOfImplCorpusTypeIntegerSequenceCopyableAny::new_move(&raw mut (*p1).__base) }
    }
}

impl TupleElementOfImplCorpusTypeU8U8 {
    #[inline]
    pub unsafe fn new(
        __u: ElementOfImplCorpusType,
        __u_2: ElementOfImplCorpusType,
        __u_3: u8,
        __u_4: u8,
        __u_5: ElementOfImplCorpusType,
        __u_6: ElementOfImplCorpusType,
        __u_7: u8,
        __u_8: u8,
        __u_9: ElementOfImplCorpusType,
        __u_10: u8,
        __u_11: bool,
        __u_12: ElementOfImplCorpusType,
        __u_13: bool,
    ) -> Self {
        Self {
            __base: TupleImplElementOfImplCorpusTypeU8::new(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
                __u_4,
                __u_5,
                __u_6,
                __u_7,
                __u_8,
                __u_9,
                __u_10,
                __u_11,
                __u_12,
                __u_13,
            ),
        }
    }
}

impl TupleCopyableAnyTupleCopyableAny {
    #[inline]
    pub unsafe fn with_u_copyable_any_tuple(
        __u: ElementOfImplCorpusType,
        __u_2: *mut TupleCopyableAnyCopyableAny_2,
        __u_3: *mut i32,
        __u_4: *mut bool,
    ) -> Self {
        Self {
            __base: TupleImplCopyableAnyTupleCopyableAny::with_forward_args_copyable_any_tuple(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
                __u_4,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy_copyable_any_tuple(p1: *const Self) -> Self {
        Self { __base: TupleImplCopyableAnyTupleCopyableAny::new_copy_copyable_any_tuple(&raw const (*p1).__base) }
    }
}

impl TupleSharedFlagElementOfImpl {
    #[inline]
    pub unsafe fn construct_with_u_generic_kind(
        this: *mut Self,
        __u: *mut VariantOfImplGenericKind,
        __u_2: *mut ElementOfImplSharedFlag,
        __u_3: *mut ElementOfImpl<Nullability>,
    ) {
        TupleImplSharedFlagElementOfImpl::construct_with_forward_args_generic_kind(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }
}

impl TupleBoolArbitraryImpl {
    #[inline]
    pub unsafe fn construct_with_u_function_type(
        this: *mut Self,
        __u: *mut VariantOfImplFunctionType,
        __u_2: *mut ArbitraryImplBool,
        __u_3: *mut OneOfImplU32,
    ) {
        TupleImplBoolArbitraryImpl::construct_with_forward_args_function_type(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }

    #[inline]
    pub unsafe fn construct_move_function_type(this: *mut Self, p1: *mut Self) {
        TupleImplBoolArbitraryImpl::construct_move_function_type(&raw mut (*this).__base, &raw mut (*p1).__base);
    }
}

impl TupleCopyableAnyASTNode_2 {
    #[inline]
    pub unsafe fn construct_with_u_ast_node(
        this: *mut Self,
        __u: *mut ASTNode,
        __u_2: *mut CopyableAny,
        __u_3: *mut CopyableAny,
    ) {
        TupleImplCopyableAnyASTNode_2::construct_with_forward_args_ast_node(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }

    #[inline]
    pub unsafe fn construct_copy_ast_node(this: *mut Self, p1: *const Self) {
        TupleImplCopyableAnyASTNode_2::construct_copy_ast_node(&raw mut (*this).__base, &raw const (*p1).__base);
    }
}

impl TupleI32U8U8 {
    #[inline]
    pub unsafe fn with_u_i32(__u: i32, __u_2: i32, __u_3: *mut VectorWasmType, __u_4: *mut bool) -> Self {
        Self {
            __base: TupleImplI32U8_2_2::with___forward_args_i32(__forward_args { _empty: 0 }, __u, __u_2, __u_3, __u_4),
        }
    }

    #[inline]
    pub unsafe fn construct_copy_i32(this: *mut Self, p1: *const Self) {
        TupleImplI32U8_2_2::construct_copy_i32(&raw mut (*this).__base, &raw const (*p1).__base);
    }
}

impl TupleI32U8U8Allocator {
    #[inline]
    pub unsafe fn with_u_i32(__u: i32, __u_2: i32, __u_3: *mut VectorWasmType) -> Self {
        Self { __base: TupleImplI32U8U8::with___forward_args_i32(__forward_args { _empty: 0 }, __u, __u_2, __u_3) }
    }

    #[inline]
    pub unsafe fn construct_copy_i32(this: *mut Self, p1: *const Self) {
        TupleImplI32U8U8::construct_copy_i32(&raw mut (*this).__base, &raw const (*p1).__base);
    }
}

impl TupleFuzzExtMulPairwiseTreeSimd128 {
    #[inline]
    pub unsafe fn with_u_fuzz_ext_mul_pairwise_tree(
        __u: *mut array<Simd128, 4>,
        __u_2: *mut FuzzExtMulPairwiseTree,
        __u_3: i32,
        __u_4: bool,
    ) -> Self {
        Self {
            __base: TupleImplFuzzExtMulPairwiseTreeSimd128::with_forward_args_fuzz_ext_mul_pairwise_tree(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
                __u_4,
            ),
        }
    }
}

impl TupleI32OptionalBool {
    #[inline]
    pub unsafe fn construct_with_u_i32_optional(
        this: *mut Self,
        __u: optional<i32>,
        __u_2: optional<i32>,
        __u_3: *mut optional_2<VectorWasmType, OptionalMoveBaseU8Vector>,
        __u_4: *mut optional<bool>,
    ) {
        TupleImplI32OptionalBool::construct_i32_optional(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
            __u_4,
        );
    }
}

impl TupleCopyableAnyCopyableAnyTupleCopyableAny {
    #[inline]
    pub unsafe fn with_u_copyable_any(
        __u: *mut TupleCopyableAnyCopyableAnyCopyableAny_2,
        __u_2: *mut CopyableAny,
        __u_3: *mut i32,
        __u_4: *mut bool,
    ) -> Self {
        Self {
            __base: TupleImplCopyableAnyCopyableAnyTupleCopyableAny::with_forward_args_copyable_any(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
                __u_4,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy_copyable_any(p1: *const Self) -> Self {
        Self { __base: TupleImplCopyableAnyCopyableAnyTupleCopyableAny::new_copy_copyable_any(&raw const (*p1).__base) }
    }
}

impl TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType {
    #[inline]
    pub unsafe fn from_u_element_of_impl_corpus_type(
        __u: *mut tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    ) -> Self {
        Self { __base: TupleImplIntegerSequenceElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType::with_forward_args_element_of_impl_corpus_type(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleMember {
    #[inline]
    pub unsafe fn with_u_member(
        __u: *mut UniquePtrThreadStruct,
        __u_2: *mut rt::MemberFn,
        __u_3: *mut *mut __async_assoc_state,
    ) -> Self {
        Self { __base: TupleImplMember::with___forward_args_member(__forward_args { _empty: 0 }, __u, __u_2, __u_3) }
    }
}

impl TupleF64Task {
    #[inline]
    pub unsafe fn with_u_f64(__u: *mut UniquePtrTask, __u_2: *mut f64, __u_3: *const SourceLocation) -> Self {
        Self { __base: TupleImplF64Task::with___forward_args_f64(__forward_args { _empty: 0 }, __u, __u_2, __u_3) }
    }
}

impl TupleBoolElementOfImplCorpusType {
    #[inline]
    pub unsafe fn construct_with_u_element_of_impl_corpus_type(
        this: *mut Self,
        __u: *mut VariantTupleVariantTupleVariantTupleListTuple,
        __u_2: *mut bool,
        __u_3: *mut VariantU32ElementOfImplCorpusType,
    ) {
        TupleImplBoolElementOfImplCorpusType::construct_with_forward_args_element_of_impl_corpus_type(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }

    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, p1: *const Self) {
        TupleImplBoolElementOfImplCorpusType::construct_copy_element_of_impl_corpus_type(
            &raw mut (*this).__base,
            &raw const (*p1).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move_element_of_impl_corpus_type(this: *mut Self, p1: *mut Self) {
        TupleImplBoolElementOfImplCorpusType::construct_move_element_of_impl_corpus_type(
            &raw mut (*this).__base,
            &raw mut (*p1).__base,
        );
    }
}

impl TupleBoolParamIteratorValueType {
    #[inline]
    pub unsafe fn with_u_bool(
        __u: *mut ParamIterator<ValueType>,
        __u_2: *mut ParamIterator<bool>,
        __u_3: *mut ParamIteratorSharedFlag,
    ) -> Self {
        Self {
            __base: TupleImplBoolParamIteratorValueType::with_forward_args_bool_param_iterator(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
            ),
        }
    }
}

impl TupleSimd128ArraySimd128 {
    #[inline]
    pub unsafe fn with_u_simd128(__u: WasmOpcode, __u_2: *mut array<Simd128, 3>, __u_3: i32, __u_4: bool) -> Self {
        Self {
            __base: TupleImplSimd128ArraySimd128::with_forward_args_simd128(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
                __u_4,
            ),
        }
    }
}

impl TupleWasmOpcodeWasmOpcodeSimd128 {
    #[inline]
    pub unsafe fn with_u(
        __u: WasmOpcode,
        __u_2: WasmOpcode,
        __u_3: WasmOpcode,
        __u_4: WasmOpcode,
        __u_5: *mut array<Simd128, 2>,
        __u_6: i32,
        __u_7: u8,
        __u_8: i32,
        __u_9: bool,
    ) -> Self {
        Self {
            __base: TupleImplWasmOpcodeWasmOpcodeSimd128::new_wasm_opcode(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
                __u_4,
                __u_5,
                __u_6,
                __u_7,
                __u_8,
                __u_9,
            ),
        }
    }
}

impl TupleCopyableAnyStringBasicString {
    #[inline]
    pub unsafe fn construct_copy_string(this: *mut Self, p1: *const Self) {
        TupleImplCopyableAnyStringBasicString::construct_copy_usize___integer_sequence(
            &raw mut (*this).__base,
            &raw const (*p1).__base,
        );
    }
}

impl tuple_2<ListVariant, ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn construct_move_variant(this: *mut Self, p1: *mut Self) {
        __tuple_impl::<ListVariant, ElementOfImplCorpusType>::construct_move_variant(
            &raw mut (*this).__base,
            &raw mut (*p1).__base,
        );
    }
}

impl rt::Destroy for TupleCopyableAnyCopyableAnyCopyableAny_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyCopyableAnyCopyableAny_2) {
        TupleCopyableAnyCopyableAnyCopyableAny_2::destroy(this)
    }
}

impl rt::Destroy for TupleCopyableAnyCopyableAny_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyCopyableAny_2) { TupleCopyableAnyCopyableAny_2::destroy(this) }
}

impl rt::Destroy for tuple_2<CopyableAny, CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple_2<CopyableAny, CopyableAny>) {
        tuple_2::<CopyableAny, CopyableAny>::destroy(this)
    }
}

impl rt::Destroy for tuple<CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<CopyableAny>) { tuple::<CopyableAny>::destroy(this) }
}

impl rt::Destroy for TupleCopyableAnyElementOfImplCorpusType_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyElementOfImplCorpusType_2) {
        TupleCopyableAnyElementOfImplCorpusType_2::destroy_2(this)
    }
}

impl rt::Destroy for tuple_2<ElementOfImplCorpusType, CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple_2<ElementOfImplCorpusType, CopyableAny>) {
        tuple_2::<ElementOfImplCorpusType, CopyableAny>::destroy_2(this)
    }
}

impl rt::Destroy for TupleElementOfImplCorpusTypeCopyableAny_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleElementOfImplCorpusTypeCopyableAny_2) {
        TupleElementOfImplCorpusTypeCopyableAny_2::destroy_3(this)
    }
}

impl rt::Destroy for TupleCopyableAnyTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyTupleCopyableAny) { TupleCopyableAnyTupleCopyableAny::destroy_4(this) }
}

impl rt::Destroy for TupleCopyableAnyASTNode_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyASTNode_2) { TupleCopyableAnyASTNode_2::destroy(this) }
}

impl rt::Destroy for TupleI32U8U8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleI32U8U8) { TupleI32U8U8::destroy_5(this) }
}

impl rt::Destroy for TupleI32U8U8Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleI32U8U8Allocator) { TupleI32U8U8Allocator::destroy_4(this) }
}

impl rt::Destroy for tuple<ListCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ListCopyableAny>) { tuple::<ListCopyableAny>::destroy(this) }
}

impl rt::Destroy for tuple_2<ListI32Allocator, ListI32Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple_2<ListI32Allocator, ListI32Allocator>) {
        tuple_2::<ListI32Allocator, ListI32Allocator>::destroy_3(this)
    }
}

impl rt::Destroy for TupleElementOfImplCorpusTypeListU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleElementOfImplCorpusTypeListU8) {
        TupleElementOfImplCorpusTypeListU8::destroy_u8_tuple_list_tuple_list(this)
    }
}

impl rt::Destroy for tuple<ListString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ListString>) { tuple::<ListString>::destroy(this) }
}

impl rt::Destroy
    for tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >,
    ) {
        tuple_2::<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >::destroy_3(this)
    }
}

impl rt::Destroy for tuple_2<ListVariant, ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple_2<ListVariant, ElementOfImplCorpusType>) {
        tuple_2::<ListVariant, ElementOfImplCorpusType>::destroy_4(this)
    }
}

impl rt::Destroy for tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>) {
        tuple::<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>::destroy_element_of_impl_corpus_type(
            this,
        )
    }
}

impl rt::Destroy for tuple<ListTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ListTuple>) { tuple::<ListTuple>::destroy(this) }
}

impl rt::Destroy for TupleCopyableAnyOptionalCopyableAnyOptional {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyOptionalCopyableAnyOptional) {
        TupleCopyableAnyOptionalCopyableAnyOptional::destroy(this)
    }
}

impl rt::Destroy for TupleCopyableAnyOptionalCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyOptionalCopyableAny) {
        TupleCopyableAnyOptionalCopyableAny::destroy(this)
    }
}

impl rt::Destroy for TupleCopyableAnyOptionalCopyableAny_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyOptionalCopyableAny_2) {
        TupleCopyableAnyOptionalCopyableAny_2::destroy(this)
    }
}

impl rt::Destroy for TupleCopyableAnyOptionalElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyOptionalElementOfImplCorpusType) {
        TupleCopyableAnyOptionalElementOfImplCorpusType::destroy_2(this)
    }
}

impl rt::Destroy for TupleCopyableAnyOptionalElementOfImplCorpusType_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyOptionalElementOfImplCorpusType_2) {
        TupleCopyableAnyOptionalElementOfImplCorpusType_2::destroy_2(this)
    }
}

impl rt::Destroy for TupleElementOfImplCorpusTypeOptionalCopyableAnyOptional {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleElementOfImplCorpusTypeOptionalCopyableAnyOptional) {
        TupleElementOfImplCorpusTypeOptionalCopyableAnyOptional::destroy_3(this)
    }
}

impl rt::Destroy for TupleCopyableAnyTupleOptional {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyTupleOptional) { TupleCopyableAnyTupleOptional::destroy_4(this) }
}

impl rt::Destroy for TupleCopyableAnyOptionalASTNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyOptionalASTNode) { TupleCopyableAnyOptionalASTNode::destroy(this) }
}

impl rt::Destroy for TupleI32OptionalBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleI32OptionalBool) { TupleI32OptionalBool::destroy_5(this) }
}

impl rt::Destroy for TupleI32Optional {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleI32Optional) { TupleI32Optional::destroy_4(this) }
}

impl rt::Destroy for TupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAny) { TupleCopyableAny::destroy(this) }
}

impl rt::Destroy for TupleI32ListOptional {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleI32ListOptional) { TupleI32ListOptional::destroy_5(this) }
}

impl rt::Destroy for TupleElementOfImplCorpusTypeListOptional {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleElementOfImplCorpusTypeListOptional) {
        TupleElementOfImplCorpusTypeListOptional::destroy_u8_tuple_list_tuple_list_optional(this)
    }
}

impl rt::Destroy for TupleElementOfImplCorpusTypeTupleVariantTupleListOptional {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleElementOfImplCorpusTypeTupleVariantTupleListOptional) {
        TupleElementOfImplCorpusTypeTupleVariantTupleListOptional::destroy_5(this)
    }
}

impl rt::Destroy for TupleElementOfImplCorpusTypeOptionalVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleElementOfImplCorpusTypeOptionalVariant) {
        TupleElementOfImplCorpusTypeOptionalVariant::destroy_4(this)
    }
}

impl rt::Destroy for TupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleTuple) { TupleTuple::destroy_tuple(this) }
}

impl rt::Destroy for TupleVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleVariant) { TupleVariant::destroy(this) }
}

impl rt::Destroy for TupleCopyableAnyOptionalString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyOptionalString) { TupleCopyableAnyOptionalString::destroy(this) }
}

impl rt::Destroy for tuple_2<OptionalStringBasicString, OptionalStringBasicString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple_2<OptionalStringBasicString, OptionalStringBasicString>) {
        tuple_2::<OptionalStringBasicString, OptionalStringBasicString>::destroy(this)
    }
}

impl rt::Destroy for tuple<OptionalStringBasicString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<OptionalStringBasicString>) { tuple::<OptionalStringBasicString>::destroy(this) }
}

impl rt::Destroy for TupleCopyableAnyOptionalBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyOptionalBool) { TupleCopyableAnyOptionalBool::destroy_6(this) }
}

impl rt::Destroy for tuple<OptionalCopyableAnyTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<OptionalCopyableAnyTuple>) { tuple::<OptionalCopyableAnyTuple>::destroy(this) }
}

impl rt::Destroy for TupleU8TupleListTupleListTupleOptional {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleU8TupleListTupleListTupleOptional) {
        TupleU8TupleListTupleListTupleOptional::destroy_u8_tuple_list_tuple_list_tuple_optional(this)
    }
}

impl rt::Destroy for TupleI32OptionalI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleI32OptionalI32Vector) { TupleI32OptionalI32Vector::destroy_4(this) }
}

impl rt::Destroy for tuple_2<SetI32Allocator, SetI32Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple_2<SetI32Allocator, SetI32Allocator>) {
        tuple_2::<SetI32Allocator, SetI32Allocator>::destroy(this)
    }
}

impl rt::Destroy for TupleCopyableAnyStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyStringBasicString) { TupleCopyableAnyStringBasicString::destroy(this) }
}

impl rt::Destroy for TupleStringBasicStringString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleStringBasicStringString) { TupleStringBasicStringString::destroy(this) }
}

impl rt::Destroy for TupleFlagsFlagsU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleFlagsFlagsU8) { TupleFlagsFlagsU8::destroy_5(this) }
}

impl rt::Destroy for TupleFlagsFlagsU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleFlagsFlagsU16) { TupleFlagsFlagsU16::destroy_5(this) }
}

impl rt::Destroy for tuple<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<basic_string<i8>>) { tuple::<basic_string<i8>>::destroy(this) }
}

impl rt::Destroy for TupleCopyableAnyCopyableAnyTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyCopyableAnyTupleCopyableAny) {
        TupleCopyableAnyCopyableAnyTupleCopyableAny::destroy_6(this)
    }
}

impl rt::Destroy for tuple<tuple<CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<tuple<CopyableAny>>) { tuple::<tuple<CopyableAny>>::destroy(this) }
}

impl rt::Destroy for tuple<TupleElementOfImplCorpusTypeListU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<TupleElementOfImplCorpusTypeListU8>) {
        tuple::<TupleElementOfImplCorpusTypeListU8>::destroy_u8_tuple_list_tuple_list_tuple(this)
    }
}

impl rt::Destroy for tuple_2<UniquePtrIdleTask, *const SourceLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple_2<UniquePtrIdleTask, *const SourceLocation>) {
        tuple_2::<UniquePtrIdleTask, *const SourceLocation>::destroy_4(this)
    }
}

impl rt::Destroy for tuple_2<UniquePtrTask, *const SourceLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple_2<UniquePtrTask, *const SourceLocation>) {
        tuple_2::<UniquePtrTask, *const SourceLocation>::destroy_4(this)
    }
}

impl rt::Destroy for TupleF64Task {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleF64Task) { TupleF64Task::destroy_6(this) }
}

impl rt::Destroy for TupleBoolElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleBoolElementOfImplCorpusType) { TupleBoolElementOfImplCorpusType::destroy_6(this) }
}

impl rt::Destroy for tuple_2<VectorI32Allocator, i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple_2<VectorI32Allocator, i32>) {
        tuple_2::<VectorI32Allocator, i32>::destroy_4(this)
    }
}

impl rt::Destroy for tuple<VectorModuleAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<VectorModuleAllocator>) { tuple::<VectorModuleAllocator>::destroy_module(this) }
}

impl rt::Destroy for tuple<Matcher<GCConfig>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<Matcher<GCConfig>>) { tuple::<Matcher<GCConfig>>::destroy(this) }
}

impl rt::Destroy for tuple<Matcher<f64>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<Matcher<f64>>) { tuple::<Matcher<f64>>::destroy(this) }
}

impl rt::Destroy for TupleSourceLocationTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleSourceLocationTask) { TupleSourceLocationTask::destroy(this) }
}

impl rt::Destroy for tuple<Matcher<usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<Matcher<usize>>) { tuple::<Matcher<usize>>::destroy(this) }
}

impl rt::Destroy for TupleU32Matcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleU32Matcher) { TupleU32Matcher::destroy(this) }
}

impl rt::Destroy for TupleObjectLocalMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleObjectLocalMatcher) { TupleObjectLocalMatcher::destroy(this) }
}

impl rt::Destroy for TupleSharedArrayBufferLocalMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleSharedArrayBufferLocalMatcher) {
        TupleSharedArrayBufferLocalMatcher::destroy(this)
    }
}

impl rt::Destroy for tuple<Matcher<*mut Isolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<Matcher<*mut Isolate>>) { tuple::<Matcher<*mut Isolate>>::destroy(this) }
}

impl rt::Destroy for TupleNodePtrMatcherNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleNodePtrMatcherNode) { TupleNodePtrMatcherNode::destroy(this) }
}

impl rt::Destroy for TupleNodePtrMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleNodePtrMatcher) { TupleNodePtrMatcher::destroy(this) }
}

impl rt::Destroy for tuple<Matcher<*mut Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<Matcher<*mut Node>>) { tuple::<Matcher<*mut Node>>::destroy(this) }
}

impl rt::Destroy for TupleFnBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleFnBool) { TupleFnBool::destroy_4(this) }
}

impl rt::Destroy for tuple<CartesianProductHolderMachineRepresentation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<CartesianProductHolderMachineRepresentation>) {
        tuple::<CartesianProductHolderMachineRepresentation>::destroy(this)
    }
}

impl rt::Destroy for tuple<CartesianProductHolderMachineType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<CartesianProductHolderMachineType>) {
        tuple::<CartesianProductHolderMachineType>::destroy(this)
    }
}

impl rt::Destroy for tuple<CartesianProductHolderI32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<CartesianProductHolderI32>) { tuple::<CartesianProductHolderI32>::destroy(this) }
}

impl rt::Destroy for tuple<CartesianProductHolderTestCaseData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<CartesianProductHolderTestCaseData>) {
        tuple::<CartesianProductHolderTestCaseData>::destroy(this)
    }
}

impl rt::Destroy for TupleTestCaseDataParamGeneratorI32ParamGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleTestCaseDataParamGeneratorI32ParamGenerator) {
        TupleTestCaseDataParamGeneratorI32ParamGenerator::destroy(this)
    }
}

impl rt::Destroy for TupleGtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleGtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure) {
        TupleGtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure::destroy(this)
    }
}

impl rt::Destroy for TupleMachineRepresentationTupleParamGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleMachineRepresentationTupleParamGenerator) {
        TupleMachineRepresentationTupleParamGenerator::destroy(this)
    }
}

impl rt::Destroy for TupleWriteBarrierKindParamGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleWriteBarrierKindParamGenerator) {
        TupleWriteBarrierKindParamGenerator::destroy(this)
    }
}

impl rt::Destroy for tuple<ParamGenerator<ElementAccess>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ParamGenerator<ElementAccess>>) {
        tuple::<ParamGenerator<ElementAccess>>::destroy(this)
    }
}

impl rt::Destroy for tuple<ParamGenerator<SharedOperator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ParamGenerator<SharedOperator>>) {
        tuple::<ParamGenerator<SharedOperator>>::destroy(this)
    }
}

impl rt::Destroy for tuple<ParamGenerator<js_operator_unittest::SharedOperator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ParamGenerator<js_operator_unittest::SharedOperator>>) {
        tuple::<ParamGenerator<js_operator_unittest::SharedOperator>>::destroy(this)
    }
}

impl rt::Destroy for tuple<ParamGenerator<PureOperator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ParamGenerator<PureOperator>>) {
        tuple::<ParamGenerator<PureOperator>>::destroy(this)
    }
}

impl rt::Destroy for tuple<ParamGenerator<BinaryOperation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ParamGenerator<BinaryOperation>>) {
        tuple::<ParamGenerator<BinaryOperation>>::destroy(this)
    }
}

impl rt::Destroy for tuple<ParamGenerator<LoadWithToInt64Extension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ParamGenerator<LoadWithToInt64Extension>>) {
        tuple::<ParamGenerator<LoadWithToInt64Extension>>::destroy(this)
    }
}

impl rt::Destroy for tuple<ParamGenerator<MachInst>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ParamGenerator<MachInst>>) { tuple::<ParamGenerator<MachInst>>::destroy(this) }
}

impl rt::Destroy for tuple<ParamGenerator<MemoryAccess>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ParamGenerator<MemoryAccess>>) {
        tuple::<ParamGenerator<MemoryAccess>>::destroy(this)
    }
}

impl rt::Destroy for tuple<ParamGenerator<AddOrSub128>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ParamGenerator<AddOrSub128>>) {
        tuple::<ParamGenerator<AddOrSub128>>::destroy(this)
    }
}

impl rt::Destroy for tuple<ParamGenerator<ArchShuffle>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ParamGenerator<ArchShuffle>>) {
        tuple::<ParamGenerator<ArchShuffle>>::destroy(this)
    }
}

impl rt::Destroy for tuple<ParamGenerator<BoundedLoop>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ParamGenerator<BoundedLoop>>) {
        tuple::<ParamGenerator<BoundedLoop>>::destroy(this)
    }
}

impl rt::Destroy for tuple<ParamGenerator<BoundedPartialLoop>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ParamGenerator<BoundedPartialLoop>>) {
        tuple::<ParamGenerator<BoundedPartialLoop>>::destroy(this)
    }
}

impl rt::Destroy for tuple<ParamGenerator<OverflowBinopOp>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ParamGenerator<OverflowBinopOp>>) {
        tuple::<ParamGenerator<OverflowBinopOp>>::destroy(this)
    }
}

impl rt::Destroy for tuple<ParamGenerator<ShuffleWithZeroInput>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ParamGenerator<ShuffleWithZeroInput>>) {
        tuple::<ParamGenerator<ShuffleWithZeroInput>>::destroy(this)
    }
}

impl rt::Destroy for tuple<ParamGenerator<SwizzleConstants>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ParamGenerator<SwizzleConstants>>) {
        tuple::<ParamGenerator<SwizzleConstants>>::destroy(this)
    }
}

impl rt::Destroy for TupleBoolParamGeneratorValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleBoolParamGeneratorValueType) { TupleBoolParamGeneratorValueType::destroy(this) }
}

impl rt::Destroy for TupleSharedFlagParamGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleSharedFlagParamGenerator) { TupleSharedFlagParamGenerator::destroy(this) }
}

impl rt::Destroy for tuple<ModuleGraphSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ModuleGraphSpec>) { tuple::<ModuleGraphSpec>::destroy(this) }
}

impl rt::Destroy for TupleWasmOpcodeFuzzBinopOpFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp) {
        TupleWasmOpcodeFuzzBinopOpFuzzBinopOp::destroy_wasm_opcode(this)
    }
}

// get

#[inline]
pub unsafe fn get_0(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const FuzzExtMulPairwiseOp {
    __tuple_leaf::<0, *const FuzzExtMulPairwiseOp>::get_2(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_1(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const FuzzExtMulPairwiseOp {
    __tuple_leaf::<1, *const FuzzExtMulPairwiseOp>::get_2(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_2(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const WasmOpcode {
    __tuple_leaf::<2, *const WasmOpcode>::get_2(&raw mut (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_3(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const u8 {
    __tuple_leaf::<3, *const u8>::get_2(&raw mut (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_4(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const bool {
    __tuple_leaf::<4, *const bool>::get_2(&raw mut (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_5(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const WasmOpcode {
    __tuple_leaf::<5, *const WasmOpcode>::get_2(&raw mut (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_6(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const bool {
    __tuple_leaf::<6, *const bool>::get_2(&raw mut (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_u8_0(__t: *const tuple_13<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    TupleLeafU8InRangeImpl0::get_const(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_u8_10(__t: *const tuple_13<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    TupleLeafU8InRangeImpl10::get_const(&raw const (*__t).__base.base___tuple_leaf__________)
}

#[inline]
pub unsafe fn get_u8_11(__t: *const tuple_13<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    TupleLeafU8InRangeImpl11::get_const(&raw const (*__t).__base.base___tuple_leaf___________)
}

#[inline]
pub unsafe fn get_u8_12(__t: *const tuple_13<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    TupleLeafU8InRangeImpl12::get_const(&raw const (*__t).__base.base___tuple_leaf____________)
}

#[inline]
pub unsafe fn get_u8_13(__t: *const tuple_13<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    TupleLeafU8InRangeImpl13::get_const(&raw const (*__t).__base.base___tuple_leaf_____________)
}

#[inline]
pub unsafe fn get_u8_14(__t: *const tuple_13<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    TupleLeafU8InRangeImpl14::get_const(&raw const (*__t).__base.base___tuple_leaf______________)
}

#[inline]
pub unsafe fn get_u8_15(__t: *const tuple_13<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    TupleLeafU8InRangeImpl15::get_const(&raw const (*__t).__base.base___tuple_leaf_______________)
}

#[inline]
pub unsafe fn get_u8_1(__t: *const tuple_13<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    TupleLeafU8InRangeImpl1::get_const(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_u8_2(__t: *const tuple_13<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    TupleLeafU8InRangeImpl2::get_const(&raw const (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_u8_3(__t: *const tuple_13<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    TupleLeafU8InRangeImpl3::get_const(&raw const (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_u8_4(__t: *const tuple_13<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    TupleLeafU8InRangeImpl4::get_const(&raw const (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_u8_5(__t: *const tuple_13<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    TupleLeafU8InRangeImpl5::get_const(&raw const (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_u8_6(__t: *const tuple_13<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    TupleLeafU8InRangeImpl6::get_const(&raw const (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_u8_7(__t: *const tuple_13<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    TupleLeafU8InRangeImpl7::get_const(&raw const (*__t).__base.base___tuple_leaf_______)
}

#[inline]
pub unsafe fn get_u8_8(__t: *const tuple_13<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    TupleLeafU8InRangeImpl8::get_const(&raw const (*__t).__base.base___tuple_leaf________)
}

#[inline]
pub unsafe fn get_u8_9(__t: *const tuple_13<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    TupleLeafU8InRangeImpl9::get_const(&raw const (*__t).__base.base___tuple_leaf_________)
}

// tie

#[inline]
pub unsafe fn tie() -> tuple_5 { rt::zeroed!(tuple_5) }

#[inline]
pub unsafe fn tie_fuzz_ext_mul_pairwise_op(
    __t: *const FuzzExtMulPairwiseOp,
    __t_2: *const FuzzExtMulPairwiseOp,
    __t_3: *const WasmOpcode,
    __t_4: *const u8,
    __t_5: *const bool,
    __t_6: *const WasmOpcode,
    __t_7: *const bool,
) -> TupleFuzzExtMulPairwiseOp {
    TupleFuzzExtMulPairwiseOp::new(__t, __t_2, __t_3, __t_4, __t_5, __t_6, __t_7)
}

#[inline]
pub unsafe fn make_tuple_mutrtcvoid(__t: *const *mut rt::c_void) -> tuple<*mut rt::c_void> {
    tuple::<*mut rt::c_void>::from_t_mutrtcvoid(__t)
}

#[inline]
pub unsafe fn make_tuple_string(ret: *mut tuple<basic_string<i8>>, __t: *const basic_string<i8>) {
    tuple::<basic_string<i8>>::construct_from_string(ret, __t);
}

#[inline]
pub unsafe fn make_tuple_node_ptr_matcher(
    ret: *mut TupleNodePtrMatcherNode,
    __t: *mut Matcher<*mut Node>,
    __t_2: *mut Matcher<*mut Node>,
    __t_3: *mut Matcher<*mut Node>,
    __t_4: *mut Matcher<*mut Node>,
) {
    *ret = TupleNodePtrMatcherNode::with_u_move(__t, __t_2, __t_3, __t_4);
}

#[inline]
pub unsafe fn make_tuple_bool(
    ret: *mut TupleFnBool,
    __t: *mut CartesianProductHolderBoolParamGenerator,
    __t_2: Option<unsafe fn(*mut basic_string<i8>, TestParamInfoBool)>,
) {
    *ret = TupleFnBool::with_u_move_2(__t, __t_2);
}

#[inline]
pub unsafe fn make_tuple_path(
    ret: *mut TupleGtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure,
    __t: *mut ParamGenerator<path>,
    __t_2: *mut GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure,
) {
    *ret =
        TupleGtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure::new::<*mut ParamGenerator<path>>(__t, __t_2);
}

#[inline]
pub unsafe fn make_tuple_flag_and_name(
    __t: *mut ValueArray_3<FlagAndName>,
    __t_2: Option<unsafe fn(*mut basic_string<i8>, TestParamInfo<FlagAndName>)>,
) -> TupleFnFlagAndName {
    TupleFnFlagAndName::with_u_move_3(__t, __t_2)
}

#[inline]
pub unsafe fn make_tuple_node_ptr(
    __t: *mut Node,
    __t_2: *mut Node,
    __t_3: *mut Node,
    __t_4: *mut Node,
    __t_5: *mut Node,
) -> TupleNodePtrNodeNode_2 {
    TupleNodePtrNodeNode_2::with_t(__t, __t_2, __t_3, __t_4, __t_5)
}

#[inline]
pub unsafe fn eq(
    __x: *const tuple_2<*const LifetimePosition, *const LifetimePosition>,
    __y: *const tuple_2<*const LifetimePosition, *const LifetimePosition>,
) -> bool {
    __tuple_compare_equal_2(__x, __y)
}

#[inline]
pub unsafe fn __apply_tuple_impl_field_type(
    __f: *mut AggregateOfImplInitClosureYes,
    __t: *mut tuple<AggregateOfImplConstructorOfClosure>,
    p3: IntegerSequenceUsize,
) -> TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType {
    __invoke_field_type(__f, get::<AggregateOfImplConstructorOfClosure>(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_wasm_opcode_element_of_impl_tuple_ref_init_closure(
    ret: *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    __f: *mut AggregateOfImplInitClosureWasmOpcodeElementOfImplSimd128,
    __t: *mut TupleWasmOpcodeElementOfImplSimd128,
    p3: IntegerSequenceUsize1_6,
) {
    __invoke_wasm_opcode_element_of_impl_ref_simd128(
        ret,
        __f,
        get_0_9::<
            ElementOfImplWasmOpcode,
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_1_8::<
            ElementOfImplWasmOpcode,
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_2_8::<
            ElementOfImplWasmOpcode,
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_3_5::<
            ElementOfImplWasmOpcode,
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_4_tuple_ref_2::<
            ElementOfImplWasmOpcode,
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_5_3::<
            ElementOfImplWasmOpcode,
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_6_tuple_ref_3::<
            ElementOfImplWasmOpcode,
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_7_tuple_ref_3::<
            ElementOfImplWasmOpcode,
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_8_tuple_ref_3::<
            ElementOfImplWasmOpcode,
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_9_2::<
            ElementOfImplWasmOpcode,
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_10_2::<
            ElementOfImplWasmOpcode,
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_11_2::<
            ElementOfImplWasmOpcode,
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            AggregateOfImplU8InRangeImpl,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_wasm_opcode_element_of_impl_tuple_ref(
    ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    __f: *mut AggregateOfImplInitClosureWasmOpcodeElementOfImplWasmOpcode,
    __t: *mut TupleWasmOpcodeElementOfImplWasmOpcode,
    p3: IntegerSequence0_2_4<usize>,
) {
    __invoke_wasm_opcode_element_of_impl_ref_wasm_opcode(
        ret,
        __f,
        get_0_tuple_ref_4::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_1_tuple_ref_4::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_2_tuple_ref_2::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_3_tuple_ref_2::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_4_4::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_5_tuple_ref_3::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_6_2::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_7_2::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_8_2::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_edge_spec(
    ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    __f: *mut AggregateOfImplInitClosureU8InRangeImplSourceModuleSpec,
    __t: *mut TupleDefaultExportKindElementOfImpl,
    p3: integer_sequence_3<usize>,
) {
    __invoke_edge_spec(
        ret,
        __f,
        get_0_6::<
            SequenceContainerOfImplEdgeSpec,
            ElementOfImpl<DefaultExportKind>,
            InRangeImpl<u8>,
            AggregateOfImplThenSettleKind,
            SequenceContainerOfImplStmtSpec,
        >(__t),
        get_1_5::<
            SequenceContainerOfImplEdgeSpec,
            ElementOfImpl<DefaultExportKind>,
            InRangeImpl<u8>,
            AggregateOfImplThenSettleKind,
            SequenceContainerOfImplStmtSpec,
        >(__t),
        get_2_5::<
            SequenceContainerOfImplEdgeSpec,
            ElementOfImpl<DefaultExportKind>,
            InRangeImpl<u8>,
            AggregateOfImplThenSettleKind,
            SequenceContainerOfImplStmtSpec,
        >(__t),
        get_3_2::<
            SequenceContainerOfImplEdgeSpec,
            ElementOfImpl<DefaultExportKind>,
            InRangeImpl<u8>,
            AggregateOfImplThenSettleKind,
            SequenceContainerOfImplStmtSpec,
        >(__t),
        get_4_2::<
            SequenceContainerOfImplEdgeSpec,
            ElementOfImpl<DefaultExportKind>,
            InRangeImpl<u8>,
            AggregateOfImplThenSettleKind,
            SequenceContainerOfImplStmtSpec,
        >(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_wasm_opcode_element_of_impl_tuple_ref_12(
    __f: *mut MapImplInitClosureWasmOpcode,
    __t: *mut TupleWasmOpcodeElementOfImplU8,
    p3: utility::IntegerSequenceUsize1_6,
) -> TupleElementOfImplCorpusTypeU8U8 {
    __invoke_wasm_opcode_element_of_impl_ref_u8(
        __f,
        get_0_10::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(__t),
        get_1_9::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(__t),
        get_2_9::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(__t),
        get_3_6::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(__t),
        get_4_6::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(__t),
        get_5_tuple_ref::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(__t),
        get_6_tuple_ref::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(__t),
        get_7_tuple_ref::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(__t),
        get_8_tuple_ref::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(__t),
        get_9_tuple_ref::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(__t),
        get_10_tuple_ref::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(__t),
        get_11_tuple_ref::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(__t),
        get_12_tuple_ref::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(__t),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_num_type(
    __f: *mut MapImplInitClosureNumTypeVariant,
    __t: *mut tuple<VariantOfImplNumType>,
    p3: IntegerSequenceUsize,
) -> tuple<VariantElementOfImplCorpusTypeVariantTuple> {
    __invoke_num_type(__f, get::<VariantOfImplNumType>(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_i32_tuple_ref(
    __f: *mut FixtureDriverTestClosureI32TupleDomain,
    __t: *mut tuple<i32>,
    p3: IntegerSequenceUsize,
) {
    __invoke_i32(__f, get::<i32>(__t));
}

#[inline]
pub unsafe fn __apply_tuple_impl_module_graph_spec(
    __f: *mut FixtureDriverTestClosureModuleGraphSpec,
    __t: *mut tuple<ModuleGraphSpec>,
    p3: IntegerSequenceUsize,
) {
    __invoke_module_graph_spec(__f, get::<ModuleGraphSpec>(__t));
}

#[inline]
pub unsafe fn __apply_tuple_impl_wasm_opcode_tuple_ref_9(
    __f: *mut FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>,
    __t: *mut TupleWasmOpcodeSimd128Simd128,
    p3: IntegerSequenceUsize1_6,
) {
    __invoke_6::<
        FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>,
        *mut WasmOpcode,
        *mut array<Simd128, 4>,
        *mut array<u8, 16>,
        *mut i32,
        *mut bool,
    >(
        __f,
        get_0_9::<WasmOpcode, WasmOpcode, array<Simd128, 4>, array<u8, 16>, array<u8, 16>, array<u8, 16>, i32, bool>(
            __t,
        ),
        get_1_8::<WasmOpcode, WasmOpcode, array<Simd128, 4>, array<u8, 16>, array<u8, 16>, array<u8, 16>, i32, bool>(
            __t,
        ),
        get_2_8::<WasmOpcode, WasmOpcode, array<Simd128, 4>, array<u8, 16>, array<u8, 16>, array<u8, 16>, i32, bool>(
            __t,
        ),
        get_3_5::<WasmOpcode, WasmOpcode, array<Simd128, 4>, array<u8, 16>, array<u8, 16>, array<u8, 16>, i32, bool>(
            __t,
        ),
        get_4_tuple_ref_2::<
            WasmOpcode,
            WasmOpcode,
            array<Simd128, 4>,
            array<u8, 16>,
            array<u8, 16>,
            array<u8, 16>,
            i32,
            bool,
        >(__t),
        get_5_3::<WasmOpcode, WasmOpcode, array<Simd128, 4>, array<u8, 16>, array<u8, 16>, array<u8, 16>, i32, bool>(
            __t,
        ),
        get_6_tuple_ref_3::<
            WasmOpcode,
            WasmOpcode,
            array<Simd128, 4>,
            array<u8, 16>,
            array<u8, 16>,
            array<u8, 16>,
            i32,
            bool,
        >(__t),
        get_7_tuple_ref_3::<
            WasmOpcode,
            WasmOpcode,
            array<Simd128, 4>,
            array<u8, 16>,
            array<u8, 16>,
            array<u8, 16>,
            i32,
            bool,
        >(__t),
        get_8_tuple_ref_3::<
            WasmOpcode,
            WasmOpcode,
            array<Simd128, 4>,
            array<u8, 16>,
            array<u8, 16>,
            array<u8, 16>,
            i32,
            bool,
        >(__t),
        get_9_2::<WasmOpcode, WasmOpcode, array<Simd128, 4>, array<u8, 16>, array<u8, 16>, array<u8, 16>, i32, bool>(
            __t,
        ),
        get_10_2::<WasmOpcode, WasmOpcode, array<Simd128, 4>, array<u8, 16>, array<u8, 16>, array<u8, 16>, i32, bool>(
            __t,
        ),
        get_11_2::<WasmOpcode, WasmOpcode, array<Simd128, 4>, array<u8, 16>, array<u8, 16>, array<u8, 16>, i32, bool>(
            __t,
        ),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_wasm_opcode_tuple_ref_test_closure(
    __f: *mut FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>,
    __t: *mut TupleWasmOpcodeWasmOpcodeSimd128,
    p3: IntegerSequence0_2_4<usize>,
) {
    __invoke_wasm_opcode_ref(
        __f,
        get_0_tuple_ref_4::<WasmOpcode, array<Simd128, 2>, i32, u8, i32, bool>(__t),
        get_1_tuple_ref_4::<WasmOpcode, array<Simd128, 2>, i32, u8, i32, bool>(__t),
        get_2_tuple_ref_2::<WasmOpcode, array<Simd128, 2>, i32, u8, i32, bool>(__t),
        get_3_tuple_ref_2::<WasmOpcode, array<Simd128, 2>, i32, u8, i32, bool>(__t),
        get_4_4::<WasmOpcode, array<Simd128, 2>, i32, u8, i32, bool>(__t),
        get_5_tuple_ref_3::<WasmOpcode, array<Simd128, 2>, i32, u8, i32, bool>(__t),
        get_6_2::<WasmOpcode, array<Simd128, 2>, i32, u8, i32, bool>(__t),
        get_7_2::<WasmOpcode, array<Simd128, 2>, i32, u8, i32, bool>(__t),
        get_8_2::<WasmOpcode, array<Simd128, 2>, i32, u8, i32, bool>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_i32_array(
    ret: *mut IRObject,
    __f: *mut IRObjectFromCorpusClosureI32Array,
    __t: *const array<i32, 4>,
    p3: IntegerSequence0_2<usize>,
) {
    __invoke_move_3::<
        IRObject,
        IRObjectFromCorpusClosureI32Array,
        *const i32,
        *const i32,
        *const i32,
        *const i32,
        i32,
        i32,
        i32,
        i32,
    >(ret, __f, get_a::<i32, 4, 0>(__t), get_a::<i32, 4, 1>(__t), get_a::<i32, 4, 2>(__t), get_a::<i32, 4, 3>(__t));
}

#[inline]
pub unsafe fn __apply_tuple_impl_u8(
    ret: *mut IRObject,
    __f: *mut IRObjectFromCorpusClosureU8,
    __t: *const array<u8, 16>,
    p3: IntegerSequenceUsize1_6_2,
) {
    __invoke_u8(
        ret,
        __f,
        get_a::<u8, 16, 0>(__t),
        get_a::<u8, 16, 1>(__t),
        get_a::<u8, 16, 2>(__t),
        get_a::<u8, 16, 3>(__t),
        get_a::<u8, 16, 4>(__t),
        get_a::<u8, 16, 5>(__t),
        get_a::<u8, 16, 6>(__t),
        get_a::<u8, 16, 7>(__t),
        get_a::<u8, 16, 8>(__t),
        get_a::<u8, 16, 9>(__t),
        get_a::<u8, 16, 10>(__t),
        get_a::<u8, 16, 11>(__t),
        get_a::<u8, 16, 12>(__t),
        get_a::<u8, 16, 13>(__t),
        get_a::<u8, 16, 14>(__t),
        get_a::<u8, 16, 15>(__t),
    );
}

#[inline]
pub unsafe fn apply_wasm_opcode_element_of_impl_tuple_ref(
    ret: *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    __f: *mut AggregateOfImplInitClosureWasmOpcodeElementOfImplSimd128,
    __t: *mut TupleWasmOpcodeElementOfImplSimd128,
) {
    __apply_tuple_impl_wasm_opcode_element_of_impl_tuple_ref_init_closure(
        ret,
        __f,
        __t,
        rt::zeroed!(IntegerSequenceUsize1_6),
    );
}

#[inline]
pub unsafe fn apply_wasm_opcode_element_of_impl_tuple_ref_2(
    ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    __f: *mut AggregateOfImplInitClosureWasmOpcodeElementOfImplWasmOpcode,
    __t: *mut TupleWasmOpcodeElementOfImplWasmOpcode,
) {
    __apply_tuple_impl_wasm_opcode_element_of_impl_tuple_ref(ret, __f, __t, rt::zeroed!(IntegerSequence0_2_4<usize>));
}

#[inline]
pub unsafe fn apply_edge_spec(
    ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    __f: *mut AggregateOfImplInitClosureU8InRangeImplSourceModuleSpec,
    __t: *mut TupleDefaultExportKindElementOfImpl,
) {
    __apply_tuple_impl_edge_spec(ret, __f, __t, rt::zeroed!(integer_sequence_3<usize>));
}

#[inline]
pub unsafe fn apply_wasm_opcode_element_of_impl_tuple_ref_3(
    __f: *mut MapImplInitClosureWasmOpcode,
    __t: *mut TupleWasmOpcodeElementOfImplU8,
) -> TupleElementOfImplCorpusTypeU8U8 {
    __apply_tuple_impl_wasm_opcode_element_of_impl_tuple_ref_12(__f, __t, rt::zeroed!(utility::IntegerSequenceUsize1_6))
}

#[inline]
pub unsafe fn apply_i32_tuple_ref(__f: *mut FixtureDriverTestClosureI32TupleDomain, __t: *mut tuple<i32>) {
    __apply_tuple_impl_i32_tuple_ref(__f, __t, rt::zeroed!(IntegerSequenceUsize));
}

#[inline]
pub unsafe fn apply_module_graph_spec(
    __f: *mut FixtureDriverTestClosureModuleGraphSpec,
    __t: *mut tuple<ModuleGraphSpec>,
) {
    __apply_tuple_impl_module_graph_spec(__f, __t, rt::zeroed!(IntegerSequenceUsize));
}

#[inline]
pub unsafe fn apply_wasm_opcode_tuple_ref(
    __f: *mut FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>,
    __t: *mut TupleWasmOpcodeWasmOpcodeSimd128,
) {
    __apply_tuple_impl_wasm_opcode_tuple_ref_test_closure(__f, __t, rt::zeroed!(IntegerSequence0_2_4<usize>));
}

#[inline]
pub unsafe fn apply_i32_array(
    ret: *mut IRObject,
    __f: *mut IRObjectFromCorpusClosureI32Array,
    __t: *const array<i32, 4>,
) {
    __apply_tuple_impl_i32_array(ret, __f, __t, rt::zeroed!(IntegerSequence0_2<usize>));
}

#[inline]
pub unsafe fn apply_u8(ret: *mut IRObject, __f: *mut IRObjectFromCorpusClosureU8, __t: *const array<u8, 16>) {
    __apply_tuple_impl_u8(ret, __f, __t, rt::zeroed!(IntegerSequenceUsize1_6_2));
}
