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

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, ModuleGraphFuzzTest, ModuleGraphSpec, OpKind, ThenSettleKind,
    WrapperKind,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_platform::{IdleTask, Task};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::absl::random::internal::uniform_helper::IntervalClosedClosedTag;
use crate::lib::array::{array, get_a};
use crate::lib::bit_reference::__bit_iterator;
use crate::lib::filesystem::path;
use crate::lib::functional::__bind_front_t;
use crate::lib::future::__async_assoc_state;
use crate::lib::json::value::Value;
use crate::lib::list::{ListElementOfImplCorpusType, list};
use crate::lib::map::MapValueString;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{
    OptionalASTNode, OptionalCopyableAny, OptionalCopyableAnyList, OptionalCopyableAnyTuple,
    OptionalCopyableAnyTupleCopyableAny, OptionalCopyableAnyTupleCopyableAnyCopyableAny,
    OptionalCopyableAnyTupleCopyableAnyCopyableAny_2, OptionalElementOfImplCorpusTypeList,
    OptionalElementOfImplCorpusTypeListElementOfImplCorpusType, OptionalElementOfImplCorpusTypeListU8,
    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2, OptionalElementOfImplCorpusTypeVariant,
    OptionalElementOfImplCorpusTypeVariantI32, OptionalElementOfImplCorpusTypeVariantList, OptionalI32List,
    OptionalI32Vector, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant, OptionalStringBasicString,
    OptionalTupleVariantList, OptionalU8List, OptionalU8ListTuple, OptionalU8TupleList, OptionalU8Vector, optional,
    optional_2,
};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::string;
use crate::lib::thread::__thread_struct;
use crate::lib::tuple::{
    TupleAggregateOfImpl, TupleArray, TupleCopyableAnyOptional, TupleCopyableAnyTupleCopyableAny,
    TupleEdgeSpecSequenceContainerOfImpl, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeOptionalOptionalBool,
    TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyOptional,
    TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
    TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
    TupleElementOfImplCorpusTypeOptionalTuple, TupleElementOfImplCorpusTypeVariantList, TupleElementOfImplU32,
    TupleFuzzExtMulPairwiseOp, TupleFuzzExtMulPairwiseTree, TupleGenericKind, TupleI32ArbitraryImplBool,
    TupleI32ArbitraryImplI32, TupleI32I32U8, TupleI32I32U8Allocator, TupleI32OptionalBool, TupleI32OptionalI32,
    TupleImplBoolElementOfImplCorpusType, TupleImplBoolOptional, TupleImplBoolParamIterator,
    TupleImplCopyableAnyCopyableAny, TupleImplCopyableAnyOptional, TupleImplCopyableAnyTupleCopyableAny,
    TupleImplCopyableAnyTupleOptional, TupleImplDefaultExportKindElementOfImpl,
    TupleImplElementOfImplCorpusTypeCopyableAnyCopyableAny, TupleImplElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
    TupleImplElementOfImplCorpusTypeListU8, TupleImplElementOfImplCorpusTypeOptionalCopyableAnyTuple,
    TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeOptional,
    TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeTuple, TupleImplElementOfImplCorpusTypeTuple_2,
    TupleImplElementOfImplCorpusTypeU8CopyableAny, TupleImplF64, TupleImplF64Matcher, TupleImplFloat32,
    TupleImplFnFlagAndName, TupleImplFuzzExtMulPairwiseTreeDomain, TupleImplFuzzExtMulPairwiseTreeElementOfImpl,
    TupleImplFuzzExtMulPairwiseTreeSimd128, TupleImplI32ArbitraryImplBool, TupleImplI32ArbitraryImplI32,
    TupleImplI32ArbitraryImplUsize, TupleImplI32I32Allocator, TupleImplI32OptionalBool, TupleImplI32OptionalUsize,
    TupleImplI32Set, TupleImplI32U8, TupleImplI32_4U8, TupleImplI8U32, TupleImplMember, TupleImplMemberBindFrontT,
    TupleImplNodeMatcherNode, TupleImplNodeMatcherU32, TupleImplObjectMatcher, TupleImplOpKindThenSettleKind,
    TupleImplOpKindWrapperKind, TupleImplSharedArrayBufferMatcher, TupleImplSharedFlagElementOfImpl,
    TupleImplSharedFlagValueArray, TupleImplSimd128AggregateOfImpl, TupleImplSimd128ArraySimd128,
    TupleImplSimd128DomainSimd128, TupleImplSimd128DomainUsize, TupleImplSourceLocationMatcherIdleTask,
    TupleImplSourceLocationMatcherTask, TupleImplStringHasSubstrMatcher, TupleImplTestBodyClosure,
    TupleImplTestBodyClosure_2, TupleImplTestBodyClosure_3, TupleImplTestBodyClosure_4, TupleImplTestBodyClosure_5,
    TupleImplTestBodyClosure_6, TupleImplTestCaseData, TupleImplU16SequenceContainerOfImpl,
    TupleImplU8SequenceContainerOfImpl, TupleImplUsize, TupleImplUsize_2, TupleImplWasmOpcodeElementOfImplFuzzBinopOp,
    TupleImplWasmOpcodeElementOfImplSimd128, TupleImplWasmOpcodeElementOfImplWasmOpcode,
    TupleImplWasmOpcodeFuzzBinopOp, TupleImplWasmOpcodeU8ArraySimd128, TupleImplWasmOpcodeU8Simd128,
    TupleImplWriteBarrierKind, TupleIsolateMatcherObject, TupleIsolateMatcherSharedArrayBuffer,
    TupleLeafCopyableAnyTuple0CopyableAny, TupleLeafCopyableAnyTuple1CopyableAny,
    TupleLeafCopyableAnyTuple3CopyableAny, TupleLeafElementOfImplCorpusTypeListElementOfImplCorpusType,
    TupleLeafElementOfImplCorpusTypeListListElementOfImplCorpusType, TupleLeafElementOfImplCorpusTypeListVariant,
    TupleLeafElementOfImplCorpusTypeOptional, TupleLeafElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    TupleLeafElementOfImplCorpusTypeVariant2, TupleLeafElementOfImplCorpusTypeVariant5ElementOfImplCorpusType,
    TupleLeafFnFunctionRef, TupleLeafFuzzBinopOpFilterImpl, TupleLeafFuzzBinopOpFuzzBinopOp, TupleLeafI32Set0,
    TupleLeafI32Set1, TupleLeafI32VectorI32, TupleLeafIdleTaskMatcher,
    TupleLeafIndependentValueTypeIndependentHeapType, TupleLeafMember, TupleLeafModuleModule, TupleLeafTask,
    TupleLeafTaskMatcher, TupleLeafThreadStruct, TupleLeafTrue, TupleLeafU16ElementOfImpl, TupleLeafU8ElementOfImpl,
    TupleLeafU8ListTupleU8, TupleLeafU8ListU8, TupleLeafU8Optional4, TupleLeafU8Optional5, TupleLeafU8Optional6,
    TupleLeafU8Optional7, TupleLeafU8Optional8, TupleLeafU8Optional9, TupleLeafU8_2U8, TupleLeafVariantList, TupleList,
    TupleMatcher, TupleMatcherMatcher, TupleMemberPtr, TupleNodeMatcherNode, TupleNodeMatcherU32, TupleNodeNode,
    TupleOptional, TupleOptionalOptional, TupleOptionalOptional_2, TupleOptional_2, TupleParamGenerator,
    TupleParamIterator, TupleSimd128AggregateOfImpl, TupleSimd128ArraySimd128, TupleSimd128DomainDomain,
    TupleSimd128DomainDomainDomain, TupleStringBasicStringFlagsU16, TupleStringBasicStringFlagsU8,
    TupleStringEndsWithMatcher, TupleTask, TupleTaskMatcherF64, TupleTaskMatcherSourceLocation, TupleThenSettleKind,
    TupleThreadStructMember, TupleTuple, TupleU8ListTupleU8, TupleU8ListU8, TupleU8Optional, TupleUsize,
    TupleValueTypeParamGenerator, TupleValueTypeParamIterator, TupleVector, TupleWasmOpcodeBoolSimd128,
    TupleWasmOpcodeElementOfImplBool, TupleWasmOpcodeElementOfImplFuzzBinopOp, TupleWasmOpcodeElementOfImplSimd128,
    TupleWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128,
    __forward_args, __from_tuple, __tuple_compare_equal, __tuple_impl, __tuple_impl_10, __tuple_impl_3,
    __tuple_impl_3_2, __tuple_impl_6, __tuple_impl_9, __tuple_leaf, get_copy_0_2, get_copy_1_2, get_mut, get_mut_0,
    get_mut_0_12, get_mut_0_13, get_mut_0_14, get_mut_0_7, get_mut_1, get_mut_1_12, get_mut_1_13, get_mut_1_14,
    get_mut_1_7, get_mut_2_2, get_mut_3, get_mut_4, get_mut_8, get_mut_aggregate_of_impl, get_mut_vector, tuple,
    tuple_0, tuple_13, tuple_16, tuple_1_2, tuple_1_3, tuple_1_4, tuple_2_2, tuple_4,
};
use crate::lib::type_traits::{__invoke_6, __invoke_move_2};
use crate::lib::utility::{
    integer_sequence_1, integer_sequence_2, integer_sequence_4, integer_sequence_5, integer_sequence_9,
};
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple, UnionElementOfImplCorpusTypeI32,
    UnionElementOfImplCorpusTypeU32, VariantElementOfImplCorpusType, VariantVariant, __traits_2, variant_2, variant_3,
};
use crate::lib::vector::vector;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::string_format::{FormattedStringPart, FormattedStringPartI8};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::register_allocator::LifetimePosition;
use crate::src::compiler::node::Node;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::tuple::{TupleI32I32, TupleU16U16, TupleU32U32, get_mut_i32_0_i32_tuple};
use crate::src::copies::lib::utility::{integer_sequence_12, integer_sequence_16};
use crate::src::copies::lib::vector::VectorBool;
use crate::src::handles::handles::Handle;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::objects::objects;
use crate::src::objects::smi::Smi;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{HeapType, IndependentHeapType, IndependentValueType, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::api::api_wasm_unittest::{
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5,
};
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler::simplified_lowering_unittest::SimplifiedLoweringFuzzTest;
use crate::test_::unittests::copies::lib::type_traits::{
    __invoke_constructor_of_closure, __invoke_edge_spec, __invoke_field_type_aggregate_of_impl,
    __invoke_field_type_vector, __invoke_i32, __invoke_module_graph_spec, __invoke_num_type, __invoke_u8,
    __invoke_wasm_opcode_element_of_impl_simd128, __invoke_wasm_opcode_element_of_impl_u8,
    __invoke_wasm_opcode_element_of_impl_wasm_opcode, __invoke_wasm_opcode_ref,
};
use crate::test_::unittests::copies::lib::utility::integer_sequence_13;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplInitClosureSimd128Array, AggregateOfImplInitClosureThenExportSpec,
    AggregateOfImplInitClosureWasmOpcodeElementOfImpl, AggregateOfImplU8InRangeImplU8,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplI32, OneOfImplU32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    EndsWithMatcher, HasSubstrMatcher,
};
use crate::test_::unittests::execution::microtask_queue_unittest::{
    GtestMicrotaskQueueTestEvalGenerateNameClosure, MicrotaskQueueTestConfig,
};
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure,
    ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2,
};
use crate::test_::unittests::interpreter::bytecode_generator_unittest::GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure;
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    FuzzBinopOp, FuzzExtMulPairwiseOp, FuzzExtMulPairwiseTree, SimdCrossCompilerDeterminismTest,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{ArrayType, FieldType, Module, StructType};
use crate::third_party::fuzztest::src::fuzztest::domain_core::ConstructorOfClosureValType;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplFieldType, AggregateOfImplInitClosure,
    AggregateOfImplInitClosure_2, AggregateOfImplSimd128, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplStringValue, AggregateOfImplSubType,
    AggregateOfImplU8ArbitraryImpl, AggregateOfImplValType, AggregateOfImplYes, AggregateOfImpl_2,
    RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, SequenceContainerOfImplArbitraryBytesClosureU16,
    SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl, SequenceContainerOfImplArbitraryBytesClosureU8,
    SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl, SequenceContainerOfImplConstructorOfClosureSubType,
    SequenceContainerOfImplDriverActionSpec, SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType,
    SequenceContainerOfImplI32, SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU16, SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplInitClosure, MapImplInitClosureU8, MapImplNumType, MapImplNumTypeVariant, MapImplSharedFlag,
    MapImplStringMap, MapImplValue, MapImplValueVector, MapImplWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::FixtureDriverTestClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTestFuzzerImpl, RuntimeWatchdog};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{FromCorpusClosure, IRObject};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    EqMatcher, Matcher, PolymorphicMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    FlatTuple, FlatTuple11, FlatTuple3, FlatTuple4,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductHolder, CartesianProductHolderBool, ParamGenerator, ParamIterator, TestParamInfo, ValueArray,
    ValuesInIteratorRangeGeneratorIterator,
};

#[inline]
pub unsafe fn __tuple_compare_equal_1(
    __x: *const tuple_2_2<*const LifetimePosition, *const LifetimePosition>,
    __y: *const tuple_2_2<*const LifetimePosition, *const LifetimePosition>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple_2_2<*const LifetimePosition, *const LifetimePosition>,
        *const tuple_2_2<*const LifetimePosition, *const LifetimePosition>,
    >(__x, __y)
        && (*get_copy_0_2::<LifetimePosition, LifetimePosition>(__x))
            .eq(*get_copy_0_2::<LifetimePosition, LifetimePosition>(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_2(
    __x: *const tuple_2_2<*const LifetimePosition, *const LifetimePosition>,
    __y: *const tuple_2_2<*const LifetimePosition, *const LifetimePosition>,
) -> bool {
    __tuple_compare_equal_1(__x, __y)
        && (*get_copy_1_2::<LifetimePosition, LifetimePosition>(__x))
            .eq(*get_copy_1_2::<LifetimePosition, LifetimePosition>(__y))
}

impl __tuple_leaf<0, AggregateOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn destroy_field_type(this: *mut Self) {
        AggregateOfImplConstructorOfClosure::destroy_2(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<0, SequenceContainerOfImplConstructorOfClosureSubType> {
    #[inline]
    pub unsafe fn destroy_sub_type(this: *mut Self) {
        SequenceContainerOfImplConstructorOfClosureSubType::destroy_sub_type(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<0, OptionalU8TupleList> {
    #[inline]
    pub unsafe fn destroy_u8_optional(this: *mut Self) { OptionalU8TupleList::destroy_u8(&raw mut (*this).__value); }
}

impl __tuple_leaf<0, TupleU8ListTupleU8> {
    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        TupleU8ListTupleU8::destroy_element_of_impl_corpus_type(&raw mut (*this).__value);
    }
}

impl TupleLeafModuleModule {
    #[inline]
    pub unsafe fn destroy_module(this: *mut Self) {
        vector::<Module, allocator<Module>>::destroy_2(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<0, Matcher<EmbedderStackState>> {
    #[inline]
    pub unsafe fn destroy_embedder_stack_state(this: *mut Self) {
        <Matcher<EmbedderStackState>>::destroy(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<0, Matcher<GCConfig>> {
    #[inline]
    pub unsafe fn destroy_gc_config(this: *mut Self) { <Matcher<GCConfig>>::destroy(&raw mut (*this).__value); }
}

impl TupleLeafIdleTaskMatcher {
    #[inline]
    pub unsafe fn destroy_idle_task(this: *mut Self) {
        <Matcher<unique_ptr<IdleTask, default_delete<IdleTask>>>>::destroy(&raw mut (*this).__value);
    }
}

impl TupleLeafTaskMatcher {
    #[inline]
    pub unsafe fn destroy_task(this: *mut Self) {
        <Matcher<unique_ptr<Task, default_delete<Task>>>>::destroy(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<0, Matcher<usize>> {
    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) { <Matcher<usize>>::destroy(&raw mut (*this).__value); }
}

impl __tuple_leaf<0, Matcher<*mut Isolate>> {
    #[inline]
    pub unsafe fn destroy_isolate(this: *mut Self) { <Matcher<*mut Isolate>>::destroy(&raw mut (*this).__value); }
}

impl TupleLeafFnFunctionRef {
    #[inline]
    pub unsafe fn destroy_fn_function_ref(this: *mut Self) {
        <Matcher<FunctionRef<unsafe fn(usize) -> bool>>>::destroy(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<1, AggregateOfImplSimd128DomainSimd128> {
    #[inline]
    pub unsafe fn destroy_simd128(this: *mut Self) {
        AggregateOfImplSimd128DomainSimd128::destroy(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<1, OptionalCopyableAnyTupleCopyableAnyCopyableAny_2> {
    #[inline]
    pub unsafe fn destroy_copyable_any_optional(this: *mut Self) {
        OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::destroy_copyable_any(&raw mut (*this).__value);
    }
}

impl TupleLeafCopyableAnyTuple1CopyableAny {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        tuple::<CopyableAny, CopyableAny, CopyableAny>::destroy(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<1, Matcher<Local<Object>>> {
    #[inline]
    pub unsafe fn destroy_object(this: *mut Self) { <Matcher<Local<Object>>>::destroy(&raw mut (*this).__value); }
}

impl __tuple_leaf<1, Matcher<Local<SharedArrayBuffer>>> {
    #[inline]
    pub unsafe fn destroy_shared_array_buffer(this: *mut Self) {
        <Matcher<Local<SharedArrayBuffer>>>::destroy(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<3, AggregateOfImplU8ArbitraryImpl> {
    #[inline]
    pub unsafe fn destroy_then_export_spec(this: *mut Self) {
        AggregateOfImplU8ArbitraryImpl::destroy(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<0, AggregateOfImpl_2> {
    #[inline]
    pub unsafe fn construct_with_t_num_type(this: *mut Self, __t: *mut AggregateOfImpl_2) {
        AggregateOfImpl_2::construct_move_num_type(&raw mut (*this).__value, __t);
    }

    #[inline]
    pub unsafe fn construct_copy_0(this: *mut Self, __t: *const Self) {
        AggregateOfImpl_2::construct_copy_num_type(&raw mut (*this).__value, &raw const (*__t).__value);
    }

    #[inline]
    pub unsafe fn construct_move_0(this: *mut Self, __t: *mut Self) {
        AggregateOfImpl_2::construct_move_num_type(&raw mut (*this).__value, &raw mut (*__t).__value);
    }
}

impl __tuple_leaf<0, ParamGenerator<i32>> {
    #[inline]
    pub unsafe fn with_t_i32_value_array(__t: *const ValueArray<FlatTuple3<i32>>) -> Self {
        let mut this = Self { __value: rt::room!(ParamGenerator<i32>) };
        ValueArray::<FlatTuple3<i32>>::to_i32_param_generator(&raw mut this.__value, __t);
        this
    }
}

impl __tuple_leaf<1, ParamGenerator<bool>> {
    #[inline]
    pub unsafe fn with_t_bool_value_array(__t: *const ValueArray<FlatTuple<bool>>) -> Self {
        let mut this = Self { __value: rt::room!(ParamGenerator<bool>) };
        ValueArray::<FlatTuple<bool>>::to_bool_param_generator(&raw mut this.__value, __t);
        this
    }
}

impl __tuple_leaf<1, ParamGenerator<TupleMachineRepresentationWriteBarrierKind>> {
    #[inline]
    pub unsafe fn with_t_machine_representation(
        __t: *const CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>,
    ) -> Self {
        let mut this = Self { __value: rt::room!(ParamGenerator<TupleMachineRepresentationWriteBarrierKind>) };
        CartesianProductHolder::<TupleMachineRepresentationParamGeneratorWriteBarrierKind>::to_machine_representation_tuple_param_generator_write_barrier_kind(&raw mut this.__value, __t);
        this
    }
}

impl __tuple_leaf<1, ParamGenerator<WriteBarrierKind>> {
    #[inline]
    pub unsafe fn with_t_write_barrier_kind(__t: *const ValueArray<FlatTuple<WriteBarrierKind>>) -> Self {
        let mut this = Self { __value: rt::room!(ParamGenerator<WriteBarrierKind>) };
        ValueArray::<FlatTuple<WriteBarrierKind>>::to_write_barrier_kind_param_generator(&raw mut this.__value, __t);
        this
    }
}

impl TupleLeafFuzzBinopOpFilterImpl {
    #[inline]
    pub unsafe fn construct_with_t_fuzz_binop_op(
        this: *mut Self,
        __t: *mut FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
    ) {
        FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::construct_move(&raw mut (*this).__value, __t);
    }

    #[inline]
    pub unsafe fn construct_copy_3(this: *mut Self, __t: *const Self) {
        FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::construct_copy(
            &raw mut (*this).__value,
            &raw const (*__t).__value,
        );
    }

    #[inline]
    pub unsafe fn construct_move_3(this: *mut Self, __t: *mut Self) {
        FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::construct_move(
            &raw mut (*this).__value,
            &raw mut (*__t).__value,
        );
    }
}

impl TupleLeafU8ElementOfImpl {
    #[inline]
    pub unsafe fn new_copy_u8_element_of_impl(__t: *const Self) -> Self {
        Self { __value: <ElementOfImpl<vector<u8, allocator<u8>>>>::new_copy_u8(&raw const (*__t).__value) }
    }
}

impl TupleLeafU16ElementOfImpl {
    #[inline]
    pub unsafe fn new_copy_u16(__t: *const Self) -> Self {
        Self { __value: <ElementOfImpl<vector<u16, allocator<u16>>>>::new_copy_u16(&raw const (*__t).__value) }
    }
}

impl TupleLeafI32VectorI32 {
    #[inline]
    pub unsafe fn new_copy_i32(__t: *const Self) -> Self {
        Self { __value: vector::<i32, allocator<i32>>::new_copy(&raw const (*__t).__value) }
    }
}

impl TupleLeafU8_2U8 {
    #[inline]
    pub unsafe fn new_copy_u8(__t: *const Self) -> Self {
        Self { __value: vector::<u8, allocator<u8>>::new_copy_vector(&raw const (*__t).__value) }
    }
}

impl __tuple_impl_9<InRangeImpl<u8>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_leaf::<15, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf_______________);
        __tuple_leaf::<14, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf______________);
        __tuple_leaf::<13, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf_____________);
        __tuple_leaf::<12, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf____________);
        __tuple_leaf::<11, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf___________);
        __tuple_leaf::<10, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf__________);
        __tuple_leaf::<9, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf_________);
        __tuple_leaf::<8, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf________);
        __tuple_leaf::<7, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf_______);
        __tuple_leaf::<6, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf______);
        __tuple_leaf::<5, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf_____);
        __tuple_leaf::<4, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf____);
        __tuple_leaf::<3, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf___);
        __tuple_leaf::<2, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, InRangeImpl<u8>>::destroy(rt::base_after::<__tuple_leaf<0, InRangeImpl<u8>>, _, _>(this));
        __tuple_leaf::<0, InRangeImpl<u8>>::destroy(this as *mut __tuple_leaf<0, InRangeImpl<u8>>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut InRangeImpl<u8>,
        __args_2: *mut InRangeImpl<u8>,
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
    ) {
        __tuple_leaf::<0, InRangeImpl<u8>>::construct_with_t(this as *mut __tuple_leaf<0, InRangeImpl<u8>>, __args);
        __tuple_leaf::<1, InRangeImpl<u8>>::construct_with_t(
            rt::base_after::<__tuple_leaf<0, InRangeImpl<u8>>, _, _>(this),
            __args_2,
        );
        __tuple_leaf::<2, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_3);
        __tuple_leaf::<3, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf___, __args_4);
        __tuple_leaf::<4, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf____, __args_5);
        __tuple_leaf::<5, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf_____, __args_6);
        __tuple_leaf::<6, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf______, __args_7);
        __tuple_leaf::<7, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf_______, __args_8);
        __tuple_leaf::<8, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf________, __args_9);
        __tuple_leaf::<9, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf_________, __args_10);
        __tuple_leaf::<10, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf__________, __args_11);
        __tuple_leaf::<11, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf___________, __args_12);
        __tuple_leaf::<12, InRangeImpl<u8>>::construct_with_t(
            &raw mut (*this).base___tuple_leaf____________,
            __args_13,
        );
        __tuple_leaf::<13, InRangeImpl<u8>>::construct_with_t(
            &raw mut (*this).base___tuple_leaf_____________,
            __args_14,
        );
        __tuple_leaf::<14, InRangeImpl<u8>>::construct_with_t(
            &raw mut (*this).base___tuple_leaf______________,
            __args_15,
        );
        __tuple_leaf::<15, InRangeImpl<u8>>::construct_with_t(
            &raw mut (*this).base___tuple_leaf_______________,
            __args_16,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_leaf::<0, InRangeImpl<u8>>::construct_copy(
            this as *mut __tuple_leaf<0, InRangeImpl<u8>>,
            other as *const __tuple_leaf<0, InRangeImpl<u8>>,
        );
        __tuple_leaf::<1, InRangeImpl<u8>>::construct_copy(
            rt::base_after::<__tuple_leaf<0, InRangeImpl<u8>>, _, _>(this),
            (other as *const u8).add(size_of::<__tuple_leaf<0, InRangeImpl<u8>>>())
                as *const __tuple_leaf<1, InRangeImpl<u8>>,
        );
        __tuple_leaf::<2, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*other).base___tuple_leaf__,
        );
        __tuple_leaf::<3, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*other).base___tuple_leaf___,
        );
        __tuple_leaf::<4, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf____,
            &raw const (*other).base___tuple_leaf____,
        );
        __tuple_leaf::<5, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf_____,
            &raw const (*other).base___tuple_leaf_____,
        );
        __tuple_leaf::<6, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf______,
            &raw const (*other).base___tuple_leaf______,
        );
        __tuple_leaf::<7, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf_______,
            &raw const (*other).base___tuple_leaf_______,
        );
        __tuple_leaf::<8, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf________,
            &raw const (*other).base___tuple_leaf________,
        );
        __tuple_leaf::<9, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf_________,
            &raw const (*other).base___tuple_leaf_________,
        );
        __tuple_leaf::<10, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf__________,
            &raw const (*other).base___tuple_leaf__________,
        );
        __tuple_leaf::<11, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf___________,
            &raw const (*other).base___tuple_leaf___________,
        );
        __tuple_leaf::<12, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf____________,
            &raw const (*other).base___tuple_leaf____________,
        );
        __tuple_leaf::<13, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf_____________,
            &raw const (*other).base___tuple_leaf_____________,
        );
        __tuple_leaf::<14, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf______________,
            &raw const (*other).base___tuple_leaf______________,
        );
        __tuple_leaf::<15, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf_______________,
            &raw const (*other).base___tuple_leaf_______________,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_leaf::<0, InRangeImpl<u8>>::construct_move(
            this as *mut __tuple_leaf<0, InRangeImpl<u8>>,
            other as *mut __tuple_leaf<0, InRangeImpl<u8>>,
        );
        __tuple_leaf::<1, InRangeImpl<u8>>::construct_move(
            rt::base_after::<__tuple_leaf<0, InRangeImpl<u8>>, _, _>(this),
            rt::base_after::<__tuple_leaf<0, InRangeImpl<u8>>, _, _>(other),
        );
        __tuple_leaf::<2, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*other).base___tuple_leaf__,
        );
        __tuple_leaf::<3, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf___,
            &raw mut (*other).base___tuple_leaf___,
        );
        __tuple_leaf::<4, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf____,
            &raw mut (*other).base___tuple_leaf____,
        );
        __tuple_leaf::<5, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf_____,
            &raw mut (*other).base___tuple_leaf_____,
        );
        __tuple_leaf::<6, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf______,
            &raw mut (*other).base___tuple_leaf______,
        );
        __tuple_leaf::<7, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf_______,
            &raw mut (*other).base___tuple_leaf_______,
        );
        __tuple_leaf::<8, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf________,
            &raw mut (*other).base___tuple_leaf________,
        );
        __tuple_leaf::<9, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf_________,
            &raw mut (*other).base___tuple_leaf_________,
        );
        __tuple_leaf::<10, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf__________,
            &raw mut (*other).base___tuple_leaf__________,
        );
        __tuple_leaf::<11, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf___________,
            &raw mut (*other).base___tuple_leaf___________,
        );
        __tuple_leaf::<12, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf____________,
            &raw mut (*other).base___tuple_leaf____________,
        );
        __tuple_leaf::<13, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf_____________,
            &raw mut (*other).base___tuple_leaf_____________,
        );
        __tuple_leaf::<14, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf______________,
            &raw mut (*other).base___tuple_leaf______________,
        );
        __tuple_leaf::<15, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf_______________,
            &raw mut (*other).base___tuple_leaf_______________,
        );
    }
}

impl __tuple_impl_10<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_leaf::<12, ArbitraryImplBool>::destroy(&raw mut (*this).base___tuple_leaf____________);
        __tuple_leaf::<11, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf___________);
        __tuple_leaf::<10, ArbitraryImplBool>::destroy(&raw mut (*this).base___tuple_leaf__________);
        __tuple_leaf::<9, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf_________);
        __tuple_leaf::<8, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf________);
        __tuple_leaf::<7, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf_______);
        __tuple_leaf::<6, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf______);
        __tuple_leaf::<5, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf_____);
        __tuple_leaf::<4, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf____);
        __tuple_leaf::<3, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf___);
        __tuple_leaf::<2, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::destroy(rt::base_after::<
            __tuple_leaf<0, ElementOfImplWasmOpcode>,
            _,
            _,
        >(this));
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::destroy(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ElementOfImplWasmOpcode,
        __args_2: *mut ElementOfImplWasmOpcode,
        __args_3: *mut InRangeImpl<u8>,
        __args_4: *mut InRangeImpl<u8>,
        __args_5: *mut ElementOfImplWasmOpcode,
        __args_6: *mut ElementOfImplWasmOpcode,
        __args_7: *mut InRangeImpl<u8>,
        __args_8: *mut InRangeImpl<u8>,
        __args_9: *mut ElementOfImplWasmOpcode,
        __args_10: *mut InRangeImpl<u8>,
        __args_11: *mut ArbitraryImplBool,
        __args_12: *mut ElementOfImplWasmOpcode,
        __args_13: *mut ArbitraryImplBool,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_t_2(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            __args,
        );
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::construct_with_t_2(
            rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, _>(this),
            __args_2,
        );
        __tuple_leaf::<2, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_3);
        __tuple_leaf::<3, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf___, __args_4);
        __tuple_leaf::<4, ElementOfImplWasmOpcode>::construct_with_t_2(
            &raw mut (*this).base___tuple_leaf____,
            __args_5,
        );
        __tuple_leaf::<5, ElementOfImplWasmOpcode>::construct_with_t_2(
            &raw mut (*this).base___tuple_leaf_____,
            __args_6,
        );
        __tuple_leaf::<6, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf______, __args_7);
        __tuple_leaf::<7, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf_______, __args_8);
        __tuple_leaf::<8, ElementOfImplWasmOpcode>::construct_with_t_2(
            &raw mut (*this).base___tuple_leaf________,
            __args_9,
        );
        __tuple_leaf::<9, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf_________, __args_10);
        (*this).base___tuple_leaf__________ =
            __tuple_leaf::<10, ArbitraryImplBool>::with_t_2::<*mut ArbitraryImplBool>(__args_11);
        __tuple_leaf::<11, ElementOfImplWasmOpcode>::construct_with_t_2(
            &raw mut (*this).base___tuple_leaf___________,
            __args_12,
        );
        (*this).base___tuple_leaf____________ =
            __tuple_leaf::<12, ArbitraryImplBool>::with_t_2::<*mut ArbitraryImplBool>(__args_13);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) =
            __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_copy::<()>(
                other as *const __tuple_leaf<0, ElementOfImplWasmOpcode>,
            );
        *rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, __tuple_leaf<1, ElementOfImplWasmOpcode>>(
            this,
        ) = __tuple_leaf::<1, ElementOfImplWasmOpcode>::new_copy::<()>(
            (other as *const u8).add(size_of::<__tuple_leaf<0, ElementOfImplWasmOpcode>>())
                as *const __tuple_leaf<1, ElementOfImplWasmOpcode>,
        );
        __tuple_leaf::<2, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*other).base___tuple_leaf__,
        );
        __tuple_leaf::<3, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*other).base___tuple_leaf___,
        );
        (*this).base___tuple_leaf____ =
            __tuple_leaf::<4, ElementOfImplWasmOpcode>::new_copy::<()>(&raw const (*other).base___tuple_leaf____);
        (*this).base___tuple_leaf_____ =
            __tuple_leaf::<5, ElementOfImplWasmOpcode>::new_copy::<()>(&raw const (*other).base___tuple_leaf_____);
        __tuple_leaf::<6, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf______,
            &raw const (*other).base___tuple_leaf______,
        );
        __tuple_leaf::<7, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf_______,
            &raw const (*other).base___tuple_leaf_______,
        );
        (*this).base___tuple_leaf________ =
            __tuple_leaf::<8, ElementOfImplWasmOpcode>::new_copy::<()>(&raw const (*other).base___tuple_leaf________);
        __tuple_leaf::<9, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf_________,
            &raw const (*other).base___tuple_leaf_________,
        );
        __tuple_leaf::<10, ArbitraryImplBool>::construct_copy(
            &raw mut (*this).base___tuple_leaf__________,
            &raw const (*other).base___tuple_leaf__________,
        );
        (*this).base___tuple_leaf___________ = __tuple_leaf::<11, ElementOfImplWasmOpcode>::new_copy::<()>(
            &raw const (*other).base___tuple_leaf___________,
        );
        __tuple_leaf::<12, ArbitraryImplBool>::construct_copy(
            &raw mut (*this).base___tuple_leaf____________,
            &raw const (*other).base___tuple_leaf____________,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) = __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move(
            other as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
        );
        *rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, __tuple_leaf<1, ElementOfImplWasmOpcode>>(
            this,
        ) = __tuple_leaf::<1, ElementOfImplWasmOpcode>::new_move(rt::base_after::<
            __tuple_leaf<0, ElementOfImplWasmOpcode>,
            _,
            _,
        >(other));
        __tuple_leaf::<2, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*other).base___tuple_leaf__,
        );
        __tuple_leaf::<3, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf___,
            &raw mut (*other).base___tuple_leaf___,
        );
        (*this).base___tuple_leaf____ =
            __tuple_leaf::<4, ElementOfImplWasmOpcode>::new_move(&raw mut (*other).base___tuple_leaf____);
        (*this).base___tuple_leaf_____ =
            __tuple_leaf::<5, ElementOfImplWasmOpcode>::new_move(&raw mut (*other).base___tuple_leaf_____);
        __tuple_leaf::<6, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf______,
            &raw mut (*other).base___tuple_leaf______,
        );
        __tuple_leaf::<7, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf_______,
            &raw mut (*other).base___tuple_leaf_______,
        );
        (*this).base___tuple_leaf________ =
            __tuple_leaf::<8, ElementOfImplWasmOpcode>::new_move(&raw mut (*other).base___tuple_leaf________);
        __tuple_leaf::<9, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf_________,
            &raw mut (*other).base___tuple_leaf_________,
        );
        (*this).base___tuple_leaf__________ =
            __tuple_leaf::<10, ArbitraryImplBool>::new_move(&raw mut (*other).base___tuple_leaf__________);
        (*this).base___tuple_leaf___________ =
            __tuple_leaf::<11, ElementOfImplWasmOpcode>::new_move(&raw mut (*other).base___tuple_leaf___________);
        (*this).base___tuple_leaf____________ =
            __tuple_leaf::<12, ArbitraryImplBool>::new_move(&raw mut (*other).base___tuple_leaf____________);
    }
}

impl TupleImplWasmOpcodeElementOfImplSimd128 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_leaf::<11, ArbitraryImplBool>::destroy(&raw mut (*this).base___tuple_leaf___________);
        __tuple_leaf::<10, InRangeImpl<i32>>::destroy(&raw mut (*this).base___tuple_leaf__________);
        __tuple_leaf::<9, AggregateOfImplU8InRangeImplU8>::destroy(&raw mut (*this).base___tuple_leaf_________);
        __tuple_leaf::<8, AggregateOfImplU8InRangeImplU8>::destroy(&raw mut (*this).base___tuple_leaf________);
        __tuple_leaf::<7, AggregateOfImplU8InRangeImplU8>::destroy(&raw mut (*this).base___tuple_leaf_______);
        __tuple_leaf::<6, AggregateOfImplU8InRangeImplU8>::destroy(&raw mut (*this).base___tuple_leaf______);
        __tuple_leaf::<5, AggregateOfImplU8InRangeImplU8>::destroy(&raw mut (*this).base___tuple_leaf_____);
        __tuple_leaf::<4, AggregateOfImplU8InRangeImplU8>::destroy(&raw mut (*this).base___tuple_leaf____);
        __tuple_leaf::<3, AggregateOfImplSimd128DomainSimd128Domain>::destroy_2(&raw mut (*this).base___tuple_leaf___);
        __tuple_leaf::<2, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::destroy(rt::base_after::<
            __tuple_leaf<0, ElementOfImplWasmOpcode>,
            _,
            _,
        >(this));
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::destroy(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
    }

    #[inline]
    pub unsafe fn construct_with___forward_args(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ElementOfImplWasmOpcode,
        __args_2: *mut ElementOfImplWasmOpcode,
        __args_3: *mut ElementOfImplWasmOpcode,
        __args_4: *mut AggregateOfImplSimd128DomainSimd128Domain,
        __args_5: *mut AggregateOfImplU8InRangeImplU8,
        __args_6: *mut AggregateOfImplU8InRangeImplU8,
        __args_7: *mut AggregateOfImplU8InRangeImplU8,
        __args_8: *mut AggregateOfImplU8InRangeImplU8,
        __args_9: *mut AggregateOfImplU8InRangeImplU8,
        __args_10: *mut AggregateOfImplU8InRangeImplU8,
        __args_11: *mut InRangeImpl<i32>,
        __args_12: *mut ArbitraryImplBool,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_t_2(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            __args,
        );
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::construct_with_t_2(
            rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, _>(this),
            __args_2,
        );
        __tuple_leaf::<2, ElementOfImplWasmOpcode>::construct_with_t_2(&raw mut (*this).base___tuple_leaf__, __args_3);
        __tuple_leaf::<3, AggregateOfImplSimd128DomainSimd128Domain>::construct_with_t(
            &raw mut (*this).base___tuple_leaf___,
            __args_4,
        );
        __tuple_leaf::<4, AggregateOfImplU8InRangeImplU8>::construct_with_t(
            &raw mut (*this).base___tuple_leaf____,
            __args_5,
        );
        __tuple_leaf::<5, AggregateOfImplU8InRangeImplU8>::construct_with_t(
            &raw mut (*this).base___tuple_leaf_____,
            __args_6,
        );
        __tuple_leaf::<6, AggregateOfImplU8InRangeImplU8>::construct_with_t(
            &raw mut (*this).base___tuple_leaf______,
            __args_7,
        );
        __tuple_leaf::<7, AggregateOfImplU8InRangeImplU8>::construct_with_t(
            &raw mut (*this).base___tuple_leaf_______,
            __args_8,
        );
        __tuple_leaf::<8, AggregateOfImplU8InRangeImplU8>::construct_with_t(
            &raw mut (*this).base___tuple_leaf________,
            __args_9,
        );
        __tuple_leaf::<9, AggregateOfImplU8InRangeImplU8>::construct_with_t(
            &raw mut (*this).base___tuple_leaf_________,
            __args_10,
        );
        __tuple_leaf::<10, InRangeImpl<i32>>::construct_with_t(&raw mut (*this).base___tuple_leaf__________, __args_11);
        (*this).base___tuple_leaf___________ =
            __tuple_leaf::<11, ArbitraryImplBool>::with_t_2::<*mut ArbitraryImplBool>(__args_12);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) =
            __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_copy::<()>(
                other as *const __tuple_leaf<0, ElementOfImplWasmOpcode>,
            );
        *rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, __tuple_leaf<1, ElementOfImplWasmOpcode>>(
            this,
        ) = __tuple_leaf::<1, ElementOfImplWasmOpcode>::new_copy::<()>(
            (other as *const u8).add(size_of::<__tuple_leaf<0, ElementOfImplWasmOpcode>>())
                as *const __tuple_leaf<1, ElementOfImplWasmOpcode>,
        );
        (*this).base___tuple_leaf__ =
            __tuple_leaf::<2, ElementOfImplWasmOpcode>::new_copy::<()>(&raw const (*other).base___tuple_leaf__);
        __tuple_leaf::<3, AggregateOfImplSimd128DomainSimd128Domain>::construct_copy(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*other).base___tuple_leaf___,
        );
        __tuple_leaf::<4, AggregateOfImplU8InRangeImplU8>::construct_copy(
            &raw mut (*this).base___tuple_leaf____,
            &raw const (*other).base___tuple_leaf____,
        );
        __tuple_leaf::<5, AggregateOfImplU8InRangeImplU8>::construct_copy(
            &raw mut (*this).base___tuple_leaf_____,
            &raw const (*other).base___tuple_leaf_____,
        );
        __tuple_leaf::<6, AggregateOfImplU8InRangeImplU8>::construct_copy(
            &raw mut (*this).base___tuple_leaf______,
            &raw const (*other).base___tuple_leaf______,
        );
        __tuple_leaf::<7, AggregateOfImplU8InRangeImplU8>::construct_copy(
            &raw mut (*this).base___tuple_leaf_______,
            &raw const (*other).base___tuple_leaf_______,
        );
        __tuple_leaf::<8, AggregateOfImplU8InRangeImplU8>::construct_copy(
            &raw mut (*this).base___tuple_leaf________,
            &raw const (*other).base___tuple_leaf________,
        );
        __tuple_leaf::<9, AggregateOfImplU8InRangeImplU8>::construct_copy(
            &raw mut (*this).base___tuple_leaf_________,
            &raw const (*other).base___tuple_leaf_________,
        );
        __tuple_leaf::<10, InRangeImpl<i32>>::construct_copy(
            &raw mut (*this).base___tuple_leaf__________,
            &raw const (*other).base___tuple_leaf__________,
        );
        __tuple_leaf::<11, ArbitraryImplBool>::construct_copy(
            &raw mut (*this).base___tuple_leaf___________,
            &raw const (*other).base___tuple_leaf___________,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) = __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move(
            other as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
        );
        *rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, __tuple_leaf<1, ElementOfImplWasmOpcode>>(
            this,
        ) = __tuple_leaf::<1, ElementOfImplWasmOpcode>::new_move(rt::base_after::<
            __tuple_leaf<0, ElementOfImplWasmOpcode>,
            _,
            _,
        >(other));
        (*this).base___tuple_leaf__ =
            __tuple_leaf::<2, ElementOfImplWasmOpcode>::new_move(&raw mut (*other).base___tuple_leaf__);
        __tuple_leaf::<3, AggregateOfImplSimd128DomainSimd128Domain>::construct_move(
            &raw mut (*this).base___tuple_leaf___,
            &raw mut (*other).base___tuple_leaf___,
        );
        __tuple_leaf::<4, AggregateOfImplU8InRangeImplU8>::construct_move(
            &raw mut (*this).base___tuple_leaf____,
            &raw mut (*other).base___tuple_leaf____,
        );
        __tuple_leaf::<5, AggregateOfImplU8InRangeImplU8>::construct_move(
            &raw mut (*this).base___tuple_leaf_____,
            &raw mut (*other).base___tuple_leaf_____,
        );
        __tuple_leaf::<6, AggregateOfImplU8InRangeImplU8>::construct_move(
            &raw mut (*this).base___tuple_leaf______,
            &raw mut (*other).base___tuple_leaf______,
        );
        __tuple_leaf::<7, AggregateOfImplU8InRangeImplU8>::construct_move(
            &raw mut (*this).base___tuple_leaf_______,
            &raw mut (*other).base___tuple_leaf_______,
        );
        __tuple_leaf::<8, AggregateOfImplU8InRangeImplU8>::construct_move(
            &raw mut (*this).base___tuple_leaf________,
            &raw mut (*other).base___tuple_leaf________,
        );
        __tuple_leaf::<9, AggregateOfImplU8InRangeImplU8>::construct_move(
            &raw mut (*this).base___tuple_leaf_________,
            &raw mut (*other).base___tuple_leaf_________,
        );
        __tuple_leaf::<10, InRangeImpl<i32>>::construct_move(
            &raw mut (*this).base___tuple_leaf__________,
            &raw mut (*other).base___tuple_leaf__________,
        );
        (*this).base___tuple_leaf___________ =
            __tuple_leaf::<11, ArbitraryImplBool>::new_move(&raw mut (*other).base___tuple_leaf___________);
    }
}

impl TupleImplElementOfImplCorpusTypeU8CopyableAny {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleLeafCopyableAnyTuple3CopyableAny::destroy_2(&raw mut (*this).base___tuple_leaf___);
    }

    #[inline]
    pub unsafe fn construct_with___forward_args(
        this: *mut Self,
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_2: ElementOfImplCorpusType,
        __args_3: ElementOfImplCorpusType,
        __args_4: *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
        __args_5: *mut array<u8, 16>,
        __args_6: *mut array<u8, 16>,
        __args_7: *mut array<u8, 16>,
        __args_8: *mut array<u8, 16>,
        __args_9: *mut array<u8, 16>,
        __args_10: *mut array<u8, 16>,
        __args_11: *mut i32,
        __args_12: *mut bool,
    ) {
        *(this as *mut __tuple_leaf<0, usize>) = __tuple_leaf::<0, usize>::with_t(__args);
        *rt::base_after::<__tuple_leaf<0, usize>, _, __tuple_leaf<1, usize>>(this) =
            __tuple_leaf::<1, usize>::with_t(__args_2);
        (*this).base___tuple_leaf__ = __tuple_leaf::<2, usize>::with_t(__args_3);
        TupleLeafCopyableAnyTuple3CopyableAny::construct_with_t_2(&raw mut (*this).base___tuple_leaf___, __args_4);
        (*this).base___tuple_leaf____ = __tuple_leaf::<4, array<u8, 16>>::with_t(*__args_5);
        (*this).base___tuple_leaf_____ = __tuple_leaf::<5, array<u8, 16>>::with_t(*__args_6);
        (*this).base___tuple_leaf______ = __tuple_leaf::<6, array<u8, 16>>::with_t(*__args_7);
        (*this).base___tuple_leaf_______ = __tuple_leaf::<7, array<u8, 16>>::with_t(*__args_8);
        (*this).base___tuple_leaf________ = __tuple_leaf::<8, array<u8, 16>>::with_t(*__args_9);
        (*this).base___tuple_leaf_________ = __tuple_leaf::<9, array<u8, 16>>::with_t(*__args_10);
        (*this).base___tuple_leaf__________ = __tuple_leaf::<10, i32>::with_t(*__args_11);
        (*this).base___tuple_leaf___________ = __tuple_leaf::<11, bool>::with_t(*__args_12);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, usize>) = (*other).base___tuple_leaf;
        *rt::base_after::<__tuple_leaf<0, usize>, _, __tuple_leaf<1, usize>>(this) = (*other).base___tuple_leaf_;
        (*this).base___tuple_leaf__ = (*other).base___tuple_leaf__;
        (*this).base___tuple_leaf___ =
            TupleLeafCopyableAnyTuple3CopyableAny::new_copy::<()>(&raw const (*other).base___tuple_leaf___);
        (*this).base___tuple_leaf____ = (*other).base___tuple_leaf____;
        (*this).base___tuple_leaf_____ = (*other).base___tuple_leaf_____;
        (*this).base___tuple_leaf______ = (*other).base___tuple_leaf______;
        (*this).base___tuple_leaf_______ = (*other).base___tuple_leaf_______;
        (*this).base___tuple_leaf________ = (*other).base___tuple_leaf________;
        (*this).base___tuple_leaf_________ = (*other).base___tuple_leaf_________;
        (*this).base___tuple_leaf__________ = (*other).base___tuple_leaf__________;
        (*this).base___tuple_leaf___________ = (*other).base___tuple_leaf___________;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut __tuple_leaf<0, usize>) = (*other).base___tuple_leaf;
        *rt::base_after::<__tuple_leaf<0, usize>, _, __tuple_leaf<1, usize>>(this) = (*other).base___tuple_leaf_;
        (*this).base___tuple_leaf__ = (*other).base___tuple_leaf__;
        (*this).base___tuple_leaf___ =
            TupleLeafCopyableAnyTuple3CopyableAny::new_move(&raw mut (*other).base___tuple_leaf___);
        (*this).base___tuple_leaf____ = (*other).base___tuple_leaf____;
        (*this).base___tuple_leaf_____ = (*other).base___tuple_leaf_____;
        (*this).base___tuple_leaf______ = (*other).base___tuple_leaf______;
        (*this).base___tuple_leaf_______ = (*other).base___tuple_leaf_______;
        (*this).base___tuple_leaf________ = (*other).base___tuple_leaf________;
        (*this).base___tuple_leaf_________ = (*other).base___tuple_leaf_________;
        (*this).base___tuple_leaf__________ = (*other).base___tuple_leaf__________;
        (*this).base___tuple_leaf___________ = (*other).base___tuple_leaf___________;
    }
}

impl TupleImplElementOfImplCorpusTypeOptionalCopyableAnyTuple {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_leaf::<3, OptionalCopyableAnyTupleCopyableAnyCopyableAny>::destroy_2(
            &raw mut (*this).base___tuple_leaf___,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut __tuple_leaf<0, optional<usize>>) = __tuple_leaf::<0, optional<usize>>::new();
        *rt::base_after::<__tuple_leaf<0, optional<usize>>, _, __tuple_leaf<1, optional<usize>>>(this) =
            __tuple_leaf::<1, optional<usize>>::new();
        (*this).base___tuple_leaf__ = __tuple_leaf::<2, optional<usize>>::new();
        __tuple_leaf::<3, OptionalCopyableAnyTupleCopyableAnyCopyableAny>::construct(
            &raw mut (*this).base___tuple_leaf___,
        );
        (*this).base___tuple_leaf____ = TupleLeafU8Optional4::new_2();
        (*this).base___tuple_leaf_____ = TupleLeafU8Optional5::new_2();
        (*this).base___tuple_leaf______ = TupleLeafU8Optional6::new_2();
        (*this).base___tuple_leaf_______ = TupleLeafU8Optional7::new_2();
        (*this).base___tuple_leaf________ = TupleLeafU8Optional8::new_2();
        (*this).base___tuple_leaf_________ = TupleLeafU8Optional9::new_2();
        (*this).base___tuple_leaf__________ = __tuple_leaf::<10, optional<i32>>::new();
        (*this).base___tuple_leaf___________ = __tuple_leaf::<11, optional<bool>>::new();
    }
}

impl TupleImplWasmOpcodeElementOfImplWasmOpcode {
    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) {
        __tuple_leaf::<8, ArbitraryImplBool>::destroy(&raw mut (*this).base___tuple_leaf________);
        __tuple_leaf::<7, InRangeImpl<i32>>::destroy(&raw mut (*this).base___tuple_leaf_______);
        __tuple_leaf::<6, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf______);
        __tuple_leaf::<5, OneOfImplI32>::destroy(&raw mut (*this).base___tuple_leaf_____);
        __tuple_leaf::<4, AggregateOfImplSimd128>::destroy(&raw mut (*this).base___tuple_leaf____);
        __tuple_leaf::<3, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf___);
        __tuple_leaf::<2, ElementOfImplWasmOpcode>::destroy(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::destroy(rt::base_after::<
            __tuple_leaf<0, ElementOfImplWasmOpcode>,
            _,
            _,
        >(this));
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::destroy(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
    }

    #[inline]
    pub unsafe fn construct_with___forward_args(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ElementOfImplWasmOpcode,
        __args_2: *mut ElementOfImplWasmOpcode,
        __args_3: *mut ElementOfImplWasmOpcode,
        __args_4: *mut ElementOfImplWasmOpcode,
        __args_5: *mut AggregateOfImplSimd128,
        __args_6: *mut OneOfImplI32,
        __args_7: *mut InRangeImpl<u8>,
        __args_8: *mut InRangeImpl<i32>,
        __args_9: *mut ArbitraryImplBool,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_t_2(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            __args,
        );
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::construct_with_t_2(
            rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, _>(this),
            __args_2,
        );
        __tuple_leaf::<2, ElementOfImplWasmOpcode>::construct_with_t_2(&raw mut (*this).base___tuple_leaf__, __args_3);
        __tuple_leaf::<3, ElementOfImplWasmOpcode>::construct_with_t_2(&raw mut (*this).base___tuple_leaf___, __args_4);
        __tuple_leaf::<4, AggregateOfImplSimd128>::construct_with_t(&raw mut (*this).base___tuple_leaf____, __args_5);
        __tuple_leaf::<5, OneOfImplI32>::construct_with_t(&raw mut (*this).base___tuple_leaf_____, __args_6);
        __tuple_leaf::<6, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf______, __args_7);
        __tuple_leaf::<7, InRangeImpl<i32>>::construct_with_t(&raw mut (*this).base___tuple_leaf_______, __args_8);
        (*this).base___tuple_leaf________ =
            __tuple_leaf::<8, ArbitraryImplBool>::with_t_2::<*mut ArbitraryImplBool>(__args_9);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) =
            __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_copy::<()>(
                other as *const __tuple_leaf<0, ElementOfImplWasmOpcode>,
            );
        *rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, __tuple_leaf<1, ElementOfImplWasmOpcode>>(
            this,
        ) = __tuple_leaf::<1, ElementOfImplWasmOpcode>::new_copy::<()>(
            (other as *const u8).add(size_of::<__tuple_leaf<0, ElementOfImplWasmOpcode>>())
                as *const __tuple_leaf<1, ElementOfImplWasmOpcode>,
        );
        (*this).base___tuple_leaf__ =
            __tuple_leaf::<2, ElementOfImplWasmOpcode>::new_copy::<()>(&raw const (*other).base___tuple_leaf__);
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ElementOfImplWasmOpcode>::new_copy::<()>(&raw const (*other).base___tuple_leaf___);
        __tuple_leaf::<4, AggregateOfImplSimd128>::construct_copy(
            &raw mut (*this).base___tuple_leaf____,
            &raw const (*other).base___tuple_leaf____,
        );
        __tuple_leaf::<5, OneOfImplI32>::construct_copy(
            &raw mut (*this).base___tuple_leaf_____,
            &raw const (*other).base___tuple_leaf_____,
        );
        __tuple_leaf::<6, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf______,
            &raw const (*other).base___tuple_leaf______,
        );
        __tuple_leaf::<7, InRangeImpl<i32>>::construct_copy(
            &raw mut (*this).base___tuple_leaf_______,
            &raw const (*other).base___tuple_leaf_______,
        );
        __tuple_leaf::<8, ArbitraryImplBool>::construct_copy(
            &raw mut (*this).base___tuple_leaf________,
            &raw const (*other).base___tuple_leaf________,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) = __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move(
            other as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
        );
        *rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, __tuple_leaf<1, ElementOfImplWasmOpcode>>(
            this,
        ) = __tuple_leaf::<1, ElementOfImplWasmOpcode>::new_move(rt::base_after::<
            __tuple_leaf<0, ElementOfImplWasmOpcode>,
            _,
            _,
        >(other));
        (*this).base___tuple_leaf__ =
            __tuple_leaf::<2, ElementOfImplWasmOpcode>::new_move(&raw mut (*other).base___tuple_leaf__);
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ElementOfImplWasmOpcode>::new_move(&raw mut (*other).base___tuple_leaf___);
        __tuple_leaf::<4, AggregateOfImplSimd128>::construct_move(
            &raw mut (*this).base___tuple_leaf____,
            &raw mut (*other).base___tuple_leaf____,
        );
        __tuple_leaf::<5, OneOfImplI32>::construct_move(
            &raw mut (*this).base___tuple_leaf_____,
            &raw mut (*other).base___tuple_leaf_____,
        );
        __tuple_leaf::<6, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf______,
            &raw mut (*other).base___tuple_leaf______,
        );
        __tuple_leaf::<7, InRangeImpl<i32>>::construct_move(
            &raw mut (*this).base___tuple_leaf_______,
            &raw mut (*other).base___tuple_leaf_______,
        );
        (*this).base___tuple_leaf________ =
            __tuple_leaf::<8, ArbitraryImplBool>::new_move(&raw mut (*other).base___tuple_leaf________);
    }
}

impl TupleImplDefaultExportKindElementOfImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_leaf::<4, SequenceContainerOfImplStmtSpec>::destroy(&raw mut (*this).base___tuple_leaf____);
        __tuple_leaf::<3, AggregateOfImplU8ArbitraryImpl>::destroy_then_export_spec(
            &raw mut (*this).base___tuple_leaf___,
        );
        __tuple_leaf::<2, InRangeImpl<u8>>::destroy(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, ElementOfImpl<DefaultExportKind>>::destroy(rt::base_after::<
            __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>,
            _,
            _,
        >(this));
        __tuple_leaf::<0, SequenceContainerOfImplEdgeSpec>::destroy_2(
            this as *mut __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut SequenceContainerOfImplEdgeSpec,
        __args_2: *mut ElementOfImpl<DefaultExportKind>,
        __args_3: *mut InRangeImpl<u8>,
        __args_4: *mut AggregateOfImplU8ArbitraryImpl,
        __args_5: *mut SequenceContainerOfImplStmtSpec,
    ) {
        __tuple_leaf::<0, SequenceContainerOfImplEdgeSpec>::construct_with_t(
            this as *mut __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>,
            __args,
        );
        __tuple_leaf::<1, ElementOfImpl<DefaultExportKind>>::construct_with_t_2(
            rt::base_after::<__tuple_leaf<0, SequenceContainerOfImplEdgeSpec>, _, _>(this),
            __args_2,
        );
        __tuple_leaf::<2, InRangeImpl<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_3);
        __tuple_leaf::<3, AggregateOfImplU8ArbitraryImpl>::construct_with_t(
            &raw mut (*this).base___tuple_leaf___,
            __args_4,
        );
        __tuple_leaf::<4, SequenceContainerOfImplStmtSpec>::construct_with_t(
            &raw mut (*this).base___tuple_leaf____,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_leaf::<0, SequenceContainerOfImplEdgeSpec>::construct_copy(
            this as *mut __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>,
            other as *const __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>,
        );
        *rt::base_after::<
            __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>,
            _,
            __tuple_leaf<1, ElementOfImpl<DefaultExportKind>>,
        >(this) = __tuple_leaf::<1, ElementOfImpl<DefaultExportKind>>::new_copy::<()>(
            (other as *const u8).add(size_of::<__tuple_leaf<0, SequenceContainerOfImplEdgeSpec>>())
                as *const __tuple_leaf<1, ElementOfImpl<DefaultExportKind>>,
        );
        __tuple_leaf::<2, InRangeImpl<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*other).base___tuple_leaf__,
        );
        __tuple_leaf::<3, AggregateOfImplU8ArbitraryImpl>::construct_copy(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*other).base___tuple_leaf___,
        );
        __tuple_leaf::<4, SequenceContainerOfImplStmtSpec>::construct_copy(
            &raw mut (*this).base___tuple_leaf____,
            &raw const (*other).base___tuple_leaf____,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_leaf::<0, SequenceContainerOfImplEdgeSpec>::construct_move(
            this as *mut __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>,
            other as *mut __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>,
        );
        *rt::base_after::<
            __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>,
            _,
            __tuple_leaf<1, ElementOfImpl<DefaultExportKind>>,
        >(this) = __tuple_leaf::<1, ElementOfImpl<DefaultExportKind>>::new_move(rt::base_after::<
            __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>,
            _,
            _,
        >(other));
        __tuple_leaf::<2, InRangeImpl<u8>>::construct_move(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*other).base___tuple_leaf__,
        );
        __tuple_leaf::<3, AggregateOfImplU8ArbitraryImpl>::construct_move(
            &raw mut (*this).base___tuple_leaf___,
            &raw mut (*other).base___tuple_leaf___,
        );
        __tuple_leaf::<4, SequenceContainerOfImplStmtSpec>::construct_move(
            &raw mut (*this).base___tuple_leaf____,
            &raw mut (*other).base___tuple_leaf____,
        );
    }
}

impl TupleImplElementOfImplCorpusTypeElementOfImplCorpusTypeU8 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_leaf::<4, ListElementOfImplCorpusType>::destroy_2(&raw mut (*this).base___tuple_leaf____);
        TupleLeafU8ListU8::destroy_2(this as *mut TupleLeafU8ListU8);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
        __args_2: *mut ElementOfImplCorpusType,
        __args_3: *mut u8,
        __args_4: *mut tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
        __args_5: *mut ListElementOfImplCorpusType,
    ) {
        TupleLeafU8ListU8::construct_with_t(this as *mut TupleLeafU8ListU8, __args);
        *rt::base_after::<TupleLeafU8ListU8, _, __tuple_leaf<1, usize>>(this) =
            __tuple_leaf::<1, usize>::with_t(*__args_2);
        (*this).base___tuple_leaf__ = __tuple_leaf::<2, u8>::with_t(*__args_3);
        (*this).base___tuple_leaf___ = TupleLeafElementOfImplCorpusTypeTupleElementOfImplCorpusType::with_t_3(__args_4);
        __tuple_leaf::<4, ListElementOfImplCorpusType>::construct_with_t(
            &raw mut (*this).base___tuple_leaf____,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        TupleLeafU8ListU8::construct_copy(this as *mut TupleLeafU8ListU8, other as *const TupleLeafU8ListU8);
        *rt::base_after::<TupleLeafU8ListU8, _, __tuple_leaf<1, usize>>(this) = (*other).base___tuple_leaf_;
        (*this).base___tuple_leaf__ = (*other).base___tuple_leaf__;
        (*this).base___tuple_leaf___ = (*other).base___tuple_leaf___;
        __tuple_leaf::<4, ListElementOfImplCorpusType>::construct_copy(
            &raw mut (*this).base___tuple_leaf____,
            &raw const (*other).base___tuple_leaf____,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        TupleLeafU8ListU8::construct_move(this as *mut TupleLeafU8ListU8, other as *mut TupleLeafU8ListU8);
        *rt::base_after::<TupleLeafU8ListU8, _, __tuple_leaf<1, usize>>(this) = (*other).base___tuple_leaf_;
        (*this).base___tuple_leaf__ = (*other).base___tuple_leaf__;
        (*this).base___tuple_leaf___ = (*other).base___tuple_leaf___;
        __tuple_leaf::<4, ListElementOfImplCorpusType>::construct_move(
            &raw mut (*this).base___tuple_leaf____,
            &raw mut (*other).base___tuple_leaf____,
        );
    }
}

impl TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeTuple {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_leaf::<4, OptionalElementOfImplCorpusTypeListElementOfImplCorpusType>::destroy_2(
            &raw mut (*this).base___tuple_leaf____,
        );
        __tuple_leaf::<0, OptionalU8List>::destroy_2(this as *mut __tuple_leaf<0, OptionalU8List>);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, OptionalU8List>::new_2(),
            base___tuple_leaf_: __tuple_leaf::<1, optional<usize>>::new(),
            base___tuple_leaf__: __tuple_leaf::<2, optional<u8>>::new(),
            base___tuple_leaf___:
                __tuple_leaf::<3, OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2>::new_2(),
            base___tuple_leaf____: __tuple_leaf::<4, OptionalElementOfImplCorpusTypeListElementOfImplCorpusType>::new_2(
            ),
        }
    }
}

impl TupleImplSimd128DomainSimd128 {
    #[inline]
    pub unsafe fn destroy_simd128_domain(this: *mut Self) {
        __tuple_leaf::<3, Domain<Simd128>>::destroy_2(&raw mut (*this).base___tuple_leaf___);
        __tuple_leaf::<2, Domain<Simd128>>::destroy_2(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, Domain<Simd128>>::destroy_2(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, Domain<Simd128>>::destroy_2(this as *mut __tuple_leaf<0, Domain<Simd128>>);
    }
}

impl TupleImplFuzzExtMulPairwiseTreeDomain {
    #[inline]
    pub unsafe fn destroy_fuzz_ext_mul_pairwise_tree(this: *mut Self) {
        __tuple_leaf::<3, ArbitraryImplBool>::destroy(&raw mut (*this).base___tuple_leaf___);
        __tuple_leaf::<2, InRangeImpl<i32>>::destroy(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, Domain<FuzzExtMulPairwiseTree>>::destroy_2(rt::base_after::<
            __tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>,
            _,
            _,
        >(this));
        __tuple_leaf::<0, AggregateOfImplSimd128DomainSimd128Domain>::destroy_2(
            this as *mut __tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut AggregateOfImplSimd128DomainSimd128Domain,
        __args_2: *mut Domain<FuzzExtMulPairwiseTree>,
        __args_3: *mut InRangeImpl<i32>,
        __args_4: *mut ArbitraryImplBool,
    ) {
        __tuple_leaf::<0, AggregateOfImplSimd128DomainSimd128Domain>::construct_with_t(
            this as *mut __tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>,
            __args,
        );
        __tuple_leaf::<1, Domain<FuzzExtMulPairwiseTree>>::construct_with_t_domain(
            rt::base_after::<__tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>, _, _>(this),
            __args_2,
        );
        __tuple_leaf::<2, InRangeImpl<i32>>::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_3);
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ArbitraryImplBool>::with_t_2::<*mut ArbitraryImplBool>(__args_4);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_leaf::<0, AggregateOfImplSimd128DomainSimd128Domain>::construct_copy(
            this as *mut __tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>,
            other as *const __tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>,
        );
        __tuple_leaf::<1, Domain<FuzzExtMulPairwiseTree>>::construct_copy(
            rt::base_after::<__tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>, _, _>(this),
            (other as *const u8).add(size_of::<__tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>>())
                as *const __tuple_leaf<1, Domain<FuzzExtMulPairwiseTree>>,
        );
        __tuple_leaf::<2, InRangeImpl<i32>>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*other).base___tuple_leaf__,
        );
        __tuple_leaf::<3, ArbitraryImplBool>::construct_copy(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*other).base___tuple_leaf___,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_leaf::<0, AggregateOfImplSimd128DomainSimd128Domain>::construct_move(
            this as *mut __tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>,
            other as *mut __tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>,
        );
        __tuple_leaf::<1, Domain<FuzzExtMulPairwiseTree>>::construct_move_tuple_leaf(
            rt::base_after::<__tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>, _, _>(this),
            rt::base_after::<__tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>, _, _>(other),
        );
        __tuple_leaf::<2, InRangeImpl<i32>>::construct_move(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*other).base___tuple_leaf__,
        );
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ArbitraryImplBool>::new_move(&raw mut (*other).base___tuple_leaf___);
    }
}

impl TupleImplSimd128AggregateOfImpl {
    #[inline]
    pub unsafe fn destroy_simd128_array(this: *mut Self) {
        __tuple_leaf::<3, ArbitraryImplBool>::destroy(&raw mut (*this).base___tuple_leaf___);
        __tuple_leaf::<2, InRangeImpl<i32>>::destroy(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, AggregateOfImplSimd128DomainSimd128>::destroy_simd128(rt::base_after::<
            __tuple_leaf<0, ElementOfImplWasmOpcode>,
            _,
            _,
        >(this));
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::destroy(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ElementOfImplWasmOpcode,
        __args_2: *mut AggregateOfImplSimd128DomainSimd128,
        __args_3: *mut InRangeImpl<i32>,
        __args_4: *mut ArbitraryImplBool,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_t_2(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            __args,
        );
        __tuple_leaf::<1, AggregateOfImplSimd128DomainSimd128>::construct_with_t(
            rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, _>(this),
            __args_2,
        );
        __tuple_leaf::<2, InRangeImpl<i32>>::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_3);
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ArbitraryImplBool>::with_t_2::<*mut ArbitraryImplBool>(__args_4);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) =
            __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_copy::<()>(
                other as *const __tuple_leaf<0, ElementOfImplWasmOpcode>,
            );
        __tuple_leaf::<1, AggregateOfImplSimd128DomainSimd128>::construct_copy(
            rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, _>(this),
            (other as *const u8).add(size_of::<__tuple_leaf<0, ElementOfImplWasmOpcode>>())
                as *const __tuple_leaf<1, AggregateOfImplSimd128DomainSimd128>,
        );
        __tuple_leaf::<2, InRangeImpl<i32>>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*other).base___tuple_leaf__,
        );
        __tuple_leaf::<3, ArbitraryImplBool>::construct_copy(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*other).base___tuple_leaf___,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) = __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move(
            other as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
        );
        __tuple_leaf::<1, AggregateOfImplSimd128DomainSimd128>::construct_move(
            rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, _>(this),
            rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, _>(other),
        );
        __tuple_leaf::<2, InRangeImpl<i32>>::construct_move(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*other).base___tuple_leaf__,
        );
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ArbitraryImplBool>::new_move(&raw mut (*other).base___tuple_leaf___);
    }
}

impl TupleImplWasmOpcodeElementOfImplFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_wasm_opcode_element_of_impl(this: *mut Self) {
        TupleLeafFuzzBinopOpFilterImpl::destroy(&raw mut (*this).base___tuple_leaf___);
        __tuple_leaf::<2, Domain<Simd128>>::destroy_2(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::destroy(rt::base_after::<
            __tuple_leaf<0, ElementOfImplWasmOpcode>,
            _,
            _,
        >(this));
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::destroy(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ElementOfImplWasmOpcode,
        __args_2: *mut ElementOfImplWasmOpcode,
        __args_3: *mut Domain<Simd128>,
        __args_4: *mut FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_t_2(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            __args,
        );
        __tuple_leaf::<1, ElementOfImplWasmOpcode>::construct_with_t_2(
            rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, _>(this),
            __args_2,
        );
        __tuple_leaf::<2, Domain<Simd128>>::construct_with_t_domain(&raw mut (*this).base___tuple_leaf__, __args_3);
        TupleLeafFuzzBinopOpFilterImpl::construct_with_t_fuzz_binop_op(&raw mut (*this).base___tuple_leaf___, __args_4);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) =
            __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_copy::<()>(
                other as *const __tuple_leaf<0, ElementOfImplWasmOpcode>,
            );
        *rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, __tuple_leaf<1, ElementOfImplWasmOpcode>>(
            this,
        ) = __tuple_leaf::<1, ElementOfImplWasmOpcode>::new_copy::<()>(
            (other as *const u8).add(size_of::<__tuple_leaf<0, ElementOfImplWasmOpcode>>())
                as *const __tuple_leaf<1, ElementOfImplWasmOpcode>,
        );
        __tuple_leaf::<2, Domain<Simd128>>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*other).base___tuple_leaf__,
        );
        TupleLeafFuzzBinopOpFilterImpl::construct_copy_3(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*other).base___tuple_leaf___,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) = __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move(
            other as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
        );
        *rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, __tuple_leaf<1, ElementOfImplWasmOpcode>>(
            this,
        ) = __tuple_leaf::<1, ElementOfImplWasmOpcode>::new_move(rt::base_after::<
            __tuple_leaf<0, ElementOfImplWasmOpcode>,
            _,
            _,
        >(other));
        __tuple_leaf::<2, Domain<Simd128>>::construct_move_tuple_leaf(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*other).base___tuple_leaf__,
        );
        TupleLeafFuzzBinopOpFilterImpl::construct_move_3(
            &raw mut (*this).base___tuple_leaf___,
            &raw mut (*other).base___tuple_leaf___,
        );
    }
}

impl TupleImplCopyableAnyTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_copyable_any_tuple(this: *mut Self) {
        TupleLeafCopyableAnyTuple1CopyableAny::destroy_copyable_any(&raw mut (*this).base___tuple_leaf_);
    }

    #[inline]
    pub unsafe fn with_forward_args_copyable_any_tuple(
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_2: *mut tuple<CopyableAny, CopyableAny, CopyableAny>,
        __args_3: *mut i32,
        __args_4: *mut bool,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, usize>::with_t(__args),
            base___tuple_leaf_: TupleLeafCopyableAnyTuple1CopyableAny::with_t_2::<
                *mut tuple<CopyableAny, CopyableAny, CopyableAny>,
            >(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, i32>::with_t(*__args_3),
            base___tuple_leaf___: __tuple_leaf::<3, bool>::with_t(*__args_4),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base___tuple_leaf: (*other).base___tuple_leaf,
            base___tuple_leaf_: TupleLeafCopyableAnyTuple1CopyableAny::new_copy::<()>(
                &raw const (*other).base___tuple_leaf_,
            ),
            base___tuple_leaf__: (*other).base___tuple_leaf__,
            base___tuple_leaf___: (*other).base___tuple_leaf___,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*other).base___tuple_leaf,
            base___tuple_leaf_: TupleLeafCopyableAnyTuple1CopyableAny::new_move(&raw mut (*other).base___tuple_leaf_),
            base___tuple_leaf__: (*other).base___tuple_leaf__,
            base___tuple_leaf___: (*other).base___tuple_leaf___,
        }
    }
}

impl TupleImplCopyableAnyTupleOptional {
    #[inline]
    pub unsafe fn destroy_copyable_any_tuple_optional(this: *mut Self) {
        __tuple_leaf::<1, OptionalCopyableAnyTupleCopyableAnyCopyableAny_2>::destroy_copyable_any_optional(
            rt::base_after::<__tuple_leaf<0, optional<usize>>, _, _>(this),
        );
    }
}

impl TupleImplCopyableAnyOptional {
    #[inline]
    pub unsafe fn destroy_copyable_any_optional(this: *mut Self) {
        __tuple_leaf::<1, OptionalCopyableAny>::destroy(rt::base_after::<
            __tuple_leaf<0, OptionalCopyableAnyTupleCopyableAnyCopyableAny>,
            _,
            _,
        >(this));
        __tuple_leaf::<0, OptionalCopyableAnyTupleCopyableAnyCopyableAny>::destroy_2(
            this as *mut __tuple_leaf<0, OptionalCopyableAnyTupleCopyableAnyCopyableAny>,
        );
    }

    #[inline]
    pub unsafe fn new_usize() -> Self {
        let mut this = Self {
            base___tuple_leaf: rt::room!(__tuple_leaf<0, OptionalCopyableAnyTupleCopyableAnyCopyableAny>),
            base___tuple_leaf_: rt::room!(__tuple_leaf<1, OptionalCopyableAny>),
            base___tuple_leaf__: rt::room!(__tuple_leaf<2, optional<i32>>),
            base___tuple_leaf___: rt::room!(__tuple_leaf<3, optional<bool>>),
        };
        __tuple_leaf::<0, OptionalCopyableAnyTupleCopyableAnyCopyableAny>::construct(
            &raw mut this as *mut __tuple_leaf<0, OptionalCopyableAnyTupleCopyableAnyCopyableAny>,
        );
        *rt::base_after::<
            __tuple_leaf<0, OptionalCopyableAnyTupleCopyableAnyCopyableAny>,
            _,
            __tuple_leaf<1, OptionalCopyableAny>,
        >(&raw mut this) = __tuple_leaf::<1, OptionalCopyableAny>::new_2();
        this.base___tuple_leaf__ = __tuple_leaf::<2, optional<i32>>::new();
        this.base___tuple_leaf___ = __tuple_leaf::<3, optional<bool>>::new();
        this
    }
}

impl TupleImplCopyableAnyCopyableAny {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        __tuple_leaf::<1, CopyableAny>::destroy(rt::base_after::<TupleLeafCopyableAnyTuple0CopyableAny, _, _>(this));
        TupleLeafCopyableAnyTuple0CopyableAny::destroy_2(this as *mut TupleLeafCopyableAnyTuple0CopyableAny);
    }

    #[inline]
    pub unsafe fn with_forward_args_copyable_any(
        p1: __forward_args,
        __args: *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
        __args_2: *mut CopyableAny,
        __args_3: *mut i32,
        __args_4: *mut bool,
    ) -> Self {
        let mut this = Self {
            base___tuple_leaf: rt::room!(TupleLeafCopyableAnyTuple0CopyableAny),
            base___tuple_leaf_: rt::room!(__tuple_leaf<1, CopyableAny>),
            base___tuple_leaf__: rt::room!(__tuple_leaf<2, i32>),
            base___tuple_leaf___: rt::room!(__tuple_leaf<3, bool>),
        };
        TupleLeafCopyableAnyTuple0CopyableAny::construct_with_t_2(
            &raw mut this as *mut TupleLeafCopyableAnyTuple0CopyableAny,
            __args,
        );
        *rt::base_after::<TupleLeafCopyableAnyTuple0CopyableAny, _, __tuple_leaf<1, CopyableAny>>(&raw mut this) =
            __tuple_leaf::<1, CopyableAny>::with_t_2::<*mut CopyableAny>(__args_2);
        this.base___tuple_leaf__ = __tuple_leaf::<2, i32>::with_t(*__args_3);
        this.base___tuple_leaf___ = __tuple_leaf::<3, bool>::with_t(*__args_4);
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base___tuple_leaf: TupleLeafCopyableAnyTuple0CopyableAny::new_copy::<()>(
                other as *const TupleLeafCopyableAnyTuple0CopyableAny,
            ),
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_copy::<()>(
                (other as *const u8).add(size_of::<TupleLeafCopyableAnyTuple0CopyableAny>())
                    as *const __tuple_leaf<1, CopyableAny>,
            ),
            base___tuple_leaf__: (*other).base___tuple_leaf__,
            base___tuple_leaf___: (*other).base___tuple_leaf___,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base___tuple_leaf: TupleLeafCopyableAnyTuple0CopyableAny::new_move(
                other as *mut TupleLeafCopyableAnyTuple0CopyableAny,
            ),
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_move(rt::base_after::<
                TupleLeafCopyableAnyTuple0CopyableAny,
                _,
                _,
            >(other)),
            base___tuple_leaf__: (*other).base___tuple_leaf__,
            base___tuple_leaf___: (*other).base___tuple_leaf___,
        }
    }
}

impl TupleImplNodeMatcherNode {
    #[inline]
    pub unsafe fn destroy_node(this: *mut Self) {
        __tuple_leaf::<3, Matcher<*mut Node>>::destroy_2(&raw mut (*this).base___tuple_leaf___);
        __tuple_leaf::<2, Matcher<*mut Node>>::destroy_2(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, Matcher<*mut Node>>::destroy_2(rt::base_after::<__tuple_leaf<0, Matcher<*mut Node>>, _, _>(
            this,
        ));
        __tuple_leaf::<0, Matcher<*mut Node>>::destroy_2(this as *mut __tuple_leaf<0, Matcher<*mut Node>>);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, Matcher<*mut Node>>::new_copy::<()>(
                other as *const __tuple_leaf<0, Matcher<*mut Node>>,
            ),
            base___tuple_leaf_: __tuple_leaf::<1, Matcher<*mut Node>>::new_copy::<()>(
                (other as *const u8).add(size_of::<__tuple_leaf<0, Matcher<*mut Node>>>())
                    as *const __tuple_leaf<1, Matcher<*mut Node>>,
            ),
            base___tuple_leaf__: __tuple_leaf::<2, Matcher<*mut Node>>::new_copy::<()>(
                &raw const (*other).base___tuple_leaf__,
            ),
            base___tuple_leaf___: __tuple_leaf::<3, Matcher<*mut Node>>::new_copy::<()>(
                &raw const (*other).base___tuple_leaf___,
            ),
        }
    }
}

impl TupleImplWasmOpcodeFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        TupleLeafFuzzBinopOpFuzzBinopOp::destroy(&raw mut (*this).base___tuple_leaf___);
    }

    #[inline]
    pub unsafe fn with_forward_args_wasm_opcode(
        p1: __forward_args,
        __args: WasmOpcode,
        __args_2: WasmOpcode,
        __args_3: Simd128,
        __args_4: *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, u32>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, u32>::with_t(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, Simd128>::with_t(__args_3),
            base___tuple_leaf___: TupleLeafFuzzBinopOpFuzzBinopOp::with_t_2::<
                *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
            >(__args_4),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*other).base___tuple_leaf,
            base___tuple_leaf_: (*other).base___tuple_leaf_,
            base___tuple_leaf__: (*other).base___tuple_leaf__,
            base___tuple_leaf___: TupleLeafFuzzBinopOpFuzzBinopOp::new_move(&raw mut (*other).base___tuple_leaf___),
        }
    }
}

impl __tuple_impl_3<Domain<Value>, MapImplValueVector, MapImplStringMap> {
    #[inline]
    pub unsafe fn destroy_fn_map_impl(this: *mut Self) {
        __tuple_leaf::<2, MapImplStringMap>::destroy_2(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, MapImplValueVector>::destroy_2(rt::base_after::<__tuple_leaf<0, Domain<Value>>, _, _>(this));
        __tuple_leaf::<0, Domain<Value>>::destroy(this as *mut __tuple_leaf<0, Domain<Value>>);
    }

    #[inline]
    pub unsafe fn construct_with_forward_args_value(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut Domain<Value>,
        __args_2: *mut MapImplValueVector,
        __args_3: *mut MapImplStringMap,
    ) {
        __tuple_leaf::<0, Domain<Value>>::construct_with_t_domain(this as *mut __tuple_leaf<0, Domain<Value>>, __args);
        __tuple_leaf::<1, MapImplValueVector>::construct_with_t_fn(
            rt::base_after::<__tuple_leaf<0, Domain<Value>>, _, _>(this),
            __args_2,
        );
        __tuple_leaf::<2, MapImplStringMap>::construct_with_t_fn(&raw mut (*this).base___tuple_leaf__, __args_3);
    }

    #[inline]
    pub unsafe fn construct_copy_value(this: *mut Self, other: *const Self) {
        __tuple_leaf::<0, Domain<Value>>::construct_copy(
            this as *mut __tuple_leaf<0, Domain<Value>>,
            other as *const __tuple_leaf<0, Domain<Value>>,
        );
        __tuple_leaf::<1, MapImplValueVector>::construct_copy_tuple_leaf(
            rt::base_after::<__tuple_leaf<0, Domain<Value>>, _, _>(this),
            (other as *const u8).add(size_of::<__tuple_leaf<0, Domain<Value>>>())
                as *const __tuple_leaf<1, MapImplValueVector>,
        );
        __tuple_leaf::<2, MapImplStringMap>::construct_copy_tuple_leaf(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*other).base___tuple_leaf__,
        );
    }

    #[inline]
    pub unsafe fn construct_move_value(this: *mut Self, other: *mut Self) {
        __tuple_leaf::<0, Domain<Value>>::construct_move_tuple_leaf(
            this as *mut __tuple_leaf<0, Domain<Value>>,
            other as *mut __tuple_leaf<0, Domain<Value>>,
        );
        __tuple_leaf::<1, MapImplValueVector>::construct_move_tuple_leaf(
            rt::base_after::<__tuple_leaf<0, Domain<Value>>, _, _>(this),
            rt::base_after::<__tuple_leaf<0, Domain<Value>>, _, _>(other),
        );
        __tuple_leaf::<2, MapImplStringMap>::construct_move_tuple_leaf(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*other).base___tuple_leaf__,
        );
    }
}

impl TupleImplSimd128DomainUsize {
    #[inline]
    pub unsafe fn destroy_simd128(this: *mut Self) {
        __tuple_leaf::<2, Domain<Simd128>>::destroy_2(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, Domain<Simd128>>::destroy_2(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, Domain<Simd128>>::destroy_2(this as *mut __tuple_leaf<0, Domain<Simd128>>);
    }

    #[inline]
    pub unsafe fn construct_with_forward_args_simd128(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut Domain<Simd128>,
        __args_2: *mut Domain<Simd128>,
        __args_3: *mut Domain<Simd128>,
    ) {
        __tuple_leaf::<0, Domain<Simd128>>::construct_with_t_domain(
            this as *mut __tuple_leaf<0, Domain<Simd128>>,
            __args,
        );
        __tuple_leaf::<1, Domain<Simd128>>::construct_with_t_domain(&raw mut (*this).base___tuple_leaf_, __args_2);
        __tuple_leaf::<2, Domain<Simd128>>::construct_with_t_domain(&raw mut (*this).base___tuple_leaf__, __args_3);
    }

    #[inline]
    pub unsafe fn construct_copy_simd128(this: *mut Self, other: *const Self) {
        __tuple_leaf::<0, Domain<Simd128>>::construct_copy(
            this as *mut __tuple_leaf<0, Domain<Simd128>>,
            other as *const __tuple_leaf<0, Domain<Simd128>>,
        );
        __tuple_leaf::<1, Domain<Simd128>>::construct_copy(
            &raw mut (*this).base___tuple_leaf_,
            &raw const (*other).base___tuple_leaf_,
        );
        __tuple_leaf::<2, Domain<Simd128>>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*other).base___tuple_leaf__,
        );
    }

    #[inline]
    pub unsafe fn construct_move_simd128(this: *mut Self, other: *mut Self) {
        __tuple_leaf::<0, Domain<Simd128>>::construct_move_tuple_leaf(
            this as *mut __tuple_leaf<0, Domain<Simd128>>,
            other as *mut __tuple_leaf<0, Domain<Simd128>>,
        );
        __tuple_leaf::<1, Domain<Simd128>>::construct_move_tuple_leaf(
            &raw mut (*this).base___tuple_leaf_,
            &raw mut (*other).base___tuple_leaf_,
        );
        __tuple_leaf::<2, Domain<Simd128>>::construct_move_tuple_leaf(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*other).base___tuple_leaf__,
        );
    }
}

impl __tuple_impl_3<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes> {
    #[inline]
    pub unsafe fn destroy_struct_type(this: *mut Self) {
        __tuple_leaf::<2, AggregateOfImplYes>::destroy_2(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, AggregateOfImplFieldType>::destroy(rt::base_after::<
            __tuple_leaf<0, AggregateOfImplValType>,
            _,
            _,
        >(this));
        __tuple_leaf::<0, AggregateOfImplValType>::destroy(this as *mut __tuple_leaf<0, AggregateOfImplValType>);
    }
}

impl TupleImplFloat32 {
    #[inline]
    pub unsafe fn destroy_float32(this: *mut Self) {
        __tuple_leaf::<2, Domain<Float32>>::destroy_2(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, Domain<Float32>>::destroy_2(
            rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, _>(this),
        );
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::destroy(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
    }

    #[inline]
    pub unsafe fn construct_with_forward_args_wasm_opcode(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ElementOfImplWasmOpcode,
        __args_2: *mut Domain<Float32>,
        __args_3: *mut Domain<Float32>,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_t_2(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            __args,
        );
        __tuple_leaf::<1, Domain<Float32>>::construct_with_t_domain(
            rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, _>(this),
            __args_2,
        );
        __tuple_leaf::<2, Domain<Float32>>::construct_with_t_domain(&raw mut (*this).base___tuple_leaf__, __args_3);
    }
}

impl
    __tuple_impl_3<
        SequenceContainerOfImplSourceModuleSpec,
        SequenceContainerOfImplSyntheticModuleKind,
        SequenceContainerOfImplDriverActionSpec,
    >
{
    #[inline]
    pub unsafe fn destroy_synthetic_module_kind(this: *mut Self) {
        __tuple_leaf::<2, SequenceContainerOfImplDriverActionSpec>::destroy_2(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, SequenceContainerOfImplSyntheticModuleKind>::destroy(rt::base_after::<
            __tuple_leaf<0, SequenceContainerOfImplSourceModuleSpec>,
            _,
            _,
        >(this));
        __tuple_leaf::<0, SequenceContainerOfImplSourceModuleSpec>::destroy_3(
            this as *mut __tuple_leaf<0, SequenceContainerOfImplSourceModuleSpec>,
        );
    }
}

impl TupleImplElementOfImplCorpusTypeListU8 {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        TupleLeafElementOfImplCorpusTypeListListElementOfImplCorpusType::destroy_2(
            &raw mut (*this).base___tuple_leaf__,
        );
        TupleLeafElementOfImplCorpusTypeListElementOfImplCorpusType::destroy_2(rt::base_after::<
            TupleLeafU8ListTupleU8,
            _,
            _,
        >(this));
        TupleLeafU8ListTupleU8::destroy(this as *mut TupleLeafU8ListTupleU8);
    }
}

impl __tuple_impl_3<OptionalU8ListTuple, OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeListU8> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_optional(this: *mut Self) {
        __tuple_leaf::<2, OptionalElementOfImplCorpusTypeListU8>::destroy_2(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, OptionalElementOfImplCorpusTypeList>::destroy_2(rt::base_after::<
            __tuple_leaf<0, OptionalU8ListTuple>,
            _,
            _,
        >(this));
        __tuple_leaf::<0, OptionalU8ListTuple>::destroy(this as *mut __tuple_leaf<0, OptionalU8ListTuple>);
    }
}

impl TupleImplMember {
    #[inline]
    pub unsafe fn destroy_member(this: *mut Self) {
        TupleLeafThreadStruct::destroy_thread_struct(this as *mut TupleLeafThreadStruct);
    }

    #[inline]
    pub unsafe fn with___forward_args_member(
        p1: __forward_args,
        __args: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        __args_2: *mut rt::MemberFn,
        __args_3: *mut *mut __async_assoc_state,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafThreadStruct::with_t_2::<
                *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
            >(__args),
            base___tuple_leaf_: __tuple_leaf::<1, rt::MemberFn>::with_t_3(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, *mut __async_assoc_state>::with_t(*__args_3),
        }
    }
}

impl TupleImplF64Matcher {
    #[inline]
    pub unsafe fn destroy_f64(this: *mut Self) {
        __tuple_leaf::<2, Matcher<*const SourceLocation, SourceLocation>>::destroy_2(
            &raw mut (*this).base___tuple_leaf__,
        );
        __tuple_leaf::<1, Matcher<f64>>::destroy_2(rt::base_after::<TupleLeafTaskMatcher, _, _>(this));
        TupleLeafTaskMatcher::destroy_task(this as *mut TupleLeafTaskMatcher);
    }
}

impl TupleImplNodeMatcherU32 {
    #[inline]
    pub unsafe fn destroy_node(this: *mut Self) {
        __tuple_leaf::<2, Matcher<u32>>::destroy_2(&raw mut (*this).base___tuple_leaf__);
        __tuple_leaf::<1, Matcher<*mut Node>>::destroy_2(rt::base_after::<__tuple_leaf<0, Matcher<*mut Node>>, _, _>(
            this,
        ));
        __tuple_leaf::<0, Matcher<*mut Node>>::destroy_2(this as *mut __tuple_leaf<0, Matcher<*mut Node>>);
    }
}

impl __tuple_impl<Domain<Simd128>, Domain<Simd128>> {
    #[inline]
    pub unsafe fn destroy_simd128(this: *mut Self) {
        __tuple_leaf::<1, Domain<Simd128>>::destroy_2(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, Domain<Simd128>>::destroy_2(this as *mut __tuple_leaf<0, Domain<Simd128>>);
    }

    #[inline]
    pub unsafe fn construct_with_forward_args_simd128(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut Domain<Simd128>,
        __args_2: *mut Domain<Simd128>,
    ) {
        __tuple_leaf::<0, Domain<Simd128>>::construct_with_t_domain(
            this as *mut __tuple_leaf<0, Domain<Simd128>>,
            __args,
        );
        __tuple_leaf::<1, Domain<Simd128>>::construct_with_t_domain(&raw mut (*this).base___tuple_leaf_, __args_2);
    }

    #[inline]
    pub unsafe fn construct_move_simd128(this: *mut Self, other: *mut Self) {
        __tuple_leaf::<0, Domain<Simd128>>::construct_move_tuple_leaf(
            this as *mut __tuple_leaf<0, Domain<Simd128>>,
            other as *mut __tuple_leaf<0, Domain<Simd128>>,
        );
        __tuple_leaf::<1, Domain<Simd128>>::construct_move_tuple_leaf(
            &raw mut (*this).base___tuple_leaf_,
            &raw mut (*other).base___tuple_leaf_,
        );
    }
}

impl __tuple_impl<AggregateOfImpl_2, MapImplSharedFlag> {
    #[inline]
    pub unsafe fn destroy_constructor_of_closure(this: *mut Self) {
        __tuple_leaf::<1, MapImplSharedFlag>::destroy(rt::base_after::<__tuple_leaf<0, AggregateOfImpl_2>, _, _>(this));
        __tuple_leaf::<0, AggregateOfImpl_2>::destroy_2(this as *mut __tuple_leaf<0, AggregateOfImpl_2>);
    }

    #[inline]
    pub unsafe fn construct_with_forward_args_constructor_of_closure(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut AggregateOfImpl_2,
        __args_2: *mut MapImplSharedFlag,
    ) {
        __tuple_leaf::<0, AggregateOfImpl_2>::construct_with_t_num_type(
            this as *mut __tuple_leaf<0, AggregateOfImpl_2>,
            __args,
        );
        __tuple_leaf::<1, MapImplSharedFlag>::construct_with_t(
            rt::base_after::<__tuple_leaf<0, AggregateOfImpl_2>, _, _>(this),
            __args_2,
        );
    }

    #[inline]
    pub unsafe fn construct_copy_num_type(this: *mut Self, other: *const Self) {
        __tuple_leaf::<0, AggregateOfImpl_2>::construct_copy_0(
            this as *mut __tuple_leaf<0, AggregateOfImpl_2>,
            other as *const __tuple_leaf<0, AggregateOfImpl_2>,
        );
        __tuple_leaf::<1, MapImplSharedFlag>::construct_copy(
            rt::base_after::<__tuple_leaf<0, AggregateOfImpl_2>, _, _>(this),
            (other as *const u8).add(size_of::<__tuple_leaf<0, AggregateOfImpl_2>>())
                as *const __tuple_leaf<1, MapImplSharedFlag>,
        );
    }

    #[inline]
    pub unsafe fn construct_move_num_type(this: *mut Self, other: *mut Self) {
        __tuple_leaf::<0, AggregateOfImpl_2>::construct_move_0(
            this as *mut __tuple_leaf<0, AggregateOfImpl_2>,
            other as *mut __tuple_leaf<0, AggregateOfImpl_2>,
        );
        __tuple_leaf::<1, MapImplSharedFlag>::construct_move(
            rt::base_after::<__tuple_leaf<0, AggregateOfImpl_2>, _, _>(this),
            rt::base_after::<__tuple_leaf<0, AggregateOfImpl_2>, _, _>(other),
        );
    }
}

impl __tuple_impl<ElementOfImplWasmOpcode, Domain<Float32>> {
    #[inline]
    pub unsafe fn destroy_float32(this: *mut Self) {
        __tuple_leaf::<1, Domain<Float32>>::destroy_2(
            rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, _>(this),
        );
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::destroy(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>);
    }

    #[inline]
    pub unsafe fn construct_with_forward_args_float32(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ElementOfImplWasmOpcode,
        __args_2: *mut Domain<Float32>,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_t_2(
            this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
            __args,
        );
        __tuple_leaf::<1, Domain<Float32>>::construct_with_t_domain(
            rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, _>(this),
            __args_2,
        );
    }

    #[inline]
    pub unsafe fn construct_move_wasm_opcode(this: *mut Self, other: *mut Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>) = __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move(
            other as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
        );
        __tuple_leaf::<1, Domain<Float32>>::construct_move_tuple_leaf(
            rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, _>(this),
            rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, _>(other),
        );
    }
}

impl __tuple_impl<SequenceContainerOfImplConstructorOfClosureSubType, ElementOfImpl<bool, VectorBool>> {
    #[inline]
    pub unsafe fn destroy_bool(this: *mut Self) {
        __tuple_leaf::<1, ElementOfImpl<bool, VectorBool>>::destroy(rt::base_after::<
            __tuple_leaf<0, SequenceContainerOfImplConstructorOfClosureSubType>,
            _,
            _,
        >(this));
        __tuple_leaf::<0, SequenceContainerOfImplConstructorOfClosureSubType>::destroy_sub_type(
            this as *mut __tuple_leaf<0, SequenceContainerOfImplConstructorOfClosureSubType>,
        );
    }
}

impl TupleImplSourceLocationMatcherIdleTask {
    #[inline]
    pub unsafe fn destroy_source_location(this: *mut Self) {
        __tuple_leaf::<1, Matcher<*const SourceLocation, SourceLocation>>::destroy_2(
            &raw mut (*this).base___tuple_leaf_,
        );
        TupleLeafIdleTaskMatcher::destroy_idle_task(this as *mut TupleLeafIdleTaskMatcher);
    }
}

impl TupleImplSourceLocationMatcherTask {
    #[inline]
    pub unsafe fn destroy_source_location(this: *mut Self) {
        __tuple_leaf::<1, Matcher<*const SourceLocation, SourceLocation>>::destroy_2(
            &raw mut (*this).base___tuple_leaf_,
        );
        TupleLeafTaskMatcher::destroy_task(this as *mut TupleLeafTaskMatcher);
    }
}

impl __tuple_impl<Matcher<*mut Isolate>, Matcher<u32>> {
    #[inline]
    pub unsafe fn destroy_u32(this: *mut Self) {
        __tuple_leaf::<1, Matcher<u32>>::destroy_2(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, Matcher<*mut Isolate>>::destroy_isolate(this as *mut __tuple_leaf<0, Matcher<*mut Isolate>>);
    }
}

impl TupleImplObjectMatcher {
    #[inline]
    pub unsafe fn destroy_object(this: *mut Self) {
        __tuple_leaf::<1, Matcher<Local<Object>>>::destroy_object(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, Matcher<*mut Isolate>>::destroy_isolate(this as *mut __tuple_leaf<0, Matcher<*mut Isolate>>);
    }
}

impl TupleImplSharedArrayBufferMatcher {
    #[inline]
    pub unsafe fn destroy_shared_array_buffer(this: *mut Self) {
        __tuple_leaf::<1, Matcher<Local<SharedArrayBuffer>>>::destroy_shared_array_buffer(
            &raw mut (*this).base___tuple_leaf_,
        );
        __tuple_leaf::<0, Matcher<*mut Isolate>>::destroy_isolate(this as *mut __tuple_leaf<0, Matcher<*mut Isolate>>);
    }
}

impl __tuple_impl<Matcher<*mut Node>, Matcher<*mut Node>> {
    #[inline]
    pub unsafe fn destroy_node(this: *mut Self) {
        __tuple_leaf::<1, Matcher<*mut Node>>::destroy_2(&raw mut (*this).base___tuple_leaf_);
        __tuple_leaf::<0, Matcher<*mut Node>>::destroy_2(this as *mut __tuple_leaf<0, Matcher<*mut Node>>);
    }
}

impl __tuple_impl_6<ParamGenerator<path>, GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_leaf::<0, ParamGenerator<path>>::destroy(this as *mut __tuple_leaf<0, ParamGenerator<path>>);
    }

    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: *mut ParamGenerator<path>,
        __args_2: *mut GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure,
    ) -> Self {
        let this = Self {
            base: __tuple_leaf::<0, ParamGenerator<path>>::with_t_5::<()>(__args),
            _of: std::marker::PhantomData,
        };
        _ = TupleLeafTrue::<1, GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure>::new::<
            *mut GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure,
        >(__args_2);
        this
    }
}

impl TupleImplUsize<Domain<Value>> {
    #[inline]
    pub unsafe fn destroy_value(this: *mut Self) {
        __tuple_leaf::<0, Domain<Value>>::destroy(this as *mut __tuple_leaf<0, Domain<Value>>);
    }

    #[inline]
    pub unsafe fn construct_with_forward_args_value(this: *mut Self, p1: __forward_args, __args: *mut Domain<Value>) {
        __tuple_leaf::<0, Domain<Value>>::construct_with_t_domain(this as *mut __tuple_leaf<0, Domain<Value>>, __args);
    }

    #[inline]
    pub unsafe fn construct_move_value(this: *mut Self, other: *mut Self) {
        __tuple_leaf::<0, Domain<Value>>::construct_move_tuple_leaf(
            this as *mut __tuple_leaf<0, Domain<Value>>,
            other as *mut __tuple_leaf<0, Domain<Value>>,
        );
    }
}

impl TupleImplUsize<AggregateOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn destroy_field_type_aggregate_of_impl(this: *mut Self) {
        __tuple_leaf::<0, AggregateOfImplConstructorOfClosure>::destroy_field_type(
            this as *mut __tuple_leaf<0, AggregateOfImplConstructorOfClosure>,
        );
    }
}

impl TupleImplUsize<AggregateOfImpl_2> {
    #[inline]
    pub unsafe fn destroy_num_type(this: *mut Self) {
        __tuple_leaf::<0, AggregateOfImpl_2>::destroy_2(this as *mut __tuple_leaf<0, AggregateOfImpl_2>);
    }

    #[inline]
    pub unsafe fn construct_with_forward_args_num_type(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut AggregateOfImpl_2,
    ) {
        __tuple_leaf::<0, AggregateOfImpl_2>::construct_with_t_num_type(
            this as *mut __tuple_leaf<0, AggregateOfImpl_2>,
            __args,
        );
    }

    #[inline]
    pub unsafe fn construct_copy_num_type(this: *mut Self, other: *const Self) {
        __tuple_leaf::<0, AggregateOfImpl_2>::construct_copy_0(
            this as *mut __tuple_leaf<0, AggregateOfImpl_2>,
            other as *const __tuple_leaf<0, AggregateOfImpl_2>,
        );
    }

    #[inline]
    pub unsafe fn construct_move_num_type(this: *mut Self, other: *mut Self) {
        __tuple_leaf::<0, AggregateOfImpl_2>::construct_move_0(
            this as *mut __tuple_leaf<0, AggregateOfImpl_2>,
            other as *mut __tuple_leaf<0, AggregateOfImpl_2>,
        );
    }
}

impl TupleImplUsize<MapImplValue> {
    #[inline]
    pub unsafe fn destroy_fn_map_impl(this: *mut Self) {
        __tuple_leaf::<0, MapImplValue>::destroy_2(this as *mut __tuple_leaf<0, MapImplValue>);
    }

    #[inline]
    pub unsafe fn construct_with___forward_args_fn(this: *mut Self, p1: __forward_args, __args: *mut MapImplValue) {
        __tuple_leaf::<0, MapImplValue>::construct_with_t_fn(this as *mut __tuple_leaf<0, MapImplValue>, __args);
    }

    #[inline]
    pub unsafe fn construct_copy_fn(this: *mut Self, other: *const Self) {
        __tuple_leaf::<0, MapImplValue>::construct_copy_tuple_leaf(
            this as *mut __tuple_leaf<0, MapImplValue>,
            other as *const __tuple_leaf<0, MapImplValue>,
        );
    }

    #[inline]
    pub unsafe fn construct_move_fn(this: *mut Self, other: *mut Self) {
        __tuple_leaf::<0, MapImplValue>::construct_move_tuple_leaf(
            this as *mut __tuple_leaf<0, MapImplValue>,
            other as *mut __tuple_leaf<0, MapImplValue>,
        );
    }
}

impl TupleImplUsize<SequenceContainerOfImplFieldType> {
    #[inline]
    pub unsafe fn destroy_field_type_vector(this: *mut Self) {
        __tuple_leaf::<0, SequenceContainerOfImplFieldType>::destroy_2(
            this as *mut __tuple_leaf<0, SequenceContainerOfImplFieldType>,
        );
    }
}

impl
    TupleImplUsize<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >
{
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        TupleLeafElementOfImplCorpusTypeListVariant::destroy_2(
            this as *mut TupleLeafElementOfImplCorpusTypeListVariant,
        );
    }
}

impl TupleImplUsize<OptionalElementOfImplCorpusTypeVariantList> {
    #[inline]
    pub unsafe fn destroy_tuple(this: *mut Self) {
        __tuple_leaf::<0, OptionalElementOfImplCorpusTypeVariantList>::destroy_2(
            this as *mut __tuple_leaf<0, OptionalElementOfImplCorpusTypeVariantList>,
        );
    }
}

impl TupleImplUsize<OptionalU8TupleList> {
    #[inline]
    pub unsafe fn destroy_u8_optional(this: *mut Self) {
        __tuple_leaf::<0, OptionalU8TupleList>::destroy_u8_optional(this as *mut __tuple_leaf<0, OptionalU8TupleList>);
    }
}

impl TupleImplUsize<TupleU8ListTupleU8> {
    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        __tuple_leaf::<0, TupleU8ListTupleU8>::destroy_u8(this as *mut __tuple_leaf<0, TupleU8ListTupleU8>);
    }
}

impl TupleImplUsize<vector<Module, allocator<Module>>> {
    #[inline]
    pub unsafe fn destroy_module(this: *mut Self) {
        TupleLeafModuleModule::destroy_module(this as *mut TupleLeafModuleModule);
    }
}

impl TupleImplUsize<Matcher<EmbedderStackState>> {
    #[inline]
    pub unsafe fn destroy_embedder_stack_state(this: *mut Self) {
        __tuple_leaf::<0, Matcher<EmbedderStackState>>::destroy_embedder_stack_state(
            this as *mut __tuple_leaf<0, Matcher<EmbedderStackState>>,
        );
    }
}

impl TupleImplUsize<Matcher<GCConfig>> {
    #[inline]
    pub unsafe fn destroy_gc_config(this: *mut Self) {
        __tuple_leaf::<0, Matcher<GCConfig>>::destroy_gc_config(this as *mut __tuple_leaf<0, Matcher<GCConfig>>);
    }
}

impl TupleImplUsize<Matcher<f64>> {
    #[inline]
    pub unsafe fn destroy_f64(this: *mut Self) {
        __tuple_leaf::<0, Matcher<f64>>::destroy_2(this as *mut __tuple_leaf<0, Matcher<f64>>);
    }
}

impl TupleImplUsize<Matcher<usize>> {
    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) {
        __tuple_leaf::<0, Matcher<usize>>::destroy_usize(this as *mut __tuple_leaf<0, Matcher<usize>>);
    }
}

impl TupleImplUsize<Matcher<*mut Isolate>> {
    #[inline]
    pub unsafe fn destroy_isolate(this: *mut Self) {
        __tuple_leaf::<0, Matcher<*mut Isolate>>::destroy_isolate(this as *mut __tuple_leaf<0, Matcher<*mut Isolate>>);
    }
}

impl TupleImplUsize<Matcher<FunctionRef<unsafe fn(usize) -> bool>>> {
    #[inline]
    pub unsafe fn destroy_fn_function_ref(this: *mut Self) {
        TupleLeafFnFunctionRef::destroy_fn_function_ref(this as *mut TupleLeafFnFunctionRef);
    }
}

impl TupleImplUsize<Matcher<*mut Node>> {
    #[inline]
    pub unsafe fn destroy_node(this: *mut Self) {
        __tuple_leaf::<0, Matcher<*mut Node>>::destroy_2(this as *mut __tuple_leaf<0, Matcher<*mut Node>>);
    }
}

impl __tuple_impl_9<optional<u8>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, optional<u8>>::new(),
            base___tuple_leaf_: __tuple_leaf::<1, optional<u8>>::new(),
            base___tuple_leaf__: __tuple_leaf::<2, optional<u8>>::new(),
            base___tuple_leaf___: __tuple_leaf::<3, optional<u8>>::new(),
            base___tuple_leaf____: __tuple_leaf::<4, optional<u8>>::new(),
            base___tuple_leaf_____: __tuple_leaf::<5, optional<u8>>::new(),
            base___tuple_leaf______: __tuple_leaf::<6, optional<u8>>::new(),
            base___tuple_leaf_______: __tuple_leaf::<7, optional<u8>>::new(),
            base___tuple_leaf________: __tuple_leaf::<8, optional<u8>>::new(),
            base___tuple_leaf_________: __tuple_leaf::<9, optional<u8>>::new(),
            base___tuple_leaf__________: __tuple_leaf::<10, optional<u8>>::new(),
            base___tuple_leaf___________: __tuple_leaf::<11, optional<u8>>::new(),
            base___tuple_leaf____________: __tuple_leaf::<12, optional<u8>>::new(),
            base___tuple_leaf_____________: __tuple_leaf::<13, optional<u8>>::new(),
            base___tuple_leaf______________: __tuple_leaf::<14, optional<u8>>::new(),
            base___tuple_leaf_______________: __tuple_leaf::<15, optional<u8>>::new(),
        }
    }
}

impl TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeOptional {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut __tuple_leaf<0, optional<usize>>) = __tuple_leaf::<0, optional<usize>>::new();
        *rt::base_after::<__tuple_leaf<0, optional<usize>>, _, __tuple_leaf<1, optional<usize>>>(this) =
            __tuple_leaf::<1, optional<usize>>::new();
        (*this).base___tuple_leaf__ = __tuple_leaf::<2, optional<usize>>::new();
        (*this).base___tuple_leaf___ = __tuple_leaf::<3, optional<usize>>::new();
        (*this).base___tuple_leaf____ = __tuple_leaf::<4, OptionalCopyableAnyTupleCopyableAny>::new_2();
        (*this).base___tuple_leaf_____ = __tuple_leaf::<5, OptionalElementOfImplCorpusTypeVariantI32>::new_2();
        (*this).base___tuple_leaf______ = __tuple_leaf::<6, optional<u8>>::new();
        (*this).base___tuple_leaf_______ = __tuple_leaf::<7, optional<i32>>::new();
        (*this).base___tuple_leaf________ = __tuple_leaf::<8, optional<bool>>::new();
    }
}

impl TupleImplBoolOptional {
    #[inline]
    pub unsafe fn new_usize() -> Self {
        let mut this = Self {
            base___tuple_leaf: rt::room!(TupleLeafElementOfImplCorpusTypeOptional),
            base___tuple_leaf_: rt::room!(__tuple_leaf<1, optional<bool>>),
        };
        TupleLeafElementOfImplCorpusTypeOptional::construct(
            &raw mut this as *mut TupleLeafElementOfImplCorpusTypeOptional,
        );
        *rt::base_after::<TupleLeafElementOfImplCorpusTypeOptional, _, __tuple_leaf<1, optional<bool>>>(
            &raw mut this,
        ) = __tuple_leaf::<1, optional<bool>>::new();
        this
    }
}

impl __tuple_impl_10<ElementOfImplCorpusType, u8, bool> {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_2: ElementOfImplCorpusType,
        __args_3: u8,
        __args_4: u8,
        __args_5: ElementOfImplCorpusType,
        __args_6: ElementOfImplCorpusType,
        __args_7: u8,
        __args_8: u8,
        __args_9: ElementOfImplCorpusType,
        __args_10: u8,
        __args_11: bool,
        __args_12: ElementOfImplCorpusType,
        __args_13: bool,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, usize>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, usize>::with_t(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, u8>::with_t(__args_3),
            base___tuple_leaf___: __tuple_leaf::<3, u8>::with_t(__args_4),
            base___tuple_leaf____: __tuple_leaf::<4, ElementOfImplCorpusType>::with_t(__args_5),
            base___tuple_leaf_____: __tuple_leaf::<5, ElementOfImplCorpusType>::with_t(__args_6),
            base___tuple_leaf______: __tuple_leaf::<6, u8>::with_t(__args_7),
            base___tuple_leaf_______: __tuple_leaf::<7, u8>::with_t(__args_8),
            base___tuple_leaf________: __tuple_leaf::<8, ElementOfImplCorpusType>::with_t(__args_9),
            base___tuple_leaf_________: __tuple_leaf::<9, u8>::with_t(__args_10),
            base___tuple_leaf__________: __tuple_leaf::<10, bool>::with_t(__args_11),
            base___tuple_leaf___________: __tuple_leaf::<11, ElementOfImplCorpusType>::with_t(__args_12),
            base___tuple_leaf____________: __tuple_leaf::<12, bool>::with_t(__args_13),
        }
    }
}

impl TupleImplWasmOpcodeU8ArraySimd128 {
    #[inline]
    pub unsafe fn construct_with___forward_args(
        this: *mut Self,
        p1: __forward_args,
        __args: WasmOpcode,
        __args_2: WasmOpcode,
        __args_3: WasmOpcode,
        __args_4: *mut array<Simd128, 4>,
        __args_5: array<u8, 16>,
        __args_6: array<u8, 16>,
        __args_7: array<u8, 16>,
        __args_8: array<u8, 16>,
        __args_9: array<u8, 16>,
        __args_10: array<u8, 16>,
        __args_11: i32,
        __args_12: bool,
    ) {
        *(this as *mut __tuple_leaf<0, u32>) = __tuple_leaf::<0, u32>::with_t(__args);
        *rt::base_after::<__tuple_leaf<0, u32>, _, __tuple_leaf<1, u32>>(this) =
            __tuple_leaf::<1, u32>::with_t(__args_2);
        (*this).base___tuple_leaf__ = __tuple_leaf::<2, u32>::with_t(__args_3);
        __tuple_leaf::<3, array<Simd128, 4>>::construct_with_t_3(&raw mut (*this).base___tuple_leaf___, __args_4);
        (*this).base___tuple_leaf____ = __tuple_leaf::<4, array<u8, 16>>::with_t(__args_5);
        (*this).base___tuple_leaf_____ = __tuple_leaf::<5, array<u8, 16>>::with_t(__args_6);
        (*this).base___tuple_leaf______ = __tuple_leaf::<6, array<u8, 16>>::with_t(__args_7);
        (*this).base___tuple_leaf_______ = __tuple_leaf::<7, array<u8, 16>>::with_t(__args_8);
        (*this).base___tuple_leaf________ = __tuple_leaf::<8, array<u8, 16>>::with_t(__args_9);
        (*this).base___tuple_leaf_________ = __tuple_leaf::<9, array<u8, 16>>::with_t(__args_10);
        (*this).base___tuple_leaf__________ = __tuple_leaf::<10, i32>::with_t(__args_11);
        (*this).base___tuple_leaf___________ = __tuple_leaf::<11, bool>::with_t(__args_12);
    }
}

impl TupleImplElementOfImplCorpusTypeCopyableAnyCopyableAny {
    #[inline]
    pub unsafe fn new_element_of_impl_corpus_type(
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_2: ElementOfImplCorpusType,
        __args_3: ElementOfImplCorpusType,
        __args_4: ElementOfImplCorpusType,
        __args_5: *mut TupleCopyableAnyCopyableAny,
        __args_6: *mut variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
        __args_7: *mut u8,
        __args_8: *mut i32,
        __args_9: *mut bool,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, usize>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, usize>::with_t(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, usize>::with_t(__args_3),
            base___tuple_leaf___: __tuple_leaf::<3, ElementOfImplCorpusType>::with_t(__args_4),
            base___tuple_leaf____: __tuple_leaf::<4, TupleCopyableAnyCopyableAny>::with_t_2::<
                *mut TupleCopyableAnyCopyableAny,
            >(__args_5),
            base___tuple_leaf_____: TupleLeafElementOfImplCorpusTypeVariant5ElementOfImplCorpusType::with_t(*__args_6),
            base___tuple_leaf______: __tuple_leaf::<6, u8>::with_t(*__args_7),
            base___tuple_leaf_______: __tuple_leaf::<7, i32>::with_t(*__args_8),
            base___tuple_leaf________: __tuple_leaf::<8, bool>::with_t(*__args_9),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base___tuple_leaf: (*other).base___tuple_leaf,
            base___tuple_leaf_: (*other).base___tuple_leaf_,
            base___tuple_leaf__: (*other).base___tuple_leaf__,
            base___tuple_leaf___: (*other).base___tuple_leaf___,
            base___tuple_leaf____: __tuple_leaf::<4, TupleCopyableAnyCopyableAny>::new_copy::<()>(
                &raw const (*other).base___tuple_leaf____,
            ),
            base___tuple_leaf_____: (*other).base___tuple_leaf_____,
            base___tuple_leaf______: (*other).base___tuple_leaf______,
            base___tuple_leaf_______: (*other).base___tuple_leaf_______,
            base___tuple_leaf________: (*other).base___tuple_leaf________,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*other).base___tuple_leaf,
            base___tuple_leaf_: (*other).base___tuple_leaf_,
            base___tuple_leaf__: (*other).base___tuple_leaf__,
            base___tuple_leaf___: (*other).base___tuple_leaf___,
            base___tuple_leaf____: __tuple_leaf::<4, TupleCopyableAnyCopyableAny>::new_move(
                &raw mut (*other).base___tuple_leaf____,
            ),
            base___tuple_leaf_____: (*other).base___tuple_leaf_____,
            base___tuple_leaf______: (*other).base___tuple_leaf______,
            base___tuple_leaf_______: (*other).base___tuple_leaf_______,
            base___tuple_leaf________: (*other).base___tuple_leaf________,
        }
    }
}

impl TupleImplWasmOpcodeU8Simd128 {
    #[inline]
    pub unsafe fn new_wasm_opcode(
        p1: __forward_args,
        __args: WasmOpcode,
        __args_2: WasmOpcode,
        __args_3: WasmOpcode,
        __args_4: WasmOpcode,
        __args_5: *mut array<Simd128, 2>,
        __args_6: i32,
        __args_7: u8,
        __args_8: i32,
        __args_9: bool,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, u32>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, u32>::with_t(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, u32>::with_t(__args_3),
            base___tuple_leaf___: __tuple_leaf::<3, u32>::with_t(__args_4),
            base___tuple_leaf____: __tuple_leaf::<4, array<Simd128, 2>>::with_t_3(__args_5),
            base___tuple_leaf_____: __tuple_leaf::<5, i32>::with_t(__args_6),
            base___tuple_leaf______: __tuple_leaf::<6, u8>::with_t(__args_7),
            base___tuple_leaf_______: __tuple_leaf::<7, i32>::with_t(__args_8),
            base___tuple_leaf________: __tuple_leaf::<8, bool>::with_t(__args_9),
        }
    }
}

impl TupleImplI32ArbitraryImplBool {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ArbitraryImpl<i32>,
        __args_2: *mut ArbitraryImpl<i32>,
        __args_3: *mut SequenceContainerOfImplU8,
        __args_4: *mut ArbitraryImplBool,
    ) {
        __tuple_leaf::<0, ArbitraryImpl<i32>>::construct_with_t_2(
            this as *mut __tuple_leaf<0, ArbitraryImpl<i32>>,
            __args,
        );
        __tuple_leaf::<1, ArbitraryImpl<i32>>::construct_with_t_2(
            rt::base_after::<__tuple_leaf<0, ArbitraryImpl<i32>>, _, _>(this),
            __args_2,
        );
        __tuple_leaf::<2, SequenceContainerOfImplU8>::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_3);
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ArbitraryImplBool>::with_t_2::<*mut ArbitraryImplBool>(__args_4);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, ArbitraryImpl<i32>>) =
            __tuple_leaf::<0, ArbitraryImpl<i32>>::new_copy::<()>(other as *const __tuple_leaf<0, ArbitraryImpl<i32>>);
        *rt::base_after::<__tuple_leaf<0, ArbitraryImpl<i32>>, _, __tuple_leaf<1, ArbitraryImpl<i32>>>(this) =
            __tuple_leaf::<1, ArbitraryImpl<i32>>::new_copy::<()>(
                (other as *const u8).add(size_of::<__tuple_leaf<0, ArbitraryImpl<i32>>>())
                    as *const __tuple_leaf<1, ArbitraryImpl<i32>>,
            );
        __tuple_leaf::<2, SequenceContainerOfImplU8>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*other).base___tuple_leaf__,
        );
        __tuple_leaf::<3, ArbitraryImplBool>::construct_copy(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*other).base___tuple_leaf___,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut __tuple_leaf<0, ArbitraryImpl<i32>>) =
            __tuple_leaf::<0, ArbitraryImpl<i32>>::new_move(other as *mut __tuple_leaf<0, ArbitraryImpl<i32>>);
        *rt::base_after::<__tuple_leaf<0, ArbitraryImpl<i32>>, _, __tuple_leaf<1, ArbitraryImpl<i32>>>(this) =
            __tuple_leaf::<1, ArbitraryImpl<i32>>::new_move(
                rt::base_after::<__tuple_leaf<0, ArbitraryImpl<i32>>, _, _>(other),
            );
        __tuple_leaf::<2, SequenceContainerOfImplU8>::construct_move(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*other).base___tuple_leaf__,
        );
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ArbitraryImplBool>::new_move(&raw mut (*other).base___tuple_leaf___);
    }
}

impl TupleImplUsize_2<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn with_forward_args_element_of_impl_corpus_type(
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_2: ElementOfImplCorpusType,
        __args_3: *mut CopyableAny,
        __args_4: *mut CopyableAny,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, usize>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, usize>::with_t(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::with_t_2::<*mut CopyableAny>(__args_3),
            base___tuple_leaf___: __tuple_leaf::<3, CopyableAny>::with_t_2::<*mut CopyableAny>(__args_4),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base___tuple_leaf: (*other).base___tuple_leaf,
            base___tuple_leaf_: (*other).base___tuple_leaf_,
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::new_copy::<()>(
                &raw const (*other).base___tuple_leaf__,
            ),
            base___tuple_leaf___: __tuple_leaf::<3, CopyableAny>::new_copy::<()>(
                &raw const (*other).base___tuple_leaf___,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*other).base___tuple_leaf,
            base___tuple_leaf_: (*other).base___tuple_leaf_,
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::new_move(&raw mut (*other).base___tuple_leaf__),
            base___tuple_leaf___: __tuple_leaf::<3, CopyableAny>::new_move(&raw mut (*other).base___tuple_leaf___),
        }
    }
}

impl TupleImplI32_4U8 {
    #[inline]
    pub unsafe fn with___forward_args_i32(
        p1: __forward_args,
        __args: i32,
        __args_2: i32,
        __args_3: *mut vector<u8, allocator<u8>>,
        __args_4: *mut bool,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, i32>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, i32>::with_t(__args_2),
            base___tuple_leaf__: TupleLeafU8_2U8::with_t_2::<*mut vector<u8, allocator<u8>>>(__args_3),
            base___tuple_leaf___: __tuple_leaf::<3, bool>::with_t(*__args_4),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base___tuple_leaf: (*other).base___tuple_leaf,
            base___tuple_leaf_: (*other).base___tuple_leaf_,
            base___tuple_leaf__: TupleLeafU8_2U8::new_copy_u8(&raw const (*other).base___tuple_leaf__),
            base___tuple_leaf___: (*other).base___tuple_leaf___,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*other).base___tuple_leaf,
            base___tuple_leaf_: (*other).base___tuple_leaf_,
            base___tuple_leaf__: TupleLeafU8_2U8::new_move(&raw mut (*other).base___tuple_leaf__),
            base___tuple_leaf___: (*other).base___tuple_leaf___,
        }
    }
}

impl TupleImplFuzzExtMulPairwiseTreeSimd128 {
    #[inline]
    pub unsafe fn with_forward_args_fuzz_ext_mul_pairwise_tree(
        p1: __forward_args,
        __args: *mut array<Simd128, 4>,
        __args_2: *mut FuzzExtMulPairwiseTree,
        __args_3: i32,
        __args_4: bool,
    ) -> Self {
        let mut this = Self {
            base___tuple_leaf: rt::room!(__tuple_leaf<0, array<Simd128, 4>>),
            base___tuple_leaf_: rt::room!(__tuple_leaf<1, FuzzExtMulPairwiseTree>),
            base___tuple_leaf__: rt::room!(__tuple_leaf<2, i32>),
            base___tuple_leaf___: rt::room!(__tuple_leaf<3, bool>),
        };
        __tuple_leaf::<0, array<Simd128, 4>>::construct_with_t_3(
            &raw mut this as *mut __tuple_leaf<0, array<Simd128, 4>>,
            __args,
        );
        *rt::base_after::<__tuple_leaf<0, array<Simd128, 4>>, _, __tuple_leaf<1, FuzzExtMulPairwiseTree>>(
            &raw mut this,
        ) = __tuple_leaf::<1, FuzzExtMulPairwiseTree>::with_t_3(__args_2);
        this.base___tuple_leaf__ = __tuple_leaf::<2, i32>::with_t(__args_3);
        this.base___tuple_leaf___ = __tuple_leaf::<3, bool>::with_t(__args_4);
        this
    }
}

impl TupleImplI32OptionalBool {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: optional<i32>,
        __args_2: optional<i32>,
        __args_3: *mut OptionalU8Vector,
        __args_4: *mut optional<bool>,
    ) {
        *(this as *mut __tuple_leaf<0, optional<i32>>) = __tuple_leaf::<0, optional<i32>>::with_t(__args);
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, optional<i32>>::with_t(__args_2);
        __tuple_leaf::<2, OptionalU8Vector>::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_3);
        (*this).base___tuple_leaf___ = __tuple_leaf::<3, optional<bool>>::with_t(*__args_4);
    }
}

impl TupleImplSimd128ArraySimd128 {
    #[inline]
    pub unsafe fn with_forward_args_simd128(
        p1: __forward_args,
        __args: WasmOpcode,
        __args_2: *mut array<Simd128, 3>,
        __args_3: i32,
        __args_4: bool,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, u32>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, array<Simd128, 3>>::with_t_3(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, i32>::with_t(__args_3),
            base___tuple_leaf___: __tuple_leaf::<3, bool>::with_t(__args_4),
        }
    }
}

impl __tuple_impl_3<CopyableAny, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn with_forward_args_copyable_any(
        p1: __forward_args,
        __args: *mut CopyableAny,
        __args_2: *mut CopyableAny,
        __args_3: *mut CopyableAny,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, CopyableAny>::with_t_2::<*mut CopyableAny>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::with_t_2::<*mut CopyableAny>(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::with_t_2::<*mut CopyableAny>(__args_3),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, CopyableAny>::new_move(other as *mut __tuple_leaf<0, CopyableAny>),
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_move(&raw mut (*other).base___tuple_leaf_),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::new_move(&raw mut (*other).base___tuple_leaf__),
        }
    }
}

impl TupleImplOpKindThenSettleKind {
    #[inline]
    pub unsafe fn construct_with_forward_args_then_settle_kind(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ElementOfImpl<ThenSettleKind>,
        __args_2: *mut ElementOfImpl<OpKind>,
        __args_3: *mut ArbitraryImpl<u8>,
    ) {
        __tuple_leaf::<0, ElementOfImpl<ThenSettleKind>>::construct_with_t_2(
            this as *mut __tuple_leaf<0, ElementOfImpl<ThenSettleKind>>,
            __args,
        );
        __tuple_leaf::<1, ElementOfImpl<OpKind>>::construct_with_t_2(
            rt::base_after::<__tuple_leaf<0, ElementOfImpl<ThenSettleKind>>, _, _>(this),
            __args_2,
        );
        __tuple_leaf::<2, ArbitraryImpl<u8>>::construct_with_t_2(&raw mut (*this).base___tuple_leaf__, __args_3);
    }

    #[inline]
    pub unsafe fn construct_copy_then_settle_kind(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImpl<ThenSettleKind>>) =
            __tuple_leaf::<0, ElementOfImpl<ThenSettleKind>>::new_copy::<()>(
                other as *const __tuple_leaf<0, ElementOfImpl<ThenSettleKind>>,
            );
        *rt::base_after::<__tuple_leaf<0, ElementOfImpl<ThenSettleKind>>, _, __tuple_leaf<1, ElementOfImpl<OpKind>>>(
            this,
        ) = __tuple_leaf::<1, ElementOfImpl<OpKind>>::new_copy::<()>(
            (other as *const u8).add(size_of::<__tuple_leaf<0, ElementOfImpl<ThenSettleKind>>>())
                as *const __tuple_leaf<1, ElementOfImpl<OpKind>>,
        );
        (*this).base___tuple_leaf__ =
            __tuple_leaf::<2, ArbitraryImpl<u8>>::new_copy_2(&raw const (*other).base___tuple_leaf__);
    }

    #[inline]
    pub unsafe fn construct_move_then_settle_kind(this: *mut Self, other: *mut Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImpl<ThenSettleKind>>) =
            __tuple_leaf::<0, ElementOfImpl<ThenSettleKind>>::new_move(
                other as *mut __tuple_leaf<0, ElementOfImpl<ThenSettleKind>>,
            );
        *rt::base_after::<__tuple_leaf<0, ElementOfImpl<ThenSettleKind>>, _, __tuple_leaf<1, ElementOfImpl<OpKind>>>(
            this,
        ) = __tuple_leaf::<1, ElementOfImpl<OpKind>>::new_move(rt::base_after::<
            __tuple_leaf<0, ElementOfImpl<ThenSettleKind>>,
            _,
            _,
        >(other));
        (*this).base___tuple_leaf__ =
            __tuple_leaf::<2, ArbitraryImpl<u8>>::new_move(&raw mut (*other).base___tuple_leaf__);
    }
}

impl __tuple_impl_3<ElementOfImplCorpusType, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn with_forward_args_copyable_any(
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_2: *mut CopyableAny,
        __args_3: *mut CopyableAny,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, usize>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::with_t_2::<*mut CopyableAny>(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::with_t_2::<*mut CopyableAny>(__args_3),
        }
    }

    #[inline]
    pub unsafe fn new_copy_element_of_impl_corpus_type(other: *const Self) -> Self {
        Self {
            base___tuple_leaf: (*other).base___tuple_leaf,
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_copy::<()>(&raw const (*other).base___tuple_leaf_),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::new_copy::<()>(
                &raw const (*other).base___tuple_leaf__,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*other).base___tuple_leaf,
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_move(&raw mut (*other).base___tuple_leaf_),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::new_move(&raw mut (*other).base___tuple_leaf__),
        }
    }
}

impl TupleImplSharedFlagElementOfImpl {
    #[inline]
    pub unsafe fn construct_with_forward_args_generic_kind(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut VariantOfImplGenericKind,
        __args_2: *mut ElementOfImpl<SharedFlag>,
        __args_3: *mut ElementOfImpl<Nullability>,
    ) {
        __tuple_leaf::<0, VariantOfImplGenericKind>::construct_with_t(
            this as *mut __tuple_leaf<0, VariantOfImplGenericKind>,
            __args,
        );
        __tuple_leaf::<1, ElementOfImpl<SharedFlag>>::construct_with_t_2(
            rt::base_after::<__tuple_leaf<0, VariantOfImplGenericKind>, _, _>(this),
            __args_2,
        );
        __tuple_leaf::<2, ElementOfImpl<Nullability>>::construct_with_t_2(
            &raw mut (*this).base___tuple_leaf__,
            __args_3,
        );
    }
}

impl __tuple_impl_3<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32> {
    #[inline]
    pub unsafe fn construct_with_forward_args_function_type(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut VariantOfImplFunctionType,
        __args_2: *mut ArbitraryImplBool,
        __args_3: *mut OneOfImplU32,
    ) {
        __tuple_leaf::<0, VariantOfImplFunctionType>::construct_with_t(
            this as *mut __tuple_leaf<0, VariantOfImplFunctionType>,
            __args,
        );
        *rt::base_after::<__tuple_leaf<0, VariantOfImplFunctionType>, _, __tuple_leaf<1, ArbitraryImplBool>>(this) =
            __tuple_leaf::<1, ArbitraryImplBool>::with_t_2::<*mut ArbitraryImplBool>(__args_2);
        __tuple_leaf::<2, OneOfImplU32>::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_3);
    }

    #[inline]
    pub unsafe fn construct_move_function_type(this: *mut Self, other: *mut Self) {
        __tuple_leaf::<0, VariantOfImplFunctionType>::construct_move(
            this as *mut __tuple_leaf<0, VariantOfImplFunctionType>,
            other as *mut __tuple_leaf<0, VariantOfImplFunctionType>,
        );
        *rt::base_after::<__tuple_leaf<0, VariantOfImplFunctionType>, _, __tuple_leaf<1, ArbitraryImplBool>>(this) =
            __tuple_leaf::<1, ArbitraryImplBool>::new_move(rt::base_after::<
                __tuple_leaf<0, VariantOfImplFunctionType>,
                _,
                _,
            >(other));
        __tuple_leaf::<2, OneOfImplU32>::construct_move(
            &raw mut (*this).base___tuple_leaf__,
            &raw mut (*other).base___tuple_leaf__,
        );
    }
}

impl __tuple_impl_3<ASTNode, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn construct_with_forward_args_ast_node(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ASTNode,
        __args_2: *mut CopyableAny,
        __args_3: *mut CopyableAny,
    ) {
        __tuple_leaf::<0, ASTNode>::construct_with_t(this as *mut __tuple_leaf<0, ASTNode>, __args);
        *rt::base_after::<__tuple_leaf<0, ASTNode>, _, __tuple_leaf<1, CopyableAny>>(this) =
            __tuple_leaf::<1, CopyableAny>::with_t_2::<*mut CopyableAny>(__args_2);
        (*this).base___tuple_leaf__ = __tuple_leaf::<2, CopyableAny>::with_t_2::<*mut CopyableAny>(__args_3);
    }
}

impl TupleImplI32U8 {
    #[inline]
    pub unsafe fn with___forward_args_i32(
        p1: __forward_args,
        __args: i32,
        __args_2: i32,
        __args_3: *mut vector<u8, allocator<u8>>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, i32>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, i32>::with_t(__args_2),
            base___tuple_leaf__: TupleLeafU8_2U8::with_t_2::<*mut vector<u8, allocator<u8>>>(__args_3),
        }
    }

    #[inline]
    pub unsafe fn new_copy_i32(other: *const Self) -> Self {
        Self {
            base___tuple_leaf: (*other).base___tuple_leaf,
            base___tuple_leaf_: (*other).base___tuple_leaf_,
            base___tuple_leaf__: TupleLeafU8_2U8::new_copy_u8(&raw const (*other).base___tuple_leaf__),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*other).base___tuple_leaf,
            base___tuple_leaf_: (*other).base___tuple_leaf_,
            base___tuple_leaf__: TupleLeafU8_2U8::new_move(&raw mut (*other).base___tuple_leaf__),
        }
    }
}

impl TupleImplI32OptionalUsize {
    #[inline]
    pub unsafe fn construct_with___forward_args_i32(
        this: *mut Self,
        p1: __forward_args,
        __args: optional<i32>,
        __args_2: optional<i32>,
        __args_3: *mut OptionalU8Vector,
    ) {
        *(this as *mut __tuple_leaf<0, optional<i32>>) = __tuple_leaf::<0, optional<i32>>::with_t(__args);
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, optional<i32>>::with_t(__args_2);
        __tuple_leaf::<2, OptionalU8Vector>::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_3);
    }
}

impl TupleImplF64 {
    #[inline]
    pub unsafe fn with___forward_args_f64(
        p1: __forward_args,
        __args: *mut unique_ptr<Task, default_delete<Task>>,
        __args_2: *mut f64,
        __args_3: *const SourceLocation,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafTask::with_t_2::<*mut unique_ptr<Task, default_delete<Task>>>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, f64>::with_t(*__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, *const SourceLocation>::with_t(__args_3),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base___tuple_leaf: TupleLeafTask::new_move(other as *mut TupleLeafTask),
            base___tuple_leaf_: (*other).base___tuple_leaf_,
            base___tuple_leaf__: (*other).base___tuple_leaf__,
        }
    }
}

impl TupleImplBoolElementOfImplCorpusType {
    #[inline]
    pub unsafe fn construct_with_forward_args_element_of_impl_corpus_type(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut VariantElementOfImplCorpusType,
        __args_2: *mut bool,
        __args_3: *mut variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    ) {
        __tuple_leaf::<0, VariantElementOfImplCorpusType>::construct_with_t(
            this as *mut __tuple_leaf<0, VariantElementOfImplCorpusType>,
            __args,
        );
        *rt::base_after::<__tuple_leaf<0, VariantElementOfImplCorpusType>, _, __tuple_leaf<1, bool>>(this) =
            __tuple_leaf::<1, bool>::with_t(*__args_2);
        (*this).base___tuple_leaf__ = TupleLeafElementOfImplCorpusTypeVariant2::with_t(*__args_3);
    }

    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, other: *const Self) {
        __tuple_leaf::<0, VariantElementOfImplCorpusType>::construct_copy(
            this as *mut __tuple_leaf<0, VariantElementOfImplCorpusType>,
            other as *const __tuple_leaf<0, VariantElementOfImplCorpusType>,
        );
        *rt::base_after::<__tuple_leaf<0, VariantElementOfImplCorpusType>, _, __tuple_leaf<1, bool>>(this) =
            (*other).base___tuple_leaf_;
        (*this).base___tuple_leaf__ = (*other).base___tuple_leaf__;
    }

    #[inline]
    pub unsafe fn construct_move_element_of_impl_corpus_type(this: *mut Self, other: *mut Self) {
        __tuple_leaf::<0, VariantElementOfImplCorpusType>::construct_move(
            this as *mut __tuple_leaf<0, VariantElementOfImplCorpusType>,
            other as *mut __tuple_leaf<0, VariantElementOfImplCorpusType>,
        );
        *rt::base_after::<__tuple_leaf<0, VariantElementOfImplCorpusType>, _, __tuple_leaf<1, bool>>(this) =
            (*other).base___tuple_leaf_;
        (*this).base___tuple_leaf__ = (*other).base___tuple_leaf__;
    }
}

impl TupleImplBoolParamIterator {
    #[inline]
    pub unsafe fn with_forward_args_bool_param_iterator(
        p1: __forward_args,
        __args: *mut ParamIterator<ValueType>,
        __args_2: *mut ParamIterator<bool>,
        __args_3: *mut ParamIterator<SharedFlag>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, ParamIterator<ValueType>>::with_t_5::<
                ValuesInIteratorRangeGeneratorIterator<ValueType>,
            >(__args),
            base___tuple_leaf_: __tuple_leaf::<1, ParamIterator<bool>>::with_t_5::<
                ValuesInIteratorRangeGeneratorIterator<bool, __bit_iterator<VectorBool, true>>,
            >(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, ParamIterator<SharedFlag>>::with_t_5::<
                ValuesInIteratorRangeGeneratorIterator<SharedFlag>,
            >(__args_3),
        }
    }
}

impl __tuple_impl<ArbitraryImplString, Domain<Value>> {
    #[inline]
    pub unsafe fn construct_with_forward_args_value(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut ArbitraryImplString,
        __args_2: *mut Domain<Value>,
    ) {
        __tuple_leaf::<0, ArbitraryImplString>::construct_with_t(
            this as *mut __tuple_leaf<0, ArbitraryImplString>,
            __args,
        );
        __tuple_leaf::<1, Domain<Value>>::construct_with_t_domain(
            rt::base_after::<__tuple_leaf<0, ArbitraryImplString>, _, _>(this),
            __args_2,
        );
    }

    #[inline]
    pub unsafe fn construct_move_string(this: *mut Self, other: *mut Self) {
        __tuple_leaf::<0, ArbitraryImplString>::construct_move(
            this as *mut __tuple_leaf<0, ArbitraryImplString>,
            other as *mut __tuple_leaf<0, ArbitraryImplString>,
        );
        __tuple_leaf::<1, Domain<Value>>::construct_move_tuple_leaf(
            rt::base_after::<__tuple_leaf<0, ArbitraryImplString>, _, _>(this),
            rt::base_after::<__tuple_leaf<0, ArbitraryImplString>, _, _>(other),
        );
    }
}

impl __tuple_impl<OneOfImplConstructorOfClosure, ArbitraryImplBool> {
    #[inline]
    pub unsafe fn construct_with___forward_args_bool(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut OneOfImplConstructorOfClosure,
        __args_2: *mut ArbitraryImplBool,
    ) {
        __tuple_leaf::<0, OneOfImplConstructorOfClosure>::construct_with_t(
            this as *mut __tuple_leaf<0, OneOfImplConstructorOfClosure>,
            __args,
        );
        *rt::base_after::<__tuple_leaf<0, OneOfImplConstructorOfClosure>, _, __tuple_leaf<1, ArbitraryImplBool>>(
            this,
        ) = __tuple_leaf::<1, ArbitraryImplBool>::with_t_2::<*mut ArbitraryImplBool>(__args_2);
    }
}

impl TupleImplWriteBarrierKind {
    #[inline]
    pub unsafe fn with_forward_args_machine_representation(
        p1: __forward_args,
        __args: *const ParamGenerator<MachineRepresentation>,
        __args_2: *const ValueArray<FlatTuple<WriteBarrierKind>>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, ParamGenerator<MachineRepresentation>>::with_t_2::<
                *const ParamGenerator<MachineRepresentation>,
            >(__args),
            base___tuple_leaf_: __tuple_leaf::<1, ValueArray<FlatTuple<WriteBarrierKind>>>::with_t(*__args_2),
        }
    }

    #[inline]
    pub unsafe fn new_copy_machine_representation(other: *const Self) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, ParamGenerator<MachineRepresentation>>::new_copy::<()>(
                other as *const __tuple_leaf<0, ParamGenerator<MachineRepresentation>>,
            ),
            base___tuple_leaf_: (*other).base___tuple_leaf_,
        }
    }

    #[inline]
    pub unsafe fn new_move_write_barrier_kind(other: *mut Self) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, ParamGenerator<MachineRepresentation>>::new_move_2(
                other as *mut __tuple_leaf<0, ParamGenerator<MachineRepresentation>>,
            ),
            base___tuple_leaf_: (*other).base___tuple_leaf_,
        }
    }
}

impl __tuple_impl<ParamIterator<i32>, ParamIterator<TestCaseData>> {
    #[inline]
    pub unsafe fn with___forward_args_i32(
        p1: __forward_args,
        __args: *mut ParamIterator<i32>,
        __args_2: *mut ParamIterator<TestCaseData>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, ParamIterator<i32>>::with_t_i32_param_iterator(__args),
            base___tuple_leaf_: __tuple_leaf::<1, ParamIterator<TestCaseData>>::with_t_5::<
                ValuesInIteratorRangeGeneratorIterator<TestCaseData>,
            >(__args_2),
        }
    }

    #[inline]
    pub unsafe fn new_copy_i32_param_iterator(other: *const Self) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, ParamIterator<i32>>::new_copy_2(
                other as *const __tuple_leaf<0, ParamIterator<i32>>,
            ),
            base___tuple_leaf_: __tuple_leaf::<1, ParamIterator<TestCaseData>>::new_copy::<
                ValuesInIteratorRangeGeneratorIterator<TestCaseData>,
            >(&raw const (*other).base___tuple_leaf_),
        }
    }
}

impl __tuple_impl<ParamIterator<ParameterType>, ParamIterator<i32>> {
    #[inline]
    pub unsafe fn with_forward_args_parameter_type(
        p1: __forward_args,
        __args: *mut ParamIterator<ParameterType>,
        __args_2: *mut ParamIterator<i32>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, ParamIterator<ParameterType>>::with_t_5::<
                ValuesInIteratorRangeGeneratorIterator<ParameterType>,
            >(__args),
            base___tuple_leaf_: __tuple_leaf::<1, ParamIterator<i32>>::with_t_i32_param_iterator(__args_2),
        }
    }

    #[inline]
    pub unsafe fn new_copy_parameter_type(other: *const Self) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, ParamIterator<ParameterType>>::new_copy::<
                ValuesInIteratorRangeGeneratorIterator<ParameterType>,
            >(other as *const __tuple_leaf<0, ParamIterator<ParameterType>>),
            base___tuple_leaf_: __tuple_leaf::<1, ParamIterator<i32>>::new_copy_2(
                &raw const (*other).base___tuple_leaf_,
            ),
        }
    }
}

impl __tuple_impl_6<ValueArray<FlatTuple4<MicrotaskQueueTestConfig>>, GtestMicrotaskQueueTestEvalGenerateNameClosure> {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: ValueArray<FlatTuple4<MicrotaskQueueTestConfig>>,
        __args_2: *mut GtestMicrotaskQueueTestEvalGenerateNameClosure,
    ) -> Self {
        let this = Self {
            base: __tuple_leaf::<0, ValueArray<FlatTuple4<MicrotaskQueueTestConfig>>>::with_t(__args),
            _of: std::marker::PhantomData,
        };
        _ = TupleLeafTrue::<1, GtestMicrotaskQueueTestEvalGenerateNameClosure>::new::<
            *mut GtestMicrotaskQueueTestEvalGenerateNameClosure,
        >(__args_2);
        this
    }
}

impl TupleImplSharedFlagValueArray {
    #[inline]
    pub unsafe fn with_forward_args_independent_value_type(
        p1: __forward_args,
        __args: *const ValueArray<FlatTuple11<IndependentValueType, IndependentHeapType>>,
        __args_2: ValueArray<FlatTuple<SharedFlag>>,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafIndependentValueTypeIndependentHeapType::with_t_6(__args),
            base___tuple_leaf_: __tuple_leaf::<1, ValueArray<FlatTuple<SharedFlag>>>::with_t(__args_2),
        }
    }
}

impl TupleImplUsize<*mut rt::c_void> {
    #[inline]
    pub unsafe fn with___forward_args_mutrtcvoid(p1: __forward_args, __args: *const *mut rt::c_void) -> Self {
        Self { base: __tuple_leaf::<0, *mut rt::c_void>::with_t_mutrtcvoid::<*const *mut rt::c_void>(__args) }
    }
}

impl TupleImplUsize<TupleElementOfImplCorpusTypeVariantVariant> {
    #[inline]
    pub unsafe fn with_forward_args_element_of_impl_corpus_type(
        p1: __forward_args,
        __args: *mut TupleElementOfImplCorpusTypeVariantVariant,
    ) -> Self {
        let mut this = Self { base: rt::room!(__tuple_leaf<0, TupleElementOfImplCorpusTypeVariantVariant>) };
        __tuple_leaf::<0, TupleElementOfImplCorpusTypeVariantVariant>::construct_with_t_3(
            &raw mut this as *mut __tuple_leaf<0, TupleElementOfImplCorpusTypeVariantVariant>,
            __args,
        );
        this
    }
}

impl __tuple_impl_3<*const i8, *const i8, Handle<objects::Object>> {
    #[inline]
    pub unsafe fn with___from_tuple(p1: __from_tuple, __t: *mut tuple<*const i8, *const i8, Handle<Smi>>) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, *const i8>::with_t(*get_mut_0::<*const i8, *const i8, Handle<Smi>>(
                __t,
            )),
            base___tuple_leaf_: __tuple_leaf::<1, *const i8>::with_t(*get_mut_1::<*const i8, *const i8, Handle<Smi>>(
                __t,
            )),
            base___tuple_leaf__: __tuple_leaf::<2, Handle<objects::Object>>::with_t_4::<Handle<Smi>, Smi>(
                *get_mut_2_2::<*const i8, *const i8, Handle<Smi>>(__t),
            ),
        }
    }
}

impl __tuple_impl_3<HeapType, HeapType, bool> {
    #[inline]
    pub unsafe fn with___from_tuple(p1: __from_tuple, __t: *mut tuple<IndependentHeapType, HeapType, bool>) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, HeapType>::with_t_independent_heap_type(*get_mut_0::<
                IndependentHeapType,
                HeapType,
                bool,
            >(__t)),
            base___tuple_leaf_: __tuple_leaf::<1, HeapType>::with_t(*get_mut_1::<IndependentHeapType, HeapType, bool>(
                __t,
            )),
            base___tuple_leaf__: __tuple_leaf::<2, bool>::with_t(*get_mut_2_2::<IndependentHeapType, HeapType, bool>(
                __t,
            )),
        }
    }

    #[inline]
    pub unsafe fn with_from_tuple_independent_heap_type(
        p1: __from_tuple,
        __t: *mut tuple<IndependentHeapType, IndependentHeapType, bool>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, HeapType>::with_t_independent_heap_type(*get_mut_0::<
                IndependentHeapType,
                IndependentHeapType,
                bool,
            >(__t)),
            base___tuple_leaf_: __tuple_leaf::<1, HeapType>::with_t_independent_heap_type(*get_mut_1::<
                IndependentHeapType,
                IndependentHeapType,
                bool,
            >(__t)),
            base___tuple_leaf__: __tuple_leaf::<2, bool>::with_t(*get_mut_2_2::<
                IndependentHeapType,
                IndependentHeapType,
                bool,
            >(__t)),
        }
    }
}

impl __tuple_impl<ParamGenerator<i32>, ParamGenerator<TestCaseData>> {
    #[inline]
    pub unsafe fn with_from_tuple_test_case_data(p1: __from_tuple, __t: *const TupleI32ValueArray) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, ParamGenerator<i32>>::with_t_i32_value_array(
                get_copy_test_case_data_param_generator_0(__t),
            ),
            base___tuple_leaf_: __tuple_leaf::<1, ParamGenerator<TestCaseData>>::with_t_2::<
                *const ParamGenerator<TestCaseData>,
            >(get_copy_test_case_data_param_generator_1(__t)),
        }
    }
}

impl __tuple_impl<ParamGenerator<MachineRepresentation>, ParamGenerator<TupleMachineRepresentationWriteBarrierKind>> {
    #[inline]
    pub unsafe fn with_from_tuple_machine_representation(
        p1: __from_tuple,
        __t: *const TupleMachineRepresentationParamGeneratorMachineRepresentation,
    ) -> Self {
        Self { base___tuple_leaf: __tuple_leaf::<0, ParamGenerator<MachineRepresentation>>::with_t_2::<*const ParamGenerator<MachineRepresentation>>(get_copy_machine_representation_param_generator_0(__t)), base___tuple_leaf_: __tuple_leaf::<1, ParamGenerator<TupleMachineRepresentationWriteBarrierKind>>::with_t_machine_representation(get_copy_machine_representation_param_generator_1(__t)) }
    }
}

impl __tuple_impl<ParamGenerator<MachineRepresentation>, ParamGenerator<WriteBarrierKind>> {
    #[inline]
    pub unsafe fn with_from_tuple_write_barrier_kind(
        p1: __from_tuple,
        __t: *const TupleMachineRepresentationParamGeneratorWriteBarrierKind,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, ParamGenerator<MachineRepresentation>>::with_t_2::<
                *const ParamGenerator<MachineRepresentation>,
            >(get_copy_write_barrier_kind_value_array_0(__t)),
            base___tuple_leaf_: __tuple_leaf::<1, ParamGenerator<WriteBarrierKind>>::with_t_write_barrier_kind(
                get_copy_write_barrier_kind_value_array_1(__t),
            ),
        }
    }
}

impl __tuple_impl<ParamGenerator<ValueType>, ParamGenerator<SharedFlag>> {
    #[inline]
    pub unsafe fn with_from_tuple_shared_flag(
        p1: __from_tuple,
        __t: *const TupleIndependentValueTypeSharedFlag,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, ParamGenerator<ValueType>>::with_t_independent_value_type::<
                FlatTuple11<IndependentValueType, IndependentHeapType>,
            >(get_copy_shared_flag_value_array_0(__t)),
            base___tuple_leaf_: __tuple_leaf::<1, ParamGenerator<SharedFlag>>::with_t_value_array::<SharedFlag>(
                get_copy_shared_flag_value_array_1(__t),
            ),
        }
    }
}

impl __tuple_impl<HeapType, HeapType> {
    #[inline]
    pub unsafe fn with_from_tuple_heap_type(p1: __from_tuple, __t: *mut TupleHeapTypeIndependentHeapType) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, HeapType>::with_t(*get_mut_independent_heap_type_0_heap_type(__t)),
            base___tuple_leaf_: __tuple_leaf::<1, HeapType>::with_t_independent_heap_type(
                *get_mut_independent_heap_type_1_heap_type(__t),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_from_tuple_independent_heap_type(
        p1: __from_tuple,
        __t: *mut TupleIndependentHeapTypeHeapType,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, HeapType>::with_t_independent_heap_type(*get_mut_heap_type_0(__t)),
            base___tuple_leaf_: __tuple_leaf::<1, HeapType>::with_t(*get_mut_heap_type_1(__t)),
        }
    }

    #[inline]
    pub unsafe fn with_from_tuple_independent_heap_type_2(
        p1: __from_tuple,
        __t: *mut TupleIndependentHeapTypeIndependentHeapType,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, HeapType>::with_t_independent_heap_type(
                *get_mut_independent_heap_type_0_independent_heap_type(__t),
            ),
            base___tuple_leaf_: __tuple_leaf::<1, HeapType>::with_t_independent_heap_type(
                *get_mut_independent_heap_type_1_independent_heap_type(__t),
            ),
        }
    }
}

impl TupleImplI32ArbitraryImplI32 {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, ArbitraryImpl<i32>>) =
            __tuple_leaf::<0, ArbitraryImpl<i32>>::new_copy::<()>(other as *const __tuple_leaf<0, ArbitraryImpl<i32>>);
        *rt::base_after::<__tuple_leaf<0, ArbitraryImpl<i32>>, _, __tuple_leaf<1, ArbitraryImpl<i32>>>(this) =
            __tuple_leaf::<1, ArbitraryImpl<i32>>::new_copy::<()>(
                (other as *const u8).add(size_of::<__tuple_leaf<0, ArbitraryImpl<i32>>>())
                    as *const __tuple_leaf<1, ArbitraryImpl<i32>>,
            );
        (*this).base___tuple_leaf__ =
            __tuple_leaf::<2, ArbitraryImpl<i32>>::new_copy::<()>(&raw const (*other).base___tuple_leaf__);
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ArbitraryImpl<i32>>::new_copy::<()>(&raw const (*other).base___tuple_leaf___);
    }
}

impl TupleImplUsize_2<CopyableAny, CopyableAny, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, CopyableAny>::new_copy::<()>(
                other as *const __tuple_leaf<0, CopyableAny>,
            ),
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_copy::<()>(&raw const (*other).base___tuple_leaf_),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::new_copy::<()>(
                &raw const (*other).base___tuple_leaf__,
            ),
            base___tuple_leaf___: __tuple_leaf::<3, CopyableAny>::new_copy::<()>(
                &raw const (*other).base___tuple_leaf___,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, CopyableAny>::new_move(other as *mut __tuple_leaf<0, CopyableAny>),
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_move(&raw mut (*other).base___tuple_leaf_),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::new_move(&raw mut (*other).base___tuple_leaf__),
            base___tuple_leaf___: __tuple_leaf::<3, CopyableAny>::new_move(&raw mut (*other).base___tuple_leaf___),
        }
    }
}

impl TupleImplU8SequenceContainerOfImpl {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut TupleLeafU8ElementOfImpl) =
            TupleLeafU8ElementOfImpl::new_copy_u8_element_of_impl(other as *const TupleLeafU8ElementOfImpl);
        __tuple_leaf::<1, SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl>::construct_copy(
            rt::base_after::<TupleLeafU8ElementOfImpl, _, _>(this),
            (other as *const u8).add(size_of::<TupleLeafU8ElementOfImpl>())
                as *const __tuple_leaf<1, SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl>,
        );
        __tuple_leaf::<2, SequenceContainerOfImplArbitraryBytesClosureU8>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*other).base___tuple_leaf__,
        );
        __tuple_leaf::<3, SequenceContainerOfImplU8>::construct_copy(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*other).base___tuple_leaf___,
        );
    }
}

impl TupleImplU16SequenceContainerOfImpl {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut TupleLeafU16ElementOfImpl) =
            TupleLeafU16ElementOfImpl::new_copy_u16(other as *const TupleLeafU16ElementOfImpl);
        __tuple_leaf::<1, SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl>::construct_copy(
            rt::base_after::<TupleLeafU16ElementOfImpl, _, _>(this),
            (other as *const u8).add(size_of::<TupleLeafU16ElementOfImpl>())
                as *const __tuple_leaf<1, SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl>,
        );
        __tuple_leaf::<2, SequenceContainerOfImplArbitraryBytesClosureU16>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*other).base___tuple_leaf__,
        );
        __tuple_leaf::<3, SequenceContainerOfImplU16>::construct_copy(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*other).base___tuple_leaf___,
        );
    }
}

impl TupleImplOpKindWrapperKind {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImpl<WrapperKind>>) =
            __tuple_leaf::<0, ElementOfImpl<WrapperKind>>::new_copy::<()>(
                other as *const __tuple_leaf<0, ElementOfImpl<WrapperKind>>,
            );
        *rt::base_after::<__tuple_leaf<0, ElementOfImpl<WrapperKind>>, _, __tuple_leaf<1, ElementOfImpl<OpKind>>>(
            this,
        ) = __tuple_leaf::<1, ElementOfImpl<OpKind>>::new_copy::<()>(
            (other as *const u8).add(size_of::<__tuple_leaf<0, ElementOfImpl<WrapperKind>>>())
                as *const __tuple_leaf<1, ElementOfImpl<OpKind>>,
        );
        (*this).base___tuple_leaf__ =
            __tuple_leaf::<2, ElementOfImpl<OpKind>>::new_copy::<()>(&raw const (*other).base___tuple_leaf__);
        (*this).base___tuple_leaf___ =
            __tuple_leaf::<3, ArbitraryImpl<u8>>::new_copy_2(&raw const (*other).base___tuple_leaf___);
    }
}

impl TupleImplI32ArbitraryImplUsize {
    #[inline]
    pub unsafe fn construct_copy_i32(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, ArbitraryImpl<i32>>) =
            __tuple_leaf::<0, ArbitraryImpl<i32>>::new_copy::<()>(other as *const __tuple_leaf<0, ArbitraryImpl<i32>>);
        *rt::base_after::<__tuple_leaf<0, ArbitraryImpl<i32>>, _, __tuple_leaf<1, ArbitraryImpl<i32>>>(this) =
            __tuple_leaf::<1, ArbitraryImpl<i32>>::new_copy::<()>(
                (other as *const u8).add(size_of::<__tuple_leaf<0, ArbitraryImpl<i32>>>())
                    as *const __tuple_leaf<1, ArbitraryImpl<i32>>,
            );
        __tuple_leaf::<2, SequenceContainerOfImplU8>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*other).base___tuple_leaf__,
        );
    }
}

impl TupleImplFuzzExtMulPairwiseTreeElementOfImpl {
    #[inline]
    pub unsafe fn construct_copy_fuzz_ext_mul_pairwise_tree(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImpl<FuzzExtMulPairwiseTree>>) =
            __tuple_leaf::<0, ElementOfImpl<FuzzExtMulPairwiseTree>>::new_copy_2(
                other as *const __tuple_leaf<0, ElementOfImpl<FuzzExtMulPairwiseTree>>,
            );
        *rt::base_after::<
            __tuple_leaf<0, ElementOfImpl<FuzzExtMulPairwiseTree>>,
            _,
            __tuple_leaf<1, ElementOfImpl<FuzzExtMulPairwiseTree>>,
        >(this) = __tuple_leaf::<1, ElementOfImpl<FuzzExtMulPairwiseTree>>::new_copy_2(
            (other as *const u8).add(size_of::<__tuple_leaf<0, ElementOfImpl<FuzzExtMulPairwiseTree>>>())
                as *const __tuple_leaf<1, ElementOfImpl<FuzzExtMulPairwiseTree>>,
        );
        __tuple_leaf::<2, MapImplWasmOpcode>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*other).base___tuple_leaf__,
        );
    }
}

impl __tuple_impl<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>> {
    #[inline]
    pub unsafe fn construct_copy_u8(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, ArbitraryImpl<u8>>) =
            __tuple_leaf::<0, ArbitraryImpl<u8>>::new_copy_2(other as *const __tuple_leaf<0, ArbitraryImpl<u8>>);
        *rt::base_after::<__tuple_leaf<0, ArbitraryImpl<u8>>, _, __tuple_leaf<1, ElementOfImpl<EdgeKind>>>(this) =
            __tuple_leaf::<1, ElementOfImpl<EdgeKind>>::new_copy::<()>(
                (other as *const u8).add(size_of::<__tuple_leaf<0, ArbitraryImpl<u8>>>())
                    as *const __tuple_leaf<1, ElementOfImpl<EdgeKind>>,
            );
    }
}

impl __tuple_impl<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl> {
    #[inline]
    pub unsafe fn construct_copy_flag(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, BitFlagCombinationOfImpl>) =
            __tuple_leaf::<0, BitFlagCombinationOfImpl>::new_copy::<()>(
                other as *const __tuple_leaf<0, BitFlagCombinationOfImpl>,
            );
        *rt::base_after::<__tuple_leaf<0, BitFlagCombinationOfImpl>, _, __tuple_leaf<1, BitFlagCombinationOfImpl>>(
            this,
        ) = __tuple_leaf::<1, BitFlagCombinationOfImpl>::new_copy::<()>(
            (other as *const u8).add(size_of::<__tuple_leaf<0, BitFlagCombinationOfImpl>>())
                as *const __tuple_leaf<1, BitFlagCombinationOfImpl>,
        );
    }
}

impl __tuple_impl<ElementOfImpl<i32>, ArbitraryImpl<i32>> {
    #[inline]
    pub unsafe fn construct_copy_i32(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImpl<i32>>) =
            __tuple_leaf::<0, ElementOfImpl<i32>>::new_copy_2(other as *const __tuple_leaf<0, ElementOfImpl<i32>>);
        *rt::base_after::<__tuple_leaf<0, ElementOfImpl<i32>>, _, __tuple_leaf<1, ArbitraryImpl<i32>>>(this) =
            __tuple_leaf::<1, ArbitraryImpl<i32>>::new_copy::<()>(
                (other as *const u8).add(size_of::<__tuple_leaf<0, ElementOfImpl<i32>>>())
                    as *const __tuple_leaf<1, ArbitraryImpl<i32>>,
            );
    }
}

impl __tuple_impl<ElementOfImpl<u32>, InRangeImpl<u32>> {
    #[inline]
    pub unsafe fn construct_copy_u32(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImpl<u32>>) =
            __tuple_leaf::<0, ElementOfImpl<u32>>::new_copy_2(other as *const __tuple_leaf<0, ElementOfImpl<u32>>);
        __tuple_leaf::<1, InRangeImpl<u32>>::construct_copy(
            rt::base_after::<__tuple_leaf<0, ElementOfImpl<u32>>, _, _>(this),
            (other as *const u8).add(size_of::<__tuple_leaf<0, ElementOfImpl<u32>>>())
                as *const __tuple_leaf<1, InRangeImpl<u32>>,
        );
    }
}

impl __tuple_impl<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>> {
    #[inline]
    pub unsafe fn construct_copy_driver_action_kind(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, ElementOfImpl<DriverActionKind>>) =
            __tuple_leaf::<0, ElementOfImpl<DriverActionKind>>::new_copy::<()>(
                other as *const __tuple_leaf<0, ElementOfImpl<DriverActionKind>>,
            );
        *rt::base_after::<__tuple_leaf<0, ElementOfImpl<DriverActionKind>>, _, __tuple_leaf<1, ArbitraryImpl<u8>>>(
            this,
        ) = __tuple_leaf::<1, ArbitraryImpl<u8>>::new_copy_2(
            (other as *const u8).add(size_of::<__tuple_leaf<0, ElementOfImpl<DriverActionKind>>>())
                as *const __tuple_leaf<1, ArbitraryImpl<u8>>,
        );
    }
}

impl __tuple_impl<InRangeImpl<i8>, ElementOfImpl<i8>> {
    #[inline]
    pub unsafe fn construct_copy_i8(this: *mut Self, other: *const Self) {
        __tuple_leaf::<0, InRangeImpl<i8>>::construct_copy(
            this as *mut __tuple_leaf<0, InRangeImpl<i8>>,
            other as *const __tuple_leaf<0, InRangeImpl<i8>>,
        );
        *rt::base_after::<__tuple_leaf<0, InRangeImpl<i8>>, _, __tuple_leaf<1, ElementOfImpl<i8>>>(this) =
            __tuple_leaf::<1, ElementOfImpl<i8>>::new_copy::<()>(
                (other as *const u8).add(size_of::<__tuple_leaf<0, InRangeImpl<i8>>>())
                    as *const __tuple_leaf<1, ElementOfImpl<i8>>,
            );
    }
}

impl TupleImplElementOfImplCorpusTypeTuple_2 {
    #[inline]
    pub unsafe fn construct_copy_variant(this: *mut Self, other: *const Self) {
        TupleLeafVariantList::construct_copy(this as *mut TupleLeafVariantList, other as *const TupleLeafVariantList);
        (*this).base___tuple_leaf_ = (*other).base___tuple_leaf_;
    }

    #[inline]
    pub unsafe fn construct_move_variant(this: *mut Self, other: *mut Self) {
        TupleLeafVariantList::construct_move(this as *mut TupleLeafVariantList, other as *mut TupleLeafVariantList);
        (*this).base___tuple_leaf_ = (*other).base___tuple_leaf_;
    }
}

impl TupleImplI32I32Allocator {
    #[inline]
    pub unsafe fn new_copy_i32_vector(other: *const Self) -> Self {
        Self {
            base___tuple_leaf: TupleLeafI32VectorI32::new_copy_i32(other as *const TupleLeafI32VectorI32),
            base___tuple_leaf_: (*other).base___tuple_leaf_,
        }
    }
}

impl TupleImplUsize<ElementOfImpl<ValueType>> {
    #[inline]
    pub unsafe fn new_copy_usize(other: *const Self) -> Self {
        Self {
            base: __tuple_leaf::<0, ElementOfImpl<ValueType>>::new_copy_2(
                other as *const __tuple_leaf<0, ElementOfImpl<ValueType>>,
            ),
        }
    }
}

impl
    __tuple_impl<
        ParamGenerator<MachineRepresentation>,
        CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>,
    >
{
    #[inline]
    pub unsafe fn new_move_machine_representation(other: *mut Self) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, ParamGenerator<MachineRepresentation>>::new_move_2(
                other as *mut __tuple_leaf<0, ParamGenerator<MachineRepresentation>>,
            ),
            base___tuple_leaf_: __tuple_leaf::<
                1,
                CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>,
            >::new_move(&raw mut (*other).base___tuple_leaf_),
        }
    }
}

impl TupleImplTestCaseData {
    #[inline]
    pub unsafe fn new_move_test_case_data(other: *mut Self) -> Self {
        Self {
            base___tuple_leaf: (*other).base___tuple_leaf,
            base___tuple_leaf_: __tuple_leaf::<1, ParamGenerator<TestCaseData>>::new_move_2(
                &raw mut (*other).base___tuple_leaf_,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBoolBool {
    pub __base: __tuple_impl<bool, bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI8 {
    pub __base: TupleImplUsize<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStr {
    pub __base: __tuple_impl<*const i8, i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleEmbedderStackState {
    pub __base: TupleImplUsize<EmbedderStackState>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleGCConfig {
    pub __base: TupleImplUsize<GCConfig>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleF64F64 {
    pub __base: __tuple_impl<f64, f64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleF64 {
    pub __base: TupleImplUsize<f64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleF32F32 {
    pub __base: __tuple_impl<f32, f32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleF32 {
    pub __base: TupleImplUsize<f32>,
}

impl tuple<Domain<Value>, MapImplValueVector, MapImplStringMap> {
    #[inline]
    pub unsafe fn destroy_fn_map_impl(this: *mut Self) {
        __tuple_impl_3::<Domain<Value>, MapImplValueVector, MapImplStringMap>::destroy_fn_map_impl(
            &raw mut (*this).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_with_3_u_value(
        this: *mut Self,
        __u: *mut Domain<Value>,
        __u_2: *mut MapImplValueVector,
        __u_3: *mut MapImplStringMap,
    ) {
        __tuple_impl_3::<Domain<Value>, MapImplValueVector, MapImplStringMap>::construct_with_forward_args_value(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }

    /// Copy and move constructors (including the allocator_arg_t variants)
    #[inline]
    pub unsafe fn construct_copy_value(this: *mut Self, other: *const Self) {
        __tuple_impl_3::<Domain<Value>, MapImplValueVector, MapImplStringMap>::construct_copy_value(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move_value(this: *mut Self, other: *mut Self) {
        __tuple_impl_3::<Domain<Value>, MapImplValueVector, MapImplStringMap>::construct_move_value(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleValueDomain {
    pub __base: TupleImplUsize<Domain<Value>>,
}

impl TupleValueDomain {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplUsize::<Domain<Value>>::destroy_value(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut Domain<Value>) {
        TupleImplUsize::<Domain<Value>>::construct_with_forward_args_value(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        TupleImplUsize::<Domain<Value>>::construct_copy(&raw mut (*this).__base, &raw const (*other).__base);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        TupleImplUsize::<Domain<Value>>::construct_move_value(&raw mut (*this).__base, &raw mut (*other).__base);
    }
}

impl TupleSimd128DomainDomainDomain {
    #[inline]
    pub unsafe fn destroy_simd128_domain(this: *mut Self) {
        TupleImplSimd128DomainSimd128::destroy_simd128_domain(&raw mut (*this).__base);
    }
}

impl TupleSimd128DomainDomain {
    #[inline]
    pub unsafe fn destroy_simd128(this: *mut Self) {
        TupleImplSimd128DomainUsize::destroy_simd128(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct_with_3_u_simd128(
        this: *mut Self,
        __u: *mut Domain<Simd128>,
        __u_2: *mut Domain<Simd128>,
        __u_3: *mut Domain<Simd128>,
    ) {
        TupleImplSimd128DomainUsize::construct_with_forward_args_simd128(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }

    #[inline]
    pub unsafe fn construct_copy_simd128(this: *mut Self, other: *const Self) {
        TupleImplSimd128DomainUsize::construct_copy_simd128(&raw mut (*this).__base, &raw const (*other).__base);
    }

    #[inline]
    pub unsafe fn construct_move_simd128(this: *mut Self, other: *mut Self) {
        TupleImplSimd128DomainUsize::construct_move_simd128(&raw mut (*this).__base, &raw mut (*other).__base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd128Domain {
    pub __base: __tuple_impl<Domain<Simd128>, Domain<Simd128>>,
}

impl TupleSimd128Domain {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<Domain<Simd128>, Domain<Simd128>>::destroy_simd128(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut Domain<Simd128>, __u_2: *mut Domain<Simd128>) {
        __tuple_impl::<Domain<Simd128>, Domain<Simd128>>::construct_with_forward_args_simd128(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl::<Domain<Simd128>, Domain<Simd128>>::construct_copy_2(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl::<Domain<Simd128>, Domain<Simd128>>::construct_move_simd128(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

impl TupleSimd128AggregateOfImpl {
    #[inline]
    pub unsafe fn destroy_fuzz_ext_mul_pairwise_tree(this: *mut Self) {
        TupleImplFuzzExtMulPairwiseTreeDomain::destroy_fuzz_ext_mul_pairwise_tree(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct_simd128(
        this: *mut Self,
        __u: *mut AggregateOfImplSimd128DomainSimd128Domain,
        __u_2: *mut Domain<FuzzExtMulPairwiseTree>,
        __u_3: *mut InRangeImpl<i32>,
        __u_4: *mut ArbitraryImplBool,
    ) {
        TupleImplFuzzExtMulPairwiseTreeDomain::construct(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
            __u_4,
        );
    }
}

impl TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn destroy_field_type(this: *mut Self) {
        TupleImplUsize::<AggregateOfImplConstructorOfClosure>::destroy_field_type_aggregate_of_impl(
            &raw mut (*this).__base,
        );
    }
}

impl tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes> {
    #[inline]
    pub unsafe fn destroy_struct_type(this: *mut Self) {
        __tuple_impl_3::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>::destroy_struct_type(
            &raw mut (*this).__base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleNumTypeAggregateOfImpl {
    pub __base: __tuple_impl<AggregateOfImpl_2, MapImplSharedFlag>,
}

impl TupleNumTypeAggregateOfImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<AggregateOfImpl_2, MapImplSharedFlag>::destroy_constructor_of_closure(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut AggregateOfImpl_2, __u_2: *mut MapImplSharedFlag) {
        __tuple_impl::<AggregateOfImpl_2, MapImplSharedFlag>::construct_with_forward_args_constructor_of_closure(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl::<AggregateOfImpl_2, MapImplSharedFlag>::construct_copy_num_type(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl::<AggregateOfImpl_2, MapImplSharedFlag>::construct_move_num_type(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

impl TupleAggregateOfImpl<AggregateOfImpl_2> {
    #[inline]
    pub unsafe fn destroy_num_type(this: *mut Self) {
        TupleImplUsize::<AggregateOfImpl_2>::destroy_num_type(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct_from_num_type(this: *mut Self, __u: *mut AggregateOfImpl_2) {
        TupleImplUsize::<AggregateOfImpl_2>::construct_with_forward_args_num_type(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
        );
    }

    #[inline]
    pub unsafe fn construct_copy_num_type(this: *mut Self, other: *const Self) {
        TupleImplUsize::<AggregateOfImpl_2>::construct_copy_num_type(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move_num_type(this: *mut Self, other: *mut Self) {
        TupleImplUsize::<AggregateOfImpl_2>::construct_move_num_type(&raw mut (*this).__base, &raw mut (*other).__base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleRecursionGroup {
    pub __base: __tuple_impl<AggregateOfImplSubType, AggregateOfImplSubType>,
}

impl TupleRecursionGroup {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<AggregateOfImplSubType, AggregateOfImplSubType>::destroy(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut AggregateOfImplSubType, __u_2: *mut AggregateOfImplSubType) {
        __tuple_impl::<AggregateOfImplSubType, AggregateOfImplSubType>::construct_with___forward_args(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl::<AggregateOfImplSubType, AggregateOfImplSubType>::construct_copy(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl::<AggregateOfImplSubType, AggregateOfImplSubType>::construct_move(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBoolArbitraryImpl {
    pub __base: TupleImplUsize<ArbitraryImplBool>,
}

impl TupleBoolArbitraryImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplUsize::<ArbitraryImplBool>::destroy(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(__u: *mut ArbitraryImplBool) -> Self {
        Self {
            __base: TupleImplUsize::<ArbitraryImplBool>::with___forward_args_2::<*mut ArbitraryImplBool>(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        TupleImplUsize::<ArbitraryImplBool>::construct_copy(&raw mut (*this).__base, &raw const (*other).__base);
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: TupleImplUsize::<ArbitraryImplBool>::new_move(&raw mut (*other).__base) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleF64ArbitraryImpl {
    pub __base: TupleImplUsize<ArbitraryImplF64>,
}

impl TupleF64ArbitraryImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplUsize::<ArbitraryImplF64>::destroy(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(__u: *mut ArbitraryImplF64) -> Self {
        Self {
            __base: TupleImplUsize::<ArbitraryImplF64>::with___forward_args_2::<*mut ArbitraryImplF64>(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __base: TupleImplUsize::<ArbitraryImplF64>::new_copy(&raw const (*other).__base) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: TupleImplUsize::<ArbitraryImplF64>::new_move(&raw mut (*other).__base) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringArbitraryImplValue {
    pub __base: __tuple_impl<ArbitraryImplString, Domain<Value>>,
}

impl TupleStringArbitraryImplValue {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<ArbitraryImplString, Domain<Value>>::destroy(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut ArbitraryImplString, __u_2: *mut Domain<Value>) {
        __tuple_impl::<ArbitraryImplString, Domain<Value>>::construct_with_forward_args_value(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl::<ArbitraryImplString, Domain<Value>>::construct_copy(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl::<ArbitraryImplString, Domain<Value>>::construct_move_string(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringArbitraryImplString {
    pub __base: TupleImplUsize<ArbitraryImplString>,
}

impl TupleStringArbitraryImplString {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplUsize::<ArbitraryImplString>::destroy(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut ArbitraryImplString) {
        TupleImplUsize::<ArbitraryImplString>::construct_with___forward_args(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        TupleImplUsize::<ArbitraryImplString>::construct_copy(&raw mut (*this).__base, &raw const (*other).__base);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        TupleImplUsize::<ArbitraryImplString>::construct_move(&raw mut (*this).__base, &raw mut (*other).__base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU8ArbitraryImpl {
    pub __base: __tuple_impl<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>>,
}

impl TupleU8ArbitraryImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>>::destroy(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut ArbitraryImpl<u8>, __u_2: *mut ElementOfImpl<EdgeKind>) {
        __tuple_impl::<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>>::construct_with___forward_args_2(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl::<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>>::construct_copy_u8(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl::<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>>::construct_move_2(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU32ArbitraryImpl {
    pub __base: TupleImplUsize<ArbitraryImpl<u32>>,
}

impl TupleU32ArbitraryImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplUsize::<ArbitraryImpl<u32>>::destroy(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(__u: *mut ArbitraryImpl<u32>) -> Self {
        Self {
            __base: TupleImplUsize::<ArbitraryImpl<u32>>::with___forward_args_move(__forward_args { _empty: 0 }, __u),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __base: TupleImplUsize::<ArbitraryImpl<u32>>::new_copy(&raw const (*other).__base) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: TupleImplUsize::<ArbitraryImpl<u32>>::new_move(&raw mut (*other).__base) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringMap {
    pub __base: TupleImplUsize<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>,
}

impl TupleStringMap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleImplUsize::<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>::destroy(
            &raw mut (*this).__base,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __u: *mut AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>,
    ) {
        TupleImplUsize::<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>::construct_with___forward_args(&raw mut (*this).__base, __forward_args { _empty: 0 }, __u);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        TupleImplUsize::<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>::construct_copy(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        TupleImplUsize::<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>::construct_move(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32SetAssociativeContainerOfImpl {
    pub __base: TupleImplI32Set,
}

impl TupleI32SetAssociativeContainerOfImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplI32Set::destroy(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __u: *mut AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
        __u_2: *mut AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
    ) {
        TupleImplI32Set::construct_with___forward_args(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        TupleImplI32Set::construct_copy(&raw mut (*this).__base, &raw const (*other).__base);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        TupleImplI32Set::construct_move(&raw mut (*this).__base, &raw mut (*other).__base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFlagBitFlagCombinationOfImpl {
    pub __base: __tuple_impl<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>,
}

impl TupleFlagBitFlagCombinationOfImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>::destroy(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut BitFlagCombinationOfImpl, __u_2: *mut BitFlagCombinationOfImpl) {
        __tuple_impl::<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>::construct_with___forward_args_2(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl::<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>::construct_copy_flag(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl::<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>::construct_move_2(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleCopyableAnyCopyableAny {
    pub __base: __tuple_impl<CopyableAny, CopyableAny>,
}

impl TupleCopyableAnyCopyableAny {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<CopyableAny, CopyableAny>::destroy_2(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn new(__u: *mut CopyableAny, __u_2: *mut CopyableAny) -> Self {
        Self {
            __base: __tuple_impl::<CopyableAny, CopyableAny>::with___forward_args_2::<*mut CopyableAny, *mut CopyableAny>(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __base: __tuple_impl::<CopyableAny, CopyableAny>::new_copy::<(), ()>(&raw const (*other).__base) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: __tuple_impl::<CopyableAny, CopyableAny>::new_move(&raw mut (*other).__base) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleCopyableAny {
    pub __base: TupleImplUsize<CopyableAny>,
}

impl TupleCopyableAny {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplUsize::<CopyableAny>::destroy(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(__u: *mut CopyableAny) -> Self {
        Self {
            __base: TupleImplUsize::<CopyableAny>::with___forward_args_2::<*mut CopyableAny>(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __base: TupleImplUsize::<CopyableAny>::new_copy(&raw const (*other).__base) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: TupleImplUsize::<CopyableAny>::new_move(&raw mut (*other).__base) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleValueTypeElementOfImpl {
    pub __base: TupleImplUsize<ElementOfImpl<ValueType>>,
}

impl TupleValueTypeElementOfImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleImplUsize::<ElementOfImpl<ValueType>>::destroy(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn new(__u: *mut ElementOfImpl<ValueType>) -> Self {
        Self {
            __base: TupleImplUsize::<ElementOfImpl<ValueType>>::with___forward_args_move(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __base: TupleImplUsize::<ElementOfImpl<ValueType>>::new_copy_usize(&raw const (*other).__base) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: TupleImplUsize::<ElementOfImpl<ValueType>>::new_move(&raw mut (*other).__base) }
    }
}

impl TupleWasmOpcodeElementOfImplWasmOpcode {
    #[inline]
    pub unsafe fn destroy_float32(this: *mut Self) { TupleImplFloat32::destroy_float32(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn construct_with_3_u_wasm_opcode(
        this: *mut Self,
        __u: *mut ElementOfImplWasmOpcode,
        __u_2: *mut Domain<Float32>,
        __u_3: *mut Domain<Float32>,
    ) {
        TupleImplFloat32::construct_with_forward_args_wasm_opcode(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleWasmOpcodeElementOfImplFloat32 {
    pub __base: __tuple_impl<ElementOfImplWasmOpcode, Domain<Float32>>,
}

impl TupleWasmOpcodeElementOfImplFloat32 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<ElementOfImplWasmOpcode, Domain<Float32>>::destroy_float32(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut ElementOfImplWasmOpcode, __u_2: *mut Domain<Float32>) {
        __tuple_impl::<ElementOfImplWasmOpcode, Domain<Float32>>::construct_with_forward_args_float32(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl::<ElementOfImplWasmOpcode, Domain<Float32>>::construct_copy_3(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl::<ElementOfImplWasmOpcode, Domain<Float32>>::construct_move_wasm_opcode(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

impl TupleWasmOpcodeElementOfImplBool {
    #[inline]
    pub unsafe fn destroy_simd128_array(this: *mut Self) {
        TupleImplSimd128AggregateOfImpl::destroy_simd128_array(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct_wasm_opcode(
        this: *mut Self,
        __u: *mut ElementOfImplWasmOpcode,
        __u_2: *mut AggregateOfImplSimd128DomainSimd128,
        __u_3: *mut InRangeImpl<i32>,
        __u_4: *mut ArbitraryImplBool,
    ) {
        TupleImplSimd128AggregateOfImpl::construct(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
            __u_4,
        );
    }
}

impl TupleWasmOpcodeElementOfImplFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_wasm_opcode_element_of_impl(this: *mut Self) {
        TupleImplWasmOpcodeElementOfImplFuzzBinopOp::destroy_wasm_opcode_element_of_impl(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct_copy_wasm_opcode(this: *mut Self, other: *const Self) {
        TupleImplWasmOpcodeElementOfImplFuzzBinopOp::construct_copy(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }
}

impl TupleWasmOpcodeElementOfImplSimd128 {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        TupleImplWasmOpcodeElementOfImplSimd128::destroy(&raw mut (*this).__base);
    }
}

impl TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        TupleImplWasmOpcodeElementOfImplWasmOpcode::destroy_usize(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct_with_9_u(
        this: *mut Self,
        __u: *mut ElementOfImplWasmOpcode,
        __u_2: *mut ElementOfImplWasmOpcode,
        __u_3: *mut ElementOfImplWasmOpcode,
        __u_4: *mut ElementOfImplWasmOpcode,
        __u_5: *mut AggregateOfImplSimd128,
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
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        TupleImplWasmOpcodeElementOfImplWasmOpcode::construct_copy(&raw mut (*this).__base, &raw const (*other).__base);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        TupleImplWasmOpcodeElementOfImplWasmOpcode::construct_move(&raw mut (*this).__base, &raw mut (*other).__base);
    }
}

impl tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl_10::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>::destroy(
            &raw mut (*this).__base,
        );
    }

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
        __tuple_impl_10::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>::construct(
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
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl_10::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>::construct_copy(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl_10::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>::construct_move(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleElementOfImplCorpusTypeCopyableAny {
    pub __base: __tuple_impl<ElementOfImplCorpusType, CopyableAny>,
}

impl TupleElementOfImplCorpusTypeCopyableAny {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<ElementOfImplCorpusType, CopyableAny>::destroy_5(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn new(__u: ElementOfImplCorpusType, __u_2: *mut CopyableAny) -> Self {
        Self {
            __base: __tuple_impl::<ElementOfImplCorpusType, CopyableAny>::with___forward_args_4::<*mut CopyableAny>(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __base: __tuple_impl::<ElementOfImplCorpusType, CopyableAny>::new_copy_2(&raw const (*other).__base) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: __tuple_impl::<ElementOfImplCorpusType, CopyableAny>::new_move_3(&raw mut (*other).__base) }
    }
}

impl TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_copyable_any_tuple(this: *mut Self) {
        TupleImplCopyableAnyTupleCopyableAny::destroy_copyable_any_tuple(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn with_4_u_copyable_any_tuple(
        __u: ElementOfImplCorpusType,
        __u_2: *mut tuple<CopyableAny, CopyableAny, CopyableAny>,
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleElementOfImplCorpusTypeU8 {
    pub __base: __tuple_impl<ElementOfImplCorpusType, u8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI8InRangeImpl {
    pub __base: __tuple_impl<InRangeImpl<i8>, ElementOfImpl<i8>>,
}

impl TupleI8InRangeImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<InRangeImpl<i8>, ElementOfImpl<i8>>::destroy(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut InRangeImpl<i8>, __u_2: *mut ElementOfImpl<i8>) {
        __tuple_impl::<InRangeImpl<i8>, ElementOfImpl<i8>>::construct_with_forward_args_element_of_impl(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl::<InRangeImpl<i8>, ElementOfImpl<i8>>::construct_copy_i8(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl::<InRangeImpl<i8>, ElementOfImpl<i8>>::construct_move_3(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

impl tuple_16<InRangeImpl<u8>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __tuple_impl_9::<InRangeImpl<u8>>::destroy(&raw mut (*this).__base); }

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
        __tuple_impl_9::<InRangeImpl<u8>>::construct(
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
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl_9::<InRangeImpl<u8>>::construct_copy(&raw mut (*this).__base, &raw const (*other).__base);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl_9::<InRangeImpl<u8>>::construct_move(&raw mut (*this).__base, &raw mut (*other).__base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleConstructorOfClosure {
    pub __base: __tuple_impl<MapImplNumTypeVariant, MapImplNumType>,
}

impl TupleConstructorOfClosure {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<MapImplNumTypeVariant, MapImplNumType>::destroy(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut MapImplNumTypeVariant, __u_2: *mut MapImplNumType) {
        __tuple_impl::<MapImplNumTypeVariant, MapImplNumType>::construct_with___forward_args(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl::<MapImplNumTypeVariant, MapImplNumType>::construct_copy(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl::<MapImplNumTypeVariant, MapImplNumType>::construct_move(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFnMapImpl {
    pub __base: TupleImplUsize<MapImplValue>,
}

impl TupleFnMapImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleImplUsize::<MapImplValue>::destroy_fn_map_impl(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut MapImplValue) {
        TupleImplUsize::<MapImplValue>::construct_with___forward_args_fn(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        TupleImplUsize::<MapImplValue>::construct_copy_fn(&raw mut (*this).__base, &raw const (*other).__base);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        TupleImplUsize::<MapImplValue>::construct_move_fn(&raw mut (*this).__base, &raw mut (*other).__base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleConstructorOfClosureOneOfImpl {
    pub __base: __tuple_impl<OneOfImplConstructorOfClosure, ArbitraryImplBool>,
}

impl TupleConstructorOfClosureOneOfImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<OneOfImplConstructorOfClosure, ArbitraryImplBool>::destroy(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut OneOfImplConstructorOfClosure, __u_2: *mut ArbitraryImplBool) {
        __tuple_impl::<OneOfImplConstructorOfClosure, ArbitraryImplBool>::construct_with___forward_args_bool(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl::<OneOfImplConstructorOfClosure, ArbitraryImplBool>::construct_copy(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl::<OneOfImplConstructorOfClosure, ArbitraryImplBool>::construct_move_3(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32VectorSequenceContainerOfImpl {
    pub __base: __tuple_impl<SequenceContainerOfImplI32, InRangeImpl<i32>>,
}

impl TupleI32VectorSequenceContainerOfImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<SequenceContainerOfImplI32, InRangeImpl<i32>>::destroy(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut SequenceContainerOfImplI32, __u_2: *mut InRangeImpl<i32>) {
        __tuple_impl::<SequenceContainerOfImplI32, InRangeImpl<i32>>::construct_with___forward_args(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl::<SequenceContainerOfImplI32, InRangeImpl<i32>>::construct_copy(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl::<SequenceContainerOfImplI32, InRangeImpl<i32>>::construct_move(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

impl TupleEdgeSpecSequenceContainerOfImpl {
    #[inline]
    pub unsafe fn destroy_edge_spec(this: *mut Self) {
        TupleImplDefaultExportKindElementOfImpl::destroy(&raw mut (*this).__base);
    }
}

impl
    tuple<
        SequenceContainerOfImplSourceModuleSpec,
        SequenceContainerOfImplSyntheticModuleKind,
        SequenceContainerOfImplDriverActionSpec,
    >
{
    #[inline]
    pub unsafe fn destroy_synthetic_module_kind(this: *mut Self) {
        __tuple_impl_3::<
            SequenceContainerOfImplSourceModuleSpec,
            SequenceContainerOfImplSyntheticModuleKind,
            SequenceContainerOfImplDriverActionSpec,
        >::destroy_synthetic_module_kind(&raw mut (*this).__base);
    }
}

impl TupleVector<SequenceContainerOfImplFieldType> {
    #[inline]
    pub unsafe fn destroy_field_type(this: *mut Self) {
        TupleImplUsize::<SequenceContainerOfImplFieldType>::destroy_field_type_vector(&raw mut (*this).__base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSubTypeSequenceContainerOfImpl {
    pub __base: __tuple_impl<SequenceContainerOfImplConstructorOfClosureSubType, ElementOfImpl<bool, VectorBool>>,
}

impl TupleSubTypeSequenceContainerOfImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<SequenceContainerOfImplConstructorOfClosureSubType, ElementOfImpl<bool, VectorBool>>::destroy_bool(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __u: *mut SequenceContainerOfImplConstructorOfClosureSubType,
        __u_2: *mut ElementOfImpl<bool, VectorBool>,
    ) {
        __tuple_impl::<SequenceContainerOfImplConstructorOfClosureSubType, ElementOfImpl<bool, VectorBool>>::construct_with_forward_args_element_of_impl(&raw mut (*this).__base, __forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl::<SequenceContainerOfImplConstructorOfClosureSubType, ElementOfImpl<bool, VectorBool>>::construct_copy(&raw mut (*this).__base, &raw const (*other).__base);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl::<SequenceContainerOfImplConstructorOfClosureSubType, ElementOfImpl<bool, VectorBool>>::construct_move_3(&raw mut (*this).__base, &raw mut (*other).__base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleNumTypeVariant {
    pub __base: TupleImplUsize<VariantOfImplNumType>,
}

impl TupleNumTypeVariant {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplUsize::<VariantOfImplNumType>::destroy(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut VariantOfImplNumType) {
        TupleImplUsize::<VariantOfImplNumType>::construct_with___forward_args(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        TupleImplUsize::<VariantOfImplNumType>::construct_copy(&raw mut (*this).__base, &raw const (*other).__base);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        TupleImplUsize::<VariantOfImplNumType>::construct_move(&raw mut (*this).__base, &raw mut (*other).__base);
    }
}

impl TupleI32TestCaseData {
    // What `std::get` gives of each of them.
    #[inline(always)]
    pub unsafe fn parts(self) -> (i32, TestCaseData) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    /// tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new(__t: i32, __t_2: *const TestCaseData) -> Self {
        Self {
            __base: __tuple_impl::<i32, TestCaseData>::with___forward_args_3(__forward_args { _empty: 0 }, __t, __t_2),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32TestCaseData {
    pub __base: __tuple_impl<i32, TestCaseData>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI64 {
    pub __base: __tuple_impl<i64, i64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIsize {
    pub __base: __tuple_impl<isize, isize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI16I16 {
    pub __base: __tuple_impl<i16, i16>,
}

impl TupleU8ListTupleU8 {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        TupleImplElementOfImplCorpusTypeListU8::destroy_element_of_impl_corpus_type(&raw mut (*this).__base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleVariant {
    pub __base: TupleImplElementOfImplCorpusTypeTuple_2,
}

impl TupleVariant {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleImplElementOfImplCorpusTypeTuple_2::destroy_4(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __u: *mut list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
        __u_2: *mut ElementOfImplCorpusType,
    ) {
        TupleImplElementOfImplCorpusTypeTuple_2::construct_with___forward_args_4(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        TupleImplElementOfImplCorpusTypeTuple_2::construct_copy_variant(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        TupleImplElementOfImplCorpusTypeTuple_2::construct_move_variant(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

impl
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>
{
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        TupleImplUsize::<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >::destroy_element_of_impl_corpus_type(&raw mut (*this).__base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny {
    pub __base: __tuple_impl<optional<usize>, OptionalCopyableAny>,
}

impl TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<optional<usize>, OptionalCopyableAny>::destroy_5(&raw mut (*this).__base);
    }

    // [tuple.cnstr]

    /// tuple() constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new() -> Self { Self { __base: __tuple_impl::<optional<usize>, OptionalCopyableAny>::new() } }
}

impl TupleElementOfImplCorpusTypeOptionalOptionalBool {
    #[inline]
    pub unsafe fn destroy_copyable_any_tuple_optional(this: *mut Self) {
        TupleImplCopyableAnyTupleOptional::destroy_copyable_any_tuple_optional(&raw mut (*this).__base);
    }
}

impl tuple<OptionalU8ListTuple, OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeListU8> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_optional(this: *mut Self) {
        __tuple_impl_3::<OptionalU8ListTuple, OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeListU8>::destroy_element_of_impl_corpus_type_optional(&raw mut (*this).__base);
    }
}

impl TupleOptional<OptionalElementOfImplCorpusTypeVariantList> {
    #[inline]
    pub unsafe fn destroy_tuple(this: *mut Self) {
        TupleImplUsize::<OptionalElementOfImplCorpusTypeVariantList>::destroy_tuple(&raw mut (*this).__base);
    }
}

impl TupleCopyableAnyOptional {
    #[inline]
    pub unsafe fn destroy_copyable_any_optional(this: *mut Self) {
        TupleImplCopyableAnyOptional::destroy_copyable_any_optional(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn new_copyable_any() -> Self { Self { __base: TupleImplCopyableAnyOptional::new_usize() } }
}

impl TupleOptional<OptionalU8TupleList> {
    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        TupleImplUsize::<OptionalU8TupleList>::destroy_u8_optional(&raw mut (*this).__base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32Set {
    pub __base: __tuple_impl<SetI32Allocator, SetI32Allocator>,
}

impl TupleI32Set {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<SetI32Allocator, SetI32Allocator>::destroy_2(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut SetI32Allocator, __u_2: *mut SetI32Allocator) {
        __tuple_impl::<SetI32Allocator, SetI32Allocator>::construct_with___forward_args_3(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        __tuple_impl::<SetI32Allocator, SetI32Allocator>::construct_move_4(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringBasicStringCopyableAny {
    pub __base: __tuple_impl<string, CopyableAny>,
}

impl TupleStringBasicStringCopyableAny {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __tuple_impl::<string, CopyableAny>::destroy_2(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(__u: *mut string, __u_2: *mut CopyableAny) -> Self {
        Self {
            __base: __tuple_impl::<string, CopyableAny>::with___forward_args_2::<*mut string, *mut CopyableAny>(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __base: __tuple_impl::<string, CopyableAny>::new_copy::<(), ()>(&raw const (*other).__base) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: __tuple_impl::<string, CopyableAny>::new_move(&raw mut (*other).__base) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringBasicStringString {
    pub __base: __tuple_impl<string, string>,
}

impl TupleStringBasicStringString {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __tuple_impl::<string, string>::destroy_2(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(__u: *mut string, __u_2: *mut string) -> Self {
        Self {
            __base: __tuple_impl::<string, string>::with___forward_args_2::<*mut string, *mut string>(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __base: __tuple_impl::<string, string>::new_copy::<(), ()>(&raw const (*other).__base) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: __tuple_impl::<string, string>::new_move(&raw mut (*other).__base) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringBasicStringI8 {
    pub __base: TupleImplUsize<string>,
}

impl TupleStringBasicStringI8 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplUsize::<string>::destroy(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn from_copy(__t: *const string) -> Self {
        Self {
            __base: TupleImplUsize::<string>::with___forward_args_2::<*const string>(__forward_args { _empty: 0 }, __t),
        }
    }

    #[inline]
    pub unsafe fn new(__u: *mut string) -> Self {
        Self {
            __base: TupleImplUsize::<string>::with___forward_args_2::<*mut string>(__forward_args { _empty: 0 }, __u),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __base: TupleImplUsize::<string>::new_copy(&raw const (*other).__base) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: TupleImplUsize::<string>::new_move(&raw mut (*other).__base) }
    }
}

impl TupleCopyableAnyTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        TupleImplCopyableAnyCopyableAny::destroy_copyable_any(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn with_4_u_copyable_any(
        __u: *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
        __u_2: *mut CopyableAny,
        __u_3: *mut i32,
        __u_4: *mut bool,
    ) -> Self {
        Self {
            __base: TupleImplCopyableAnyCopyableAny::with_forward_args_copyable_any(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
                __u_4,
            ),
        }
    }
}

impl TupleTuple<TupleCopyableAny> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplUsize::<TupleCopyableAny>::destroy(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(__u: *mut TupleCopyableAny) -> Self {
        Self {
            __base: TupleImplUsize::<TupleCopyableAny>::with___forward_args_2::<*mut TupleCopyableAny>(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __base: TupleImplUsize::<TupleCopyableAny>::new_copy(&raw const (*other).__base) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: TupleImplUsize::<TupleCopyableAny>::new_move(&raw mut (*other).__base) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU8Tuple {
    pub __base: TupleImplUsize<TupleU8ListTupleU8>,
}

impl TupleU8Tuple {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleImplUsize::<TupleU8ListTupleU8>::destroy_u8(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut TupleU8ListTupleU8) {
        TupleImplUsize::<TupleU8ListTupleU8>::construct_with___forward_args(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        TupleImplUsize::<TupleU8ListTupleU8>::construct_copy(&raw mut (*this).__base, &raw const (*other).__base);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        TupleImplUsize::<TupleU8ListTupleU8>::construct_move(&raw mut (*this).__base, &raw mut (*other).__base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleElementOfImplCorpusTypeTuple {
    pub __base: TupleImplUsize<TupleElementOfImplCorpusTypeVariantVariant>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleThreadStructTestBodyClosure {
    pub __base: TupleImplTestBodyClosure,
}

impl TupleThreadStructTestBodyClosure {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplTestBodyClosure::destroy_3(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(
        __u: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        __u_2: *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4,
    ) -> Self {
        Self {
            __base: TupleImplTestBodyClosure::with___forward_args_thread_struct(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleThreadStructTestBodyClosure_2 {
    pub __base: TupleImplTestBodyClosure_2,
}

impl TupleThreadStructTestBodyClosure_2 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplTestBodyClosure_2::destroy_3(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(
        __u: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        __u_2: *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2,
    ) -> Self {
        Self {
            __base: TupleImplTestBodyClosure_2::with___forward_args_thread_struct(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleThreadStructTestBodyClosure_3 {
    pub __base: TupleImplTestBodyClosure_3,
}

impl TupleThreadStructTestBodyClosure_3 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplTestBodyClosure_3::destroy_3(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(
        __u: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        __u_2: *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3,
    ) -> Self {
        Self {
            __base: TupleImplTestBodyClosure_3::with___forward_args_thread_struct(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleThreadStructTestBodyClosure_4 {
    pub __base: TupleImplTestBodyClosure_4,
}

impl TupleThreadStructTestBodyClosure_4 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplTestBodyClosure_4::destroy_3(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(
        __u: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        __u_2: *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5,
    ) -> Self {
        Self {
            __base: TupleImplTestBodyClosure_4::with___forward_args_thread_struct(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleThreadStructTestBodyClosure_5 {
    pub __base: TupleImplTestBodyClosure_5,
}

impl TupleThreadStructTestBodyClosure_5 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplTestBodyClosure_5::destroy_3(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(
        __u: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        __u_2: *mut ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure,
    ) -> Self {
        Self {
            __base: TupleImplTestBodyClosure_5::with___forward_args_thread_struct(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleThreadStructTestBodyClosure_6 {
    pub __base: TupleImplTestBodyClosure_6,
}

impl TupleThreadStructTestBodyClosure_6 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplTestBodyClosure_6::destroy_3(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(
        __u: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        __u_2: *mut ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2,
    ) -> Self {
        Self {
            __base: TupleImplTestBodyClosure_6::with___forward_args_thread_struct(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleThreadStructMemberBindFrontT {
    pub __base: TupleImplMemberBindFrontT,
}

impl TupleThreadStructMemberBindFrontT {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplMemberBindFrontT::destroy_3(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(
        __u: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        __u_2: *mut __bind_front_t<*mut RuntimeWatchdog, TupleMemberPtr<*mut RuntimeWatchdog>>,
    ) -> Self {
        Self {
            __base: TupleImplMemberBindFrontT::with___forward_args_thread_struct(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl TupleThreadStructMember {
    #[inline]
    pub unsafe fn destroy_member(this: *mut Self) { TupleImplMember::destroy_member(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn with_3_u_member(
        __u: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        __u_2: *mut rt::MemberFn,
        __u_3: *mut *mut __async_assoc_state,
    ) -> Self {
        Self { __base: TupleImplMember::with___forward_args_member(__forward_args { _empty: 0 }, __u, __u_2, __u_3) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleElementOfImplCorpusTypeVariant {
    pub __base: TupleImplUsize<variant_3<8, CopyAssignmentElementOfImplCorpusType>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleElementOfImplCorpusTypeVariantVariant {
    pub __base: __tuple_impl<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32VectorI32 {
    pub __base: TupleImplI32I32Allocator,
}

impl TupleI32VectorI32 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplI32I32Allocator::destroy_4(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(__u: *mut vector<i32, allocator<i32>>, __u_2: *mut i32) -> Self {
        Self {
            __base: TupleImplI32I32Allocator::with___forward_args_move::<*mut vector<i32, allocator<i32>>>(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __base: TupleImplI32I32Allocator::new_copy_i32_vector(&raw const (*other).__base) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: TupleImplI32I32Allocator::new_move_2(&raw mut (*other).__base) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleModule {
    pub __base: TupleImplUsize<vector<Module, allocator<Module>>>,
}

impl TupleModule {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleImplUsize::<vector<Module, allocator<Module>>>::destroy_module(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn new(__u: *mut vector<Module, allocator<Module>>) -> Self {
        Self {
            __base: TupleImplUsize::<vector<Module, allocator<Module>>>::with___forward_args_2::<
                *mut vector<Module, allocator<Module>>,
            >(__forward_args { _empty: 0 }, __u),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: TupleImplUsize::<vector<Module, allocator<Module>>>::new_move(&raw mut (*other).__base) }
    }
}

impl TupleTaskMatcherF64 {
    #[inline]
    pub unsafe fn destroy_f64(this: *mut Self) { TupleImplF64Matcher::destroy_f64(&raw mut (*this).__base); }
}

impl TupleNodeMatcherU32 {
    #[inline]
    pub unsafe fn destroy_node(this: *mut Self) { TupleImplNodeMatcherU32::destroy_node(&raw mut (*this).__base); }
}

impl TupleNodeMatcherNode {
    #[inline]
    pub unsafe fn destroy_node(this: *mut Self) { TupleImplNodeMatcherNode::destroy_node(&raw mut (*this).__base); }
}

impl TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>> {
    #[inline]
    pub unsafe fn destroy_node(this: *mut Self) {
        __tuple_impl::<Matcher<*mut Node>, Matcher<*mut Node>>::destroy_node(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn new(__t: *const Matcher<*mut Node>, __t_2: *const Matcher<*mut Node>) -> Self {
        Self {
            __base: __tuple_impl::<Matcher<*mut Node>, Matcher<*mut Node>>::with___forward_args_2::<
                *const Matcher<*mut Node>,
                *const Matcher<*mut Node>,
            >(__forward_args { _empty: 0 }, __t, __t_2),
        }
    }
}

impl TupleMatcher<Matcher<*mut Node>> {
    #[inline]
    pub unsafe fn destroy_node(this: *mut Self) {
        TupleImplUsize::<Matcher<*mut Node>>::destroy_node(&raw mut (*this).__base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringHasSubstrMatcher {
    pub __base: __tuple_impl<PolymorphicMatcher<HasSubstrMatcher>, PolymorphicMatcher<HasSubstrMatcher>>,
}

impl TupleStringHasSubstrMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<PolymorphicMatcher<HasSubstrMatcher>, PolymorphicMatcher<HasSubstrMatcher>>::destroy_2(
            &raw mut (*this).__base,
        );
    }

    #[inline]
    pub unsafe fn new(
        __t: *const PolymorphicMatcher<HasSubstrMatcher>,
        __t_2: *const PolymorphicMatcher<HasSubstrMatcher>,
    ) -> Self {
        Self { __base: __tuple_impl::<PolymorphicMatcher<HasSubstrMatcher>, PolymorphicMatcher<HasSubstrMatcher>>::with___forward_args_2::<*const PolymorphicMatcher<HasSubstrMatcher>, *const PolymorphicMatcher<HasSubstrMatcher>>(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBoolParamGenerator {
    pub __base: __tuple_impl<CartesianProductHolderBool, Option<unsafe fn(*mut string, TestParamInfo<TupleBoolBool>)>>,
}

impl TupleBoolParamGenerator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<CartesianProductHolderBool, Option<unsafe fn(*mut string, TestParamInfo<TupleBoolBool>)>>::destroy_4(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn new(
        __u: *mut CartesianProductHolderBool,
        __u_2: Option<unsafe fn(*mut string, TestParamInfo<TupleBoolBool>)>,
    ) -> Self {
        Self {
            __base: __tuple_impl::<
                CartesianProductHolderBool,
                Option<unsafe fn(*mut string, TestParamInfo<TupleBoolBool>)>,
            >::with___forward_args_move_2(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleTryAbortResultEqMatcher {
    pub __base: __tuple_impl<EqMatcher<TryAbortResult>, EqMatcher<TryAbortResult>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleMachineRepresentationParamGeneratorMachineRepresentation {
    pub __base: __tuple_impl<
        ParamGenerator<MachineRepresentation>,
        CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>,
    >,
}

impl TupleMachineRepresentationParamGeneratorMachineRepresentation {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<
            ParamGenerator<MachineRepresentation>,
            CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>,
        >::destroy_2(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn new(
        __t: *const ParamGenerator<MachineRepresentation>,
        __t_2: *const CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>,
    ) -> Self {
        Self {
            __base: __tuple_impl::<
                ParamGenerator<MachineRepresentation>,
                CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>,
            >::with___forward_args_2::<
                *const ParamGenerator<MachineRepresentation>,
                *const CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>,
            >(__forward_args { _empty: 0 }, __t, __t_2),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            __base: __tuple_impl::<
                ParamGenerator<MachineRepresentation>,
                CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>,
            >::new_move_machine_representation(&raw mut (*other).__base),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleMachineRepresentationParamGeneratorWriteBarrierKind {
    pub __base: TupleImplWriteBarrierKind,
}

impl TupleMachineRepresentationParamGeneratorWriteBarrierKind {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplWriteBarrierKind::destroy_4(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(
        __t: *const ParamGenerator<MachineRepresentation>,
        __t_2: *const ValueArray<FlatTuple<WriteBarrierKind>>,
    ) -> Self {
        Self {
            __base: TupleImplWriteBarrierKind::with_forward_args_machine_representation(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __base: TupleImplWriteBarrierKind::new_copy_machine_representation(&raw const (*other).__base) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: TupleImplWriteBarrierKind::new_move_write_barrier_kind(&raw mut (*other).__base) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32ValueArray {
    pub __base: TupleImplTestCaseData,
}

impl TupleI32ValueArray {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplTestCaseData::destroy_5(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(__t: ValueArray<FlatTuple3<i32>>, __t_2: *const ParamGenerator<TestCaseData>) -> Self {
        Self {
            __base: TupleImplTestCaseData::with___forward_args_4::<*const ParamGenerator<TestCaseData>>(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: TupleImplTestCaseData::new_move_test_case_data(&raw mut (*other).__base) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFlagAndName {
    pub __base: TupleImplFnFlagAndName,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleMicrotaskQueueTestConfig {
    pub __base: __tuple_impl_6<
        ValueArray<FlatTuple4<MicrotaskQueueTestConfig>>,
        GtestMicrotaskQueueTestEvalGenerateNameClosure,
    >,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIndependentValueTypeSharedFlag {
    pub __base: TupleImplSharedFlagValueArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU8ElementOfImplCorpusType {
    pub __base: __tuple_impl<u8, ElementOfImplCorpusType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU8U8 {
    pub __base: __tuple_impl<u8, u8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU64 {
    pub __base: __tuple_impl<u64, u64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleUsizeUsize {
    pub __base: __tuple_impl<usize, usize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleModuleGraphSpec {
    pub __base: TupleImplUsize<ModuleGraphSpec>,
}

impl TupleModuleGraphSpec {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplUsize::<ModuleGraphSpec>::destroy(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(__u: *mut ModuleGraphSpec) -> Self {
        Self { __base: TupleImplUsize::<ModuleGraphSpec>::with___forward_args_move(__forward_args { _empty: 0 }, __u) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: TupleImplUsize::<ModuleGraphSpec>::new_move(&raw mut (*other).__base) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIsolateU32 {
    pub __base: __tuple_impl<*mut Isolate, u32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFnFunctionRef {
    pub __base: TupleImplUsize<FunctionRef<unsafe fn(usize) -> bool>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU32FormattedStringPartU32 {
    pub __base: TupleImplI8U32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleMachineRepresentationMachineRepresentation {
    pub __base: __tuple_impl<MachineRepresentation, TupleMachineRepresentationWriteBarrierKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleMachineRepresentationMachineType {
    pub __base: __tuple_impl<MachineRepresentation, MachineType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleMachineRepresentationWriteBarrierKind {
    pub __base: __tuple_impl<MachineRepresentation, WriteBarrierKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleParameterType {
    pub __base: __tuple_impl<ParameterType, i32>,
}

impl TupleHeapTypeHeapType {
    #[inline(always)]
    pub unsafe fn parts(self) -> (HeapType, HeapType) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[inline]
    pub unsafe fn with_u(__u: HeapType, __u_2: HeapType) -> Self {
        Self {
            __base: __tuple_impl::<HeapType, HeapType>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleHeapTypeHeapType {
    pub __base: __tuple_impl<HeapType, HeapType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleHeapTypeIndependentHeapType {
    pub __base: __tuple_impl<HeapType, IndependentHeapType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIndependentHeapTypeHeapType {
    pub __base: __tuple_impl<IndependentHeapType, HeapType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIndependentHeapTypeIndependentHeapType {
    pub __base: __tuple_impl<IndependentHeapType, IndependentHeapType>,
}

impl TupleValueTypeSharedFlagSharedFlagTag {
    #[inline(always)]
    pub unsafe fn parts(self) -> (ValueType, SharedFlag) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[inline]
    pub unsafe fn new(__t: ValueType, __t_2: SharedFlag) -> Self {
        Self {
            __base: __tuple_impl::<ValueType, SharedFlag>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleValueTypeSharedFlagSharedFlagTag {
    pub __base: __tuple_impl<ValueType, SharedFlag>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleWasmOpcode {
    pub __base: __tuple_impl<WasmOpcode, Float32>,
}

impl TupleWasmOpcodeFuzzBinopOpFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        TupleImplWasmOpcodeFuzzBinopOp::destroy_wasm_opcode(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn with_4_u_wasm_opcode(
        __u: WasmOpcode,
        __u_2: WasmOpcode,
        __u_3: Simd128,
        __u_4: *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    ) -> Self {
        Self {
            __base: TupleImplWasmOpcodeFuzzBinopOp::with_forward_args_wasm_opcode(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
                __u_4,
            ),
        }
    }
}

impl TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeOptional::construct(&raw mut (*this).__base);
    }
}

impl TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TupleImplElementOfImplCorpusTypeOptionalCopyableAnyTuple::construct(&raw mut (*this).__base);
    }
}

impl TupleU8Optional {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __base: TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeTuple::new() }
    }
}

impl TupleElementOfImplCorpusTypeOptionalTuple {
    #[inline]
    pub unsafe fn new() -> Self { Self { __base: TupleImplBoolOptional::new_usize() } }
}

impl tuple_16<optional<u8>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __base: __tuple_impl_9::<optional<u8>>::new() } }

    #[inline]
    pub unsafe fn with_16_u(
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
            __base: __tuple_impl_9::<optional<u8>>::with___forward_args(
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

impl TupleBoolBool {
    #[inline]
    pub unsafe fn new(__t: bool, __t_2: bool) -> Self {
        Self { __base: __tuple_impl::<bool, bool>::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleF64 {
    #[inline]
    pub unsafe fn new(__t: f64) -> Self {
        Self { __base: TupleImplUsize::<f64>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleF32 {
    #[inline]
    pub unsafe fn from_copy(__t: f32) -> Self {
        Self { __base: TupleImplUsize::<f32>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }

    #[inline]
    pub unsafe fn new(__u: f32) -> Self {
        Self { __base: TupleImplUsize::<f32>::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleI32I32 {
    #[inline]
    pub unsafe fn new(__t: i32, __t_2: i32) -> Self {
        Self { __base: __tuple_impl::<i32, i32>::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl tuple_1_2<*mut rt::c_void> {
    #[inline]
    pub unsafe fn from_mutrtcvoid(__t: *const *mut rt::c_void) -> Self {
        Self {
            __base: TupleImplUsize::<*mut rt::c_void>::with___forward_args_mutrtcvoid(
                __forward_args { _empty: 0 },
                __t,
            ),
        }
    }
}

impl TupleStringEndsWithMatcher {
    #[inline]
    pub unsafe fn with_4_t_string(
        __t: *const PolymorphicMatcher<EndsWithMatcher>,
        __t_2: *const PolymorphicMatcher<HasSubstrMatcher>,
        __t_3: *const PolymorphicMatcher<HasSubstrMatcher>,
        __t_4: *const PolymorphicMatcher<HasSubstrMatcher>,
    ) -> Self {
        Self {
            __base: TupleImplStringHasSubstrMatcher::with___forward_args_2::<
                *const PolymorphicMatcher<EndsWithMatcher>,
                *const PolymorphicMatcher<HasSubstrMatcher>,
            >(__forward_args { _empty: 0 }, __t, __t_2, __t_3, __t_4),
        }
    }
}

impl TupleTryAbortResultEqMatcher {
    #[inline]
    pub unsafe fn new(__t: EqMatcher<TryAbortResult>, __t_2: EqMatcher<TryAbortResult>) -> Self {
        Self {
            __base: __tuple_impl::<EqMatcher<TryAbortResult>, EqMatcher<TryAbortResult>>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleIndependentValueTypeSharedFlag {
    #[inline]
    pub unsafe fn new(
        __t: *const ValueArray<FlatTuple11<IndependentValueType, IndependentHeapType>>,
        __t_2: ValueArray<FlatTuple<SharedFlag>>,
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

impl TupleMachineRepresentationMachineRepresentation {
    #[inline]
    pub unsafe fn new(__t: MachineRepresentation, __t_2: TupleMachineRepresentationWriteBarrierKind) -> Self {
        Self {
            __base:
                __tuple_impl::<MachineRepresentation, TupleMachineRepresentationWriteBarrierKind>::with___forward_args(
                    __forward_args { _empty: 0 },
                    __t,
                    __t_2,
                ),
        }
    }
}

impl TupleMachineRepresentationMachineType {
    #[inline]
    pub unsafe fn new(__t: MachineRepresentation, __t_2: MachineType) -> Self {
        Self {
            __base: __tuple_impl::<MachineRepresentation, MachineType>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleMachineRepresentationWriteBarrierKind {
    #[inline]
    pub unsafe fn new(__t: MachineRepresentation, __t_2: WriteBarrierKind) -> Self {
        Self {
            __base: __tuple_impl::<MachineRepresentation, WriteBarrierKind>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleParameterType {
    #[inline]
    pub unsafe fn new(__t: ParameterType, __t_2: i32) -> Self {
        Self {
            __base: __tuple_impl::<ParameterType, i32>::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2),
        }
    }
}

impl TupleIndependentHeapTypeIndependentHeapType {
    #[inline]
    pub unsafe fn new(__t: IndependentHeapType, __t_2: IndependentHeapType) -> Self {
        Self {
            __base: __tuple_impl::<IndependentHeapType, IndependentHeapType>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleUsize<IntervalClosedClosedTag> {
    #[inline]
    pub unsafe fn new(__u: IntervalClosedClosedTag, __u_2: usize, __u_3: usize) -> Self {
        Self {
            __base: __tuple_impl_3_2::<IntervalClosedClosedTag, usize>::new(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl TupleI8 {
    #[inline]
    pub unsafe fn new(__u: i8) -> Self {
        Self { __base: TupleImplUsize::<i8>::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleEmbedderStackState {
    #[inline]
    pub unsafe fn new(__u: EmbedderStackState) -> Self {
        Self { __base: TupleImplUsize::<EmbedderStackState>::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleGCConfig {
    #[inline]
    pub unsafe fn new(__u: GCConfig) -> Self {
        Self { __base: TupleImplUsize::<GCConfig>::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleF64F64 {
    #[inline]
    pub unsafe fn new(__u: f64, __u_2: f64) -> Self {
        Self { __base: __tuple_impl::<f64, f64>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleI32ArbitraryImplBool {
    #[inline]
    pub unsafe fn construct_i32(
        this: *mut Self,
        __u: *mut ArbitraryImpl<i32>,
        __u_2: *mut ArbitraryImpl<i32>,
        __u_3: *mut SequenceContainerOfImplU8,
        __u_4: *mut ArbitraryImplBool,
    ) {
        TupleImplI32ArbitraryImplBool::construct(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
            __u_4,
        );
    }

    #[inline]
    pub unsafe fn construct_copy_i32(this: *mut Self, other: *const Self) {
        TupleImplI32ArbitraryImplBool::construct_copy(&raw mut (*this).__base, &raw const (*other).__base);
    }
}

impl tuple<CopyableAny, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn with_3_u_copyable_any(
        __u: *mut CopyableAny,
        __u_2: *mut CopyableAny,
        __u_3: *mut CopyableAny,
    ) -> Self {
        Self {
            __base: __tuple_impl_3::<CopyableAny, CopyableAny, CopyableAny>::with_forward_args_copyable_any(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
            ),
        }
    }
}

impl TupleThenSettleKind {
    #[inline]
    pub unsafe fn construct_with_3_u_then_settle_kind(
        this: *mut Self,
        __u: *mut ElementOfImpl<ThenSettleKind>,
        __u_2: *mut ElementOfImpl<OpKind>,
        __u_3: *mut ArbitraryImpl<u8>,
    ) {
        TupleImplOpKindThenSettleKind::construct_with_forward_args_then_settle_kind(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }

    #[inline]
    pub unsafe fn construct_copy_then_settle_kind(this: *mut Self, other: *const Self) {
        TupleImplOpKindThenSettleKind::construct_copy_then_settle_kind(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move_then_settle_kind(this: *mut Self, other: *mut Self) {
        TupleImplOpKindThenSettleKind::construct_move_then_settle_kind(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

impl tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn with_3_u_copyable_any(
        __u: ElementOfImplCorpusType,
        __u_2: *mut CopyableAny,
        __u_3: *mut CopyableAny,
    ) -> Self {
        Self {
            __base: __tuple_impl_3::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::with_forward_args_copyable_any(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy_element_of_impl_corpus_type(other: *const Self) -> Self {
        Self { __base: __tuple_impl_3::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::new_copy_element_of_impl_corpus_type(&raw const (*other).__base) }
    }
}

impl tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn with_4_u_element_of_impl_corpus_type(
        __u: ElementOfImplCorpusType,
        __u_2: ElementOfImplCorpusType,
        __u_3: *mut CopyableAny,
        __u_4: *mut CopyableAny,
    ) -> Self {
        Self { __base: TupleImplUsize_2::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>::with_forward_args_element_of_impl_corpus_type(__forward_args { _empty: 0 }, __u, __u_2, __u_3, __u_4) }
    }
}

impl TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny {
    #[inline]
    pub unsafe fn new(
        __u: ElementOfImplCorpusType,
        __u_2: ElementOfImplCorpusType,
        __u_3: ElementOfImplCorpusType,
        __u_4: ElementOfImplCorpusType,
        __u_5: *mut TupleCopyableAnyCopyableAny,
        __u_6: *mut variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
        __u_7: *mut u8,
        __u_8: *mut i32,
        __u_9: *mut bool,
    ) -> Self {
        Self {
            __base: TupleImplElementOfImplCorpusTypeCopyableAnyCopyableAny::new_element_of_impl_corpus_type(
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __base: TupleImplElementOfImplCorpusTypeCopyableAnyCopyableAny::new_copy(&raw const (*other).__base) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __base: TupleImplElementOfImplCorpusTypeCopyableAnyCopyableAny::new_move(&raw mut (*other).__base) }
    }
}

impl tuple_13<ElementOfImplCorpusType, u8, bool> {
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
            __base: __tuple_impl_10::<ElementOfImplCorpusType, u8, bool>::new(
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

impl TupleElementOfImplCorpusTypeU8 {
    #[inline]
    pub unsafe fn new(__u: ElementOfImplCorpusType, __u_2: u8) -> Self {
        Self {
            __base: __tuple_impl::<ElementOfImplCorpusType, u8>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl TupleGenericKind {
    #[inline]
    pub unsafe fn construct_with_3_u_generic_kind(
        this: *mut Self,
        __u: *mut VariantOfImplGenericKind,
        __u_2: *mut ElementOfImpl<SharedFlag>,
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

impl tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32> {
    #[inline]
    pub unsafe fn construct_with_3_u_function_type(
        this: *mut Self,
        __u: *mut VariantOfImplFunctionType,
        __u_2: *mut ArbitraryImplBool,
        __u_3: *mut OneOfImplU32,
    ) {
        __tuple_impl_3::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>::construct_with_forward_args_function_type(&raw mut (*this).__base, __forward_args { _empty: 0 }, __u, __u_2, __u_3);
    }

    #[inline]
    pub unsafe fn construct_move_function_type(this: *mut Self, other: *mut Self) {
        __tuple_impl_3::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>::construct_move_function_type(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

impl tuple<ASTNode, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn construct_with_3_u_ast_node(
        this: *mut Self,
        __u: *mut ASTNode,
        __u_2: *mut CopyableAny,
        __u_3: *mut CopyableAny,
    ) {
        __tuple_impl_3::<ASTNode, CopyableAny, CopyableAny>::construct_with_forward_args_ast_node(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }
}

impl TupleI32I32U8Allocator {
    #[inline]
    pub unsafe fn with_4_u_i32(__u: i32, __u_2: i32, __u_3: *mut vector<u8, allocator<u8>>, __u_4: *mut bool) -> Self {
        Self {
            __base: TupleImplI32_4U8::with___forward_args_i32(__forward_args { _empty: 0 }, __u, __u_2, __u_3, __u_4),
        }
    }
}

impl TupleI32I32U8 {
    #[inline]
    pub unsafe fn with_3_u_i32(__u: i32, __u_2: i32, __u_3: *mut vector<u8, allocator<u8>>) -> Self {
        Self { __base: TupleImplI32U8::with___forward_args_i32(__forward_args { _empty: 0 }, __u, __u_2, __u_3) }
    }

    #[inline]
    pub unsafe fn new_copy_i32(other: *const Self) -> Self {
        Self { __base: TupleImplI32U8::new_copy_i32(&raw const (*other).__base) }
    }
}

impl TupleArray<array<i32, 4>> {
    #[inline]
    pub unsafe fn from_i32(__u: array<i32, 4>) -> Self {
        Self { __base: TupleImplUsize::<array<i32, 4>>::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleSimd128ArraySimd128 {
    #[inline]
    pub unsafe fn with_4_u_fuzz_ext_mul_pairwise_tree(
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

impl TupleOptional_2<optional<array<i32, 4>>> {
    #[inline]
    pub unsafe fn from_optional_i32(__u: *mut optional<array<i32, 4>>) -> Self {
        Self {
            __base: TupleImplUsize::<optional<array<i32, 4>>>::with___forward_args_move_2(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

impl TupleOptionalOptional<OptionalStringBasicString, OptionalStringBasicString> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __u: *mut OptionalStringBasicString,
        __u_2: *mut OptionalStringBasicString,
    ) {
        __tuple_impl::<OptionalStringBasicString, OptionalStringBasicString>::construct_with___forward_args_3(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }
}

impl TupleOptional<OptionalStringBasicString> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut OptionalStringBasicString) {
        TupleImplUsize::<OptionalStringBasicString>::construct_with___forward_args(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
        );
    }
}

impl TupleOptionalOptional_2<OptionalI32Vector, optional<i32>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut OptionalI32Vector, __u_2: *mut optional<i32>) {
        __tuple_impl::<OptionalI32Vector, optional<i32>>::construct_with___forward_args_4(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }
}

impl TupleTuple<tuple_1_4> {
    #[inline]
    pub unsafe fn new(__u: tuple_1_4) -> Self {
        Self { __base: TupleImplUsize::<tuple_1_4>::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleElementOfImplCorpusTypeTuple {
    #[inline]
    pub unsafe fn new(__u: *mut TupleElementOfImplCorpusTypeVariantVariant) -> Self {
        Self { __base: TupleImplUsize::<TupleElementOfImplCorpusTypeVariantVariant>::with_forward_args_element_of_impl_corpus_type(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleTask {
    #[inline]
    pub unsafe fn with_3_u_f64(
        __u: *mut unique_ptr<Task, default_delete<Task>>,
        __u_2: *mut f64,
        __u_3: *const SourceLocation,
    ) -> Self {
        Self { __base: TupleImplF64::with___forward_args_f64(__forward_args { _empty: 0 }, __u, __u_2, __u_3) }
    }
}

impl TupleElementOfImplCorpusTypeVariant {
    #[inline]
    pub unsafe fn new(__u: *mut variant_3<8, CopyAssignmentElementOfImplCorpusType>) -> Self {
        Self {
            __base: TupleImplUsize::<variant_3<8, CopyAssignmentElementOfImplCorpusType>>::with___forward_args_move_2(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

impl TupleElementOfImplCorpusTypeVariantList {
    #[inline]
    pub unsafe fn construct_with_3_u_element_of_impl_corpus_type(
        this: *mut Self,
        __u: *mut VariantElementOfImplCorpusType,
        __u_2: *mut bool,
        __u_3: *mut variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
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
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, other: *const Self) {
        TupleImplBoolElementOfImplCorpusType::construct_copy_element_of_impl_corpus_type(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }

    #[inline]
    pub unsafe fn construct_move_element_of_impl_corpus_type(this: *mut Self, other: *mut Self) {
        TupleImplBoolElementOfImplCorpusType::construct_move_element_of_impl_corpus_type(
            &raw mut (*this).__base,
            &raw mut (*other).__base,
        );
    }
}

impl TupleElementOfImplCorpusTypeVariantVariant {
    #[inline]
    pub unsafe fn new(__u: *mut variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, __u_2: bool) -> Self {
        Self { __base: __tuple_impl::<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, bool>::with___forward_args_move_3(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl
    TupleParamGenerator<
        __tuple_impl_6<ParamGenerator<path>, GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure>,
    >
{
    #[inline]
    pub unsafe fn new(
        __u: *mut ParamGenerator<path>,
        __u_2: *mut GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure,
    ) -> Self {
        Self {
            __base:
                __tuple_impl_6::<ParamGenerator<path>, GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure>::new(
                    __forward_args { _empty: 0 },
                    __u,
                    __u_2,
                ),
        }
    }
}

impl TupleParamIterator<ParamIterator<i32>, ParamIterator<TestCaseData>> {
    #[inline]
    pub unsafe fn new_i32(__u: *mut ParamIterator<i32>, __u_2: *mut ParamIterator<TestCaseData>) -> Self {
        Self {
            __base: __tuple_impl::<ParamIterator<i32>, ParamIterator<TestCaseData>>::with___forward_args_i32(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy_i32(other: *const Self) -> Self {
        Self {
            __base: __tuple_impl::<ParamIterator<i32>, ParamIterator<TestCaseData>>::new_copy_i32_param_iterator(
                &raw const (*other).__base,
            ),
        }
    }
}

impl TupleParamIterator<ParamIterator<ParameterType>, ParamIterator<i32>> {
    #[inline]
    pub unsafe fn new_parameter_type(__u: *mut ParamIterator<ParameterType>, __u_2: *mut ParamIterator<i32>) -> Self {
        Self {
            __base: __tuple_impl::<ParamIterator<ParameterType>, ParamIterator<i32>>::with_forward_args_parameter_type(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy_parameter_type(other: *const Self) -> Self {
        Self {
            __base: __tuple_impl::<ParamIterator<ParameterType>, ParamIterator<i32>>::new_copy_parameter_type(
                &raw const (*other).__base,
            ),
        }
    }
}

impl TupleValueTypeParamIterator {
    #[inline]
    pub unsafe fn with_3_u_bool(
        __u: *mut ParamIterator<ValueType>,
        __u_2: *mut ParamIterator<bool>,
        __u_3: *mut ParamIterator<SharedFlag>,
    ) -> Self {
        Self {
            __base: TupleImplBoolParamIterator::with_forward_args_bool_param_iterator(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
            ),
        }
    }
}

impl TupleFlagAndName {
    #[inline]
    pub unsafe fn new(
        __u: *mut ValueArray<FlatTuple4<FlagAndName>>,
        __u_2: Option<unsafe fn(*mut string, TestParamInfo<FlagAndName>)>,
    ) -> Self {
        Self { __base: TupleImplFnFlagAndName::with___forward_args_move_3(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleMicrotaskQueueTestConfig {
    #[inline]
    pub unsafe fn new(
        __u: ValueArray<FlatTuple4<MicrotaskQueueTestConfig>>,
        __u_2: *mut GtestMicrotaskQueueTestEvalGenerateNameClosure,
    ) -> Self {
        Self {
            __base: __tuple_impl_6::<
                ValueArray<FlatTuple4<MicrotaskQueueTestConfig>>,
                GtestMicrotaskQueueTestEvalGenerateNameClosure,
            >::new(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }
}

impl TupleU8ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new(__u: u8, __u_2: ElementOfImplCorpusType) -> Self {
        Self {
            __base: __tuple_impl::<u8, ElementOfImplCorpusType>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl TupleIsolateU32 {
    #[inline]
    pub unsafe fn new(__u: *mut Isolate, __u_2: u32) -> Self {
        Self {
            __base: __tuple_impl::<*mut Isolate, u32>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }
}

impl TupleFnFunctionRef {
    #[inline]
    pub unsafe fn new(__u: FunctionRef<unsafe fn(usize) -> bool>) -> Self {
        Self {
            __base: TupleImplUsize::<FunctionRef<unsafe fn(usize) -> bool>>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

impl TupleU32FormattedStringPartU32 {
    #[inline]
    pub unsafe fn new(__u: FormattedStringPart<u32>, __u_2: FormattedStringPartI8<[i8; 5]>) -> Self {
        Self { __base: TupleImplI8U32::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleHeapTypeIndependentHeapType {
    #[inline]
    pub unsafe fn new(__u: HeapType, __u_2: IndependentHeapType) -> Self {
        Self {
            __base: __tuple_impl::<HeapType, IndependentHeapType>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl TupleIndependentHeapTypeHeapType {
    #[inline]
    pub unsafe fn new(__u: IndependentHeapType, __u_2: HeapType) -> Self {
        Self {
            __base: __tuple_impl::<IndependentHeapType, HeapType>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl TupleWasmOpcodeBoolSimd128 {
    #[inline]
    pub unsafe fn with_4_u_simd128(__u: WasmOpcode, __u_2: *mut array<Simd128, 3>, __u_3: i32, __u_4: bool) -> Self {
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

impl TupleWasmOpcode {
    #[inline]
    pub unsafe fn new(__u: WasmOpcode, __u_2: Float32) -> Self {
        Self {
            __base: __tuple_impl::<WasmOpcode, Float32>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }
}

impl TupleWasmOpcodeWasmOpcodeSimd128 {
    #[inline]
    pub unsafe fn new(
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
            __base: TupleImplWasmOpcodeU8Simd128::new_wasm_opcode(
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

impl TupleI32ArbitraryImplI32 {
    #[inline]
    pub unsafe fn construct_copy_i32(this: *mut Self, other: *const Self) {
        TupleImplI32ArbitraryImplUsize::construct_copy_i32(&raw mut (*this).__base, &raw const (*other).__base);
    }
}

impl TupleElementOfImplU32<ElementOfImpl<u32>> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl::<ElementOfImpl<u32>, InRangeImpl<u32>>::construct_copy_u32(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }
}

impl TupleFuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn construct_copy_fuzz_ext_mul_pairwise_tree(this: *mut Self, other: *const Self) {
        TupleImplFuzzExtMulPairwiseTreeElementOfImpl::construct_copy_fuzz_ext_mul_pairwise_tree(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }
}

impl TupleElementOfImplU32<ElementOfImplGenericKind> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl::<ElementOfImplGenericKind, InRangeImpl<u32>>::construct_copy_3(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }
}

impl rt::Destroy for tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>) {
        tuple_4::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>::destroy(this)
    }
}

impl rt::Destroy for tuple<CopyableAny, CopyableAny, CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<CopyableAny, CopyableAny, CopyableAny>) {
        tuple::<CopyableAny, CopyableAny, CopyableAny>::destroy(this)
    }
}

impl rt::Destroy for TupleCopyableAnyCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyCopyableAny) { TupleCopyableAnyCopyableAny::destroy(this) }
}

impl rt::Destroy for TupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAny) { TupleCopyableAny::destroy(this) }
}

impl rt::Destroy for tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>) {
        tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::destroy_3(this)
    }
}

impl rt::Destroy for TupleElementOfImplCorpusTypeCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleElementOfImplCorpusTypeCopyableAny) {
        TupleElementOfImplCorpusTypeCopyableAny::destroy(this)
    }
}

impl rt::Destroy for tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>) {
        tuple_4::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>::destroy_2(this)
    }
}

impl rt::Destroy for TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny) {
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny::destroy_copyable_any_tuple(this)
    }
}

impl rt::Destroy for tuple<ASTNode, CopyableAny, CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<ASTNode, CopyableAny, CopyableAny>) {
        tuple::<ASTNode, CopyableAny, CopyableAny>::destroy_2(this)
    }
}

impl rt::Destroy for TupleI32I32U8Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleI32I32U8Allocator) { TupleI32I32U8Allocator::destroy_3(this) }
}

impl rt::Destroy for TupleI32I32U8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleI32I32U8) { TupleI32I32U8::destroy_4(this) }
}

impl rt::Destroy for TupleList<list<CopyableAny, allocator<CopyableAny>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleList<list<CopyableAny, allocator<CopyableAny>>>) {
        TupleList::<list<CopyableAny, allocator<CopyableAny>>>::destroy(this)
    }
}

impl rt::Destroy for TupleU8ListTupleU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleU8ListTupleU8) { TupleU8ListTupleU8::destroy_element_of_impl_corpus_type(this) }
}

impl rt::Destroy for TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    ) {
        TupleList::<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>::destroy(
            this,
        )
    }
}

impl rt::Destroy for TupleVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleVariant) { TupleVariant::destroy(this) }
}

impl rt::Destroy
    for TupleList<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >,
    ) {
        TupleList::<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >::destroy_element_of_impl_corpus_type(this)
    }
}

impl rt::Destroy for TupleList<list<VariantVariant, allocator<VariantVariant>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleList<list<VariantVariant, allocator<VariantVariant>>>) {
        TupleList::<list<VariantVariant, allocator<VariantVariant>>>::destroy(this)
    }
}

impl rt::Destroy for tuple_4<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut tuple_4<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>,
    ) {
        tuple_4::<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>::destroy_4(this)
    }
}

impl rt::Destroy for tuple<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>) {
        tuple::<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>::destroy_2(this)
    }
}

impl rt::Destroy for TupleOptionalOptional<OptionalCopyableAny, OptionalCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleOptionalOptional<OptionalCopyableAny, OptionalCopyableAny>) {
        TupleOptionalOptional::<OptionalCopyableAny, OptionalCopyableAny>::destroy(this)
    }
}

impl rt::Destroy for tuple<optional<usize>, OptionalCopyableAny, OptionalCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<optional<usize>, OptionalCopyableAny, OptionalCopyableAny>) {
        tuple::<optional<usize>, OptionalCopyableAny, OptionalCopyableAny>::destroy_3(this)
    }
}

impl rt::Destroy for TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny) {
        TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny::destroy(this)
    }
}

impl rt::Destroy for TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyOptional {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyOptional) {
        TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyOptional::destroy_2(this)
    }
}

impl rt::Destroy for TupleElementOfImplCorpusTypeOptionalOptionalBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleElementOfImplCorpusTypeOptionalOptionalBool) {
        TupleElementOfImplCorpusTypeOptionalOptionalBool::destroy_copyable_any_tuple_optional(this)
    }
}

impl rt::Destroy for tuple<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>) {
        tuple::<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>::destroy_2(this)
    }
}

impl rt::Destroy for TupleI32OptionalBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleI32OptionalBool) { TupleI32OptionalBool::destroy_3(this) }
}

impl rt::Destroy for TupleI32OptionalI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleI32OptionalI32) { TupleI32OptionalI32::destroy_4(this) }
}

impl rt::Destroy for TupleOptional<OptionalCopyableAnyList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleOptional<OptionalCopyableAnyList>) {
        TupleOptional::<OptionalCopyableAnyList>::destroy(this)
    }
}

impl rt::Destroy for TupleOptionalOptional<OptionalI32List, OptionalI32List> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleOptionalOptional<OptionalI32List, OptionalI32List>) {
        TupleOptionalOptional::<OptionalI32List, OptionalI32List>::destroy_2(this)
    }
}

impl rt::Destroy
    for tuple<OptionalU8ListTuple, OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeListU8>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut tuple<
            OptionalU8ListTuple,
            OptionalElementOfImplCorpusTypeList,
            OptionalElementOfImplCorpusTypeListU8,
        >,
    ) {
        tuple::<OptionalU8ListTuple, OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeListU8>::destroy_element_of_impl_corpus_type_optional(this)
    }
}

impl rt::Destroy
    for TupleOptionalOptional<OptionalElementOfImplCorpusTypeVariant, OptionalElementOfImplCorpusTypeVariant>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut TupleOptionalOptional<
            OptionalElementOfImplCorpusTypeVariant,
            OptionalElementOfImplCorpusTypeVariant,
        >,
    ) {
        TupleOptionalOptional::<OptionalElementOfImplCorpusTypeVariant, OptionalElementOfImplCorpusTypeVariant>::destroy_2(this)
    }
}

impl rt::Destroy for TupleOptional<OptionalElementOfImplCorpusTypeVariantList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleOptional<OptionalElementOfImplCorpusTypeVariantList>) {
        TupleOptional::<OptionalElementOfImplCorpusTypeVariantList>::destroy_tuple(this)
    }
}

impl rt::Destroy for TupleOptional<OptionalTupleVariantList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleOptional<OptionalTupleVariantList>) {
        TupleOptional::<OptionalTupleVariantList>::destroy(this)
    }
}

impl rt::Destroy for TupleOptionalOptional<OptionalStringBasicString, OptionalCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleOptionalOptional<OptionalStringBasicString, OptionalCopyableAny>) {
        TupleOptionalOptional::<OptionalStringBasicString, OptionalCopyableAny>::destroy(this)
    }
}

impl rt::Destroy for TupleOptionalOptional<OptionalStringBasicString, OptionalStringBasicString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleOptionalOptional<OptionalStringBasicString, OptionalStringBasicString>) {
        TupleOptionalOptional::<OptionalStringBasicString, OptionalStringBasicString>::destroy(this)
    }
}

impl rt::Destroy for TupleOptional<OptionalStringBasicString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleOptional<OptionalStringBasicString>) {
        TupleOptional::<OptionalStringBasicString>::destroy(this)
    }
}

impl rt::Destroy for TupleCopyableAnyOptional {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyOptional) {
        TupleCopyableAnyOptional::destroy_copyable_any_optional(this)
    }
}

impl rt::Destroy for TupleOptional<OptionalCopyableAnyTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleOptional<OptionalCopyableAnyTuple>) {
        TupleOptional::<OptionalCopyableAnyTuple>::destroy(this)
    }
}

impl rt::Destroy for TupleOptional<OptionalU8TupleList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleOptional<OptionalU8TupleList>) {
        TupleOptional::<OptionalU8TupleList>::destroy_u8(this)
    }
}

impl rt::Destroy for TupleI32Set {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleI32Set) { TupleI32Set::destroy(this) }
}

impl rt::Destroy for TupleStringBasicStringCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleStringBasicStringCopyableAny) { TupleStringBasicStringCopyableAny::destroy(this) }
}

impl rt::Destroy for TupleStringBasicStringString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleStringBasicStringString) { TupleStringBasicStringString::destroy(this) }
}

impl rt::Destroy for TupleStringBasicStringFlagsU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleStringBasicStringFlagsU8) { TupleStringBasicStringFlagsU8::destroy_6(this) }
}

impl rt::Destroy for TupleStringBasicStringFlagsU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleStringBasicStringFlagsU16) { TupleStringBasicStringFlagsU16::destroy_6(this) }
}

impl rt::Destroy for TupleStringBasicStringI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleStringBasicStringI8) { TupleStringBasicStringI8::destroy(this) }
}

impl rt::Destroy for TupleCopyableAnyTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyTupleCopyableAny) {
        TupleCopyableAnyTupleCopyableAny::destroy_copyable_any(this)
    }
}

impl rt::Destroy for TupleTuple<TupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleTuple<TupleCopyableAny>) { TupleTuple::<TupleCopyableAny>::destroy(this) }
}

impl rt::Destroy for TupleU8Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleU8Tuple) { TupleU8Tuple::destroy(this) }
}

impl rt::Destroy for TupleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleTask) { TupleTask::destroy_5(this) }
}

impl rt::Destroy for TupleElementOfImplCorpusTypeVariantList {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleElementOfImplCorpusTypeVariantList) {
        TupleElementOfImplCorpusTypeVariantList::destroy_5(this)
    }
}

impl rt::Destroy for TupleI32VectorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleI32VectorI32) { TupleI32VectorI32::destroy(this) }
}

impl rt::Destroy for TupleModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleModule) { TupleModule::destroy(this) }
}

impl rt::Destroy for TupleMatcher<Matcher<GCConfig>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleMatcher<Matcher<GCConfig>>) { TupleMatcher::<Matcher<GCConfig>>::destroy(this) }
}

impl rt::Destroy for TupleMatcher<Matcher<f64>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleMatcher<Matcher<f64>>) { TupleMatcher::<Matcher<f64>>::destroy(this) }
}

impl rt::Destroy for TupleTaskMatcherSourceLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleTaskMatcherSourceLocation) { TupleTaskMatcherSourceLocation::destroy(this) }
}

impl rt::Destroy for TupleMatcher<Matcher<usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleMatcher<Matcher<usize>>) { TupleMatcher::<Matcher<usize>>::destroy(this) }
}

impl rt::Destroy for TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>) {
        TupleMatcherMatcher::<Matcher<*mut Isolate>, Matcher<u32>>::destroy(this)
    }
}

impl rt::Destroy for TupleIsolateMatcherObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleIsolateMatcherObject) { TupleIsolateMatcherObject::destroy(this) }
}

impl rt::Destroy for TupleIsolateMatcherSharedArrayBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleIsolateMatcherSharedArrayBuffer) {
        TupleIsolateMatcherSharedArrayBuffer::destroy(this)
    }
}

impl rt::Destroy for TupleMatcher<Matcher<*mut Isolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleMatcher<Matcher<*mut Isolate>>) {
        TupleMatcher::<Matcher<*mut Isolate>>::destroy(this)
    }
}

impl rt::Destroy for TupleNodeMatcherNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleNodeMatcherNode) { TupleNodeMatcherNode::destroy_node(this) }
}

impl rt::Destroy for TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>) {
        TupleMatcherMatcher::<Matcher<*mut Node>, Matcher<*mut Node>>::destroy_node(this)
    }
}

impl rt::Destroy for TupleMatcher<Matcher<*mut Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleMatcher<Matcher<*mut Node>>) {
        TupleMatcher::<Matcher<*mut Node>>::destroy_node(this)
    }
}

impl rt::Destroy for TupleBoolParamGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleBoolParamGenerator) { TupleBoolParamGenerator::destroy(this) }
}

impl rt::Destroy for TupleValueTypeParamGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleValueTypeParamGenerator) { TupleValueTypeParamGenerator::destroy(this) }
}

impl rt::Destroy for TupleModuleGraphSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleModuleGraphSpec) { TupleModuleGraphSpec::destroy(this) }
}

impl rt::Destroy for TupleWasmOpcodeFuzzBinopOpFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp) {
        TupleWasmOpcodeFuzzBinopOpFuzzBinopOp::destroy_wasm_opcode(this)
    }
}

// get

#[inline]
pub unsafe fn get_mut_bool_0(__t: *mut TupleBoolBool) -> *mut bool {
    __tuple_leaf::<0, bool>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_i8_tuple(__t: *mut TupleI8) -> *mut i8 {
    __tuple_leaf::<0, i8>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_fuzz_ext_mul_pairwise_op_0(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const FuzzExtMulPairwiseOp {
    __tuple_leaf::<0, *const FuzzExtMulPairwiseOp>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_f64_0(__t: *mut TupleF64F64) -> *mut f64 {
    __tuple_leaf::<0, f64>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_f64_tuple(__t: *mut TupleF64) -> *mut f64 {
    __tuple_leaf::<0, f64>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_f32_0(__t: *mut TupleF32F32) -> *mut f32 {
    __tuple_leaf::<0, f32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_f32_tuple(__t: *mut TupleF32) -> *mut f32 {
    __tuple_leaf::<0, f32>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_value_tuple(__t: *mut TupleValueDomain) -> *mut Domain<Value> {
    __tuple_leaf::<0, Domain<Value>>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_simd128_0(__t: *mut TupleSimd128Domain) -> *mut Domain<Simd128> {
    __tuple_leaf::<0, Domain<Simd128>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_constructor_of_closure_0_num_type(
    __t: *mut TupleNumTypeAggregateOfImpl,
) -> *mut AggregateOfImpl_2 {
    __tuple_leaf::<0, AggregateOfImpl_2>::get_mut(&raw mut (*__t).__base as *mut __tuple_leaf<0, AggregateOfImpl_2>)
}

#[inline]
pub unsafe fn get_mut_recursion_group_0(__t: *mut TupleRecursionGroup) -> *mut AggregateOfImplSubType {
    __tuple_leaf::<0, AggregateOfImplSubType>::get_mut(
        &raw mut (*__t).__base as *mut __tuple_leaf<0, AggregateOfImplSubType>,
    )
}

#[inline]
pub unsafe fn get_mut_bool_ref(__t: *mut TupleBoolArbitraryImpl) -> *mut ArbitraryImplBool {
    __tuple_leaf::<0, ArbitraryImplBool>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_f64_arbitrary_impl(__t: *mut TupleF64ArbitraryImpl) -> *mut ArbitraryImplF64 {
    __tuple_leaf::<0, ArbitraryImplF64>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_value_0(__t: *mut TupleStringArbitraryImplValue) -> *mut ArbitraryImplString {
    __tuple_leaf::<0, ArbitraryImplString>::get_mut(&raw mut (*__t).__base as *mut __tuple_leaf<0, ArbitraryImplString>)
}

#[inline]
pub unsafe fn get_mut_string_arbitrary_impl(__t: *mut TupleStringArbitraryImplString) -> *mut ArbitraryImplString {
    __tuple_leaf::<0, ArbitraryImplString>::get_mut(&raw mut (*__t).__base as *mut __tuple_leaf<0, ArbitraryImplString>)
}

#[inline]
pub unsafe fn get_mut_edge_kind_0(__t: *mut TupleU8ArbitraryImpl) -> *mut ArbitraryImpl<u8> {
    __tuple_leaf::<0, ArbitraryImpl<u8>>::get_mut(&raw mut (*__t).__base as *mut __tuple_leaf<0, ArbitraryImpl<u8>>)
}

#[inline]
pub unsafe fn get_mut_u32_arbitrary_impl(__t: *mut TupleU32ArbitraryImpl) -> *mut ArbitraryImpl<u32> {
    __tuple_leaf::<0, ArbitraryImpl<u32>>::get_mut(&raw mut (*__t).__base as *mut __tuple_leaf<0, ArbitraryImpl<u32>>)
}

#[inline]
pub unsafe fn get_mut_string_map(
    __t: *mut TupleStringMap,
) -> *mut AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue> {
    __tuple_leaf::<0, AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>::get_mut(
        &raw mut (*__t).__base
            as *mut __tuple_leaf<0, AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>,
    )
}

#[inline]
pub unsafe fn get_mut_i32_associative_container_of_impl_0(
    __t: *mut TupleI32SetAssociativeContainerOfImpl,
) -> *mut AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32> {
    TupleLeafI32Set0::get_mut(&raw mut (*__t).__base as *mut TupleLeafI32Set0)
}

#[inline]
pub unsafe fn get_mut_flag_0(__t: *mut TupleFlagBitFlagCombinationOfImpl) -> *mut BitFlagCombinationOfImpl {
    __tuple_leaf::<0, BitFlagCombinationOfImpl>::get_mut(
        &raw mut (*__t).__base as *mut __tuple_leaf<0, BitFlagCombinationOfImpl>,
    )
}

#[inline]
pub unsafe fn get_mut_copyable_any_tuple(__t: *mut TupleCopyableAny) -> *mut CopyableAny {
    __tuple_leaf::<0, CopyableAny>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_value_type(__t: *mut TupleValueTypeElementOfImpl) -> *mut ElementOfImpl<ValueType> {
    __tuple_leaf::<0, ElementOfImpl<ValueType>>::get_mut(
        &raw mut (*__t).__base as *mut __tuple_leaf<0, ElementOfImpl<ValueType>>,
    )
}

#[inline]
pub unsafe fn get_mut_float32_domain_0(__t: *mut TupleWasmOpcodeElementOfImplFloat32) -> *mut ElementOfImplWasmOpcode {
    __tuple_leaf::<0, ElementOfImplWasmOpcode>::get_mut(
        &raw mut (*__t).__base as *mut __tuple_leaf<0, ElementOfImplWasmOpcode>,
    )
}

#[inline]
pub unsafe fn get_mut_i8_element_of_impl_0(__t: *mut TupleI8InRangeImpl) -> *mut InRangeImpl<i8> {
    __tuple_leaf::<0, InRangeImpl<i8>>::get_mut(&raw mut (*__t).__base as *mut __tuple_leaf<0, InRangeImpl<i8>>)
}

#[inline]
pub unsafe fn get_mut_u8_in_range_impl_0(__t: *mut tuple_16<InRangeImpl<u8>>) -> *mut InRangeImpl<u8> {
    __tuple_leaf::<0, InRangeImpl<u8>>::get_mut(&raw mut (*__t).__base as *mut __tuple_leaf<0, InRangeImpl<u8>>)
}

#[inline]
pub unsafe fn get_mut_constructor_of_closure_0_constructor_of_closure(
    __t: *mut TupleConstructorOfClosure,
) -> *mut MapImplNumTypeVariant {
    __tuple_leaf::<0, MapImplNumTypeVariant>::get_mut(
        &raw mut (*__t).__base as *mut __tuple_leaf<0, MapImplNumTypeVariant>,
    )
}

#[inline]
pub unsafe fn get_mut_fn(__t: *mut TupleFnMapImpl) -> *mut MapImplValue {
    __tuple_leaf::<0, MapImplValue>::get_mut(&raw mut (*__t).__base as *mut __tuple_leaf<0, MapImplValue>)
}

#[inline]
pub unsafe fn get_mut_bool_arbitrary_impl_0(
    __t: *mut TupleConstructorOfClosureOneOfImpl,
) -> *mut OneOfImplConstructorOfClosure {
    __tuple_leaf::<0, OneOfImplConstructorOfClosure>::get_mut(
        &raw mut (*__t).__base as *mut __tuple_leaf<0, OneOfImplConstructorOfClosure>,
    )
}

#[inline]
pub unsafe fn get_mut_i32_in_range_impl_0(
    __t: *mut TupleI32VectorSequenceContainerOfImpl,
) -> *mut SequenceContainerOfImplI32 {
    __tuple_leaf::<0, SequenceContainerOfImplI32>::get_mut(
        &raw mut (*__t).__base as *mut __tuple_leaf<0, SequenceContainerOfImplI32>,
    )
}

#[inline]
pub unsafe fn get_mut_bool_element_of_impl_0(
    __t: *mut TupleSubTypeSequenceContainerOfImpl,
) -> *mut SequenceContainerOfImplConstructorOfClosureSubType {
    __tuple_leaf::<0, SequenceContainerOfImplConstructorOfClosureSubType>::get_mut(
        &raw mut (*__t).__base as *mut __tuple_leaf<0, SequenceContainerOfImplConstructorOfClosureSubType>,
    )
}

#[inline]
pub unsafe fn get_mut_num_type(__t: *mut TupleNumTypeVariant) -> *mut VariantOfImplNumType {
    __tuple_leaf::<0, VariantOfImplNumType>::get_mut(
        &raw mut (*__t).__base as *mut __tuple_leaf<0, VariantOfImplNumType>,
    )
}

#[inline]
pub unsafe fn get_mut_i64_0(__t: *mut TupleI64) -> *mut i64 {
    __tuple_leaf::<0, i64>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_isize_0(__t: *mut TupleIsize) -> *mut isize {
    __tuple_leaf::<0, isize>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_i16_0(__t: *mut TupleI16I16) -> *mut i16 {
    __tuple_leaf::<0, i16>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_copyable_any_optional_0(
    __t: *mut TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny,
) -> *mut optional<usize> {
    __tuple_leaf::<0, optional<usize>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_bool_optional_0(
    __t: *mut TupleElementOfImplCorpusTypeOptionalTuple,
) -> *mut optional_2<
    variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
> {
    TupleLeafElementOfImplCorpusTypeOptional::get_mut(
        &raw mut (*__t).__base as *mut TupleLeafElementOfImplCorpusTypeOptional,
    )
}

#[inline]
pub unsafe fn get_mut_u8_optional_0(__t: *mut tuple_16<optional<u8>>) -> *mut optional<u8> {
    __tuple_leaf::<0, optional<u8>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_i32_set_0(__t: *mut TupleI32Set) -> *mut SetI32Allocator {
    __tuple_leaf::<0, SetI32Allocator>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_string_basic_string_0(__t: *mut TupleStringBasicStringString) -> *mut string {
    __tuple_leaf::<0, string>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_string_tuple(__t: *mut TupleStringBasicStringI8) -> *mut string {
    __tuple_leaf::<0, string>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_element_of_impl_corpus_type_tuple(__t: *mut TupleTuple<tuple_1_4>) -> *mut tuple_1_4 {
    __tuple_leaf::<0, tuple_1_4>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_test_body_closure_0(
    __t: *mut TupleThreadStructTestBodyClosure,
) -> *mut unique_ptr<__thread_struct, default_delete<__thread_struct>> {
    TupleLeafThreadStruct::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_test_body_closure_0_2(
    __t: *mut TupleThreadStructTestBodyClosure_2,
) -> *mut unique_ptr<__thread_struct, default_delete<__thread_struct>> {
    TupleLeafThreadStruct::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_test_body_closure_0_3(
    __t: *mut TupleThreadStructTestBodyClosure_3,
) -> *mut unique_ptr<__thread_struct, default_delete<__thread_struct>> {
    TupleLeafThreadStruct::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_test_body_closure_0_4(
    __t: *mut TupleThreadStructTestBodyClosure_4,
) -> *mut unique_ptr<__thread_struct, default_delete<__thread_struct>> {
    TupleLeafThreadStruct::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_test_body_closure_0_5(
    __t: *mut TupleThreadStructTestBodyClosure_5,
) -> *mut unique_ptr<__thread_struct, default_delete<__thread_struct>> {
    TupleLeafThreadStruct::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_test_body_closure_0_6(
    __t: *mut TupleThreadStructTestBodyClosure_6,
) -> *mut unique_ptr<__thread_struct, default_delete<__thread_struct>> {
    TupleLeafThreadStruct::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_member_0(
    __t: *mut TupleThreadStructMemberBindFrontT,
) -> *mut unique_ptr<__thread_struct, default_delete<__thread_struct>> {
    TupleLeafThreadStruct::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_element_of_impl_corpus_type_variant(
    __t: *mut TupleElementOfImplCorpusTypeVariant,
) -> *mut variant_3<8, CopyAssignmentElementOfImplCorpusType> {
    __tuple_leaf::<0, variant_3<8, CopyAssignmentElementOfImplCorpusType>>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_i32_0(__t: *mut TupleI32VectorI32) -> *mut vector<i32, allocator<i32>> {
    TupleLeafI32VectorI32::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_module(__t: *mut TupleModule) -> *mut vector<Module, allocator<Module>> {
    TupleLeafModuleModule::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_u8_0(__t: *mut TupleU8U8) -> *mut u8 {
    __tuple_leaf::<0, u8>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_u32_0(__t: *mut TupleU32U32) -> *mut u32 {
    __tuple_leaf::<0, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_u64_0(__t: *mut TupleU64) -> *mut u64 {
    __tuple_leaf::<0, u64>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_usize_0(__t: *mut TupleUsizeUsize) -> *mut usize {
    __tuple_leaf::<0, usize>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_u16_0(__t: *mut TupleU16U16) -> *mut u16 {
    __tuple_leaf::<0, u16>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_module_graph_spec(__t: *mut TupleModuleGraphSpec) -> *mut ModuleGraphSpec {
    __tuple_leaf::<0, ModuleGraphSpec>::get_mut(&raw mut (*__t).__base as *mut __tuple_leaf<0, ModuleGraphSpec>)
}

#[inline]
pub unsafe fn get_mut_independent_heap_type_0_heap_type(__t: *mut TupleHeapTypeIndependentHeapType) -> *mut HeapType {
    __tuple_leaf::<0, HeapType>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_heap_type_0(__t: *mut TupleIndependentHeapTypeHeapType) -> *mut IndependentHeapType {
    __tuple_leaf::<0, IndependentHeapType>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_independent_heap_type_0_independent_heap_type(
    __t: *mut TupleIndependentHeapTypeIndependentHeapType,
) -> *mut IndependentHeapType {
    __tuple_leaf::<0, IndependentHeapType>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_float32_0(__t: *mut TupleWasmOpcode) -> *mut WasmOpcode {
    __tuple_leaf::<0, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_wasm_opcode_0(__t: *mut TupleWasmOpcodeWasmOpcodeSimd128) -> *mut WasmOpcode {
    __tuple_leaf::<0, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_fuzz_test_fuzzer_impl_0(__t: *mut TupleMemberPtr<*mut FuzzTestFuzzerImpl>) -> *mut rt::MemberFn {
    __tuple_leaf::<0, rt::MemberFn>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_u8_optional_10(__t: *mut tuple_16<optional<u8>>) -> *mut optional<u8> {
    __tuple_leaf::<10, optional<u8>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf__________)
}

#[inline]
pub unsafe fn get_mut_u8_optional_11(__t: *mut tuple_16<optional<u8>>) -> *mut optional<u8> {
    __tuple_leaf::<11, optional<u8>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf___________)
}

#[inline]
pub unsafe fn get_mut_u8_optional_12(__t: *mut tuple_16<optional<u8>>) -> *mut optional<u8> {
    __tuple_leaf::<12, optional<u8>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf____________)
}

#[inline]
pub unsafe fn get_mut_u8_optional_13(__t: *mut tuple_16<optional<u8>>) -> *mut optional<u8> {
    __tuple_leaf::<13, optional<u8>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_____________)
}

#[inline]
pub unsafe fn get_mut_u8_optional_14(__t: *mut tuple_16<optional<u8>>) -> *mut optional<u8> {
    __tuple_leaf::<14, optional<u8>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf______________)
}

#[inline]
pub unsafe fn get_mut_u8_optional_15(__t: *mut tuple_16<optional<u8>>) -> *mut optional<u8> {
    __tuple_leaf::<15, optional<u8>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_______________)
}

#[inline]
pub unsafe fn get_mut_bool_1(__t: *mut TupleBoolBool) -> *mut bool {
    __tuple_leaf::<1, bool>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_fuzz_ext_mul_pairwise_op_1(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const FuzzExtMulPairwiseOp {
    __tuple_leaf::<1, *const FuzzExtMulPairwiseOp>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_f64_1(__t: *mut TupleF64F64) -> *mut f64 {
    __tuple_leaf::<1, f64>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_f32_1(__t: *mut TupleF32F32) -> *mut f32 {
    __tuple_leaf::<1, f32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_simd128_1(__t: *mut TupleSimd128Domain) -> *mut Domain<Simd128> {
    __tuple_leaf::<1, Domain<Simd128>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_constructor_of_closure_1_num_type(
    __t: *mut TupleNumTypeAggregateOfImpl,
) -> *mut MapImplSharedFlag {
    __tuple_leaf::<1, MapImplSharedFlag>::get_mut(rt::base_after::<__tuple_leaf<0, AggregateOfImpl_2>, _, _>(
        &raw mut (*__t).__base,
    ))
}

#[inline]
pub unsafe fn get_mut_recursion_group_1(__t: *mut TupleRecursionGroup) -> *mut AggregateOfImplSubType {
    __tuple_leaf::<1, AggregateOfImplSubType>::get_mut(rt::base_after::<__tuple_leaf<0, AggregateOfImplSubType>, _, _>(
        &raw mut (*__t).__base,
    ))
}

#[inline]
pub unsafe fn get_mut_value_1(__t: *mut TupleStringArbitraryImplValue) -> *mut Domain<Value> {
    __tuple_leaf::<1, Domain<Value>>::get_mut(rt::base_after::<__tuple_leaf<0, ArbitraryImplString>, _, _>(
        &raw mut (*__t).__base,
    ))
}

#[inline]
pub unsafe fn get_mut_edge_kind_1(__t: *mut TupleU8ArbitraryImpl) -> *mut ElementOfImpl<EdgeKind> {
    __tuple_leaf::<1, ElementOfImpl<EdgeKind>>::get_mut(rt::base_after::<__tuple_leaf<0, ArbitraryImpl<u8>>, _, _>(
        &raw mut (*__t).__base,
    ))
}

#[inline]
pub unsafe fn get_mut_i32_associative_container_of_impl_1(
    __t: *mut TupleI32SetAssociativeContainerOfImpl,
) -> *mut AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32> {
    TupleLeafI32Set1::get_mut(rt::base_after::<TupleLeafI32Set0, _, _>(&raw mut (*__t).__base))
}

#[inline]
pub unsafe fn get_mut_flag_1(__t: *mut TupleFlagBitFlagCombinationOfImpl) -> *mut BitFlagCombinationOfImpl {
    __tuple_leaf::<1, BitFlagCombinationOfImpl>::get_mut(rt::base_after::<
        __tuple_leaf<0, BitFlagCombinationOfImpl>,
        _,
        _,
    >(&raw mut (*__t).__base))
}

#[inline]
pub unsafe fn get_mut_float32_domain_1(__t: *mut TupleWasmOpcodeElementOfImplFloat32) -> *mut Domain<Float32> {
    __tuple_leaf::<1, Domain<Float32>>::get_mut(rt::base_after::<__tuple_leaf<0, ElementOfImplWasmOpcode>, _, _>(
        &raw mut (*__t).__base,
    ))
}

#[inline]
pub unsafe fn get_mut_i8_element_of_impl_1(__t: *mut TupleI8InRangeImpl) -> *mut ElementOfImpl<i8> {
    __tuple_leaf::<1, ElementOfImpl<i8>>::get_mut(rt::base_after::<__tuple_leaf<0, InRangeImpl<i8>>, _, _>(
        &raw mut (*__t).__base,
    ))
}

#[inline]
pub unsafe fn get_mut_u8_in_range_impl_1(__t: *mut tuple_16<InRangeImpl<u8>>) -> *mut InRangeImpl<u8> {
    __tuple_leaf::<1, InRangeImpl<u8>>::get_mut(rt::base_after::<__tuple_leaf<0, InRangeImpl<u8>>, _, _>(
        &raw mut (*__t).__base,
    ))
}

#[inline]
pub unsafe fn get_mut_constructor_of_closure_1_constructor_of_closure(
    __t: *mut TupleConstructorOfClosure,
) -> *mut MapImplNumType {
    __tuple_leaf::<1, MapImplNumType>::get_mut(rt::base_after::<__tuple_leaf<0, MapImplNumTypeVariant>, _, _>(
        &raw mut (*__t).__base,
    ))
}

#[inline]
pub unsafe fn get_mut_bool_arbitrary_impl_1(__t: *mut TupleConstructorOfClosureOneOfImpl) -> *mut ArbitraryImplBool {
    __tuple_leaf::<1, ArbitraryImplBool>::get_mut(
        rt::base_after::<__tuple_leaf<0, OneOfImplConstructorOfClosure>, _, _>(&raw mut (*__t).__base),
    )
}

#[inline]
pub unsafe fn get_mut_i32_in_range_impl_1(__t: *mut TupleI32VectorSequenceContainerOfImpl) -> *mut InRangeImpl<i32> {
    __tuple_leaf::<1, InRangeImpl<i32>>::get_mut(rt::base_after::<__tuple_leaf<0, SequenceContainerOfImplI32>, _, _>(
        &raw mut (*__t).__base,
    ))
}

#[inline]
pub unsafe fn get_mut_bool_element_of_impl_1(
    __t: *mut TupleSubTypeSequenceContainerOfImpl,
) -> *mut ElementOfImpl<bool, VectorBool> {
    __tuple_leaf::<1, ElementOfImpl<bool, VectorBool>>::get_mut(rt::base_after::<
        __tuple_leaf<0, SequenceContainerOfImplConstructorOfClosureSubType>,
        _,
        _,
    >(&raw mut (*__t).__base))
}

#[inline]
pub unsafe fn get_mut_i64_1(__t: *mut TupleI64) -> *mut i64 {
    __tuple_leaf::<1, i64>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_isize_1(__t: *mut TupleIsize) -> *mut isize {
    __tuple_leaf::<1, isize>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_i16_1(__t: *mut TupleI16I16) -> *mut i16 {
    __tuple_leaf::<1, i16>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_copyable_any_optional_1(
    __t: *mut TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny,
) -> *mut OptionalCopyableAny {
    __tuple_leaf::<1, OptionalCopyableAny>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_bool_optional_1(__t: *mut TupleElementOfImplCorpusTypeOptionalTuple) -> *mut optional<bool> {
    __tuple_leaf::<1, optional<bool>>::get_mut(rt::base_after::<TupleLeafElementOfImplCorpusTypeOptional, _, _>(
        &raw mut (*__t).__base,
    ))
}

#[inline]
pub unsafe fn get_mut_u8_optional_1(__t: *mut tuple_16<optional<u8>>) -> *mut optional<u8> {
    __tuple_leaf::<1, optional<u8>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_i32_set_1(__t: *mut TupleI32Set) -> *mut SetI32Allocator {
    __tuple_leaf::<1, SetI32Allocator>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_string_basic_string_1(__t: *mut TupleStringBasicStringString) -> *mut string {
    __tuple_leaf::<1, string>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_test_body_closure_1(
    __t: *mut TupleThreadStructTestBodyClosure,
) -> *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4 {
    __tuple_leaf::<1, ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4>::get_mut(
        &raw mut (*__t).__base.base___tuple_leaf_,
    )
}

#[inline]
pub unsafe fn get_mut_test_body_closure_1_2(
    __t: *mut TupleThreadStructTestBodyClosure_2,
) -> *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2 {
    __tuple_leaf::<1, ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2>::get_mut(
        &raw mut (*__t).__base.base___tuple_leaf_,
    )
}

#[inline]
pub unsafe fn get_mut_test_body_closure_1_3(
    __t: *mut TupleThreadStructTestBodyClosure_3,
) -> *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3 {
    __tuple_leaf::<1, ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3>::get_mut(
        &raw mut (*__t).__base.base___tuple_leaf_,
    )
}

#[inline]
pub unsafe fn get_mut_test_body_closure_1_4(
    __t: *mut TupleThreadStructTestBodyClosure_4,
) -> *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5 {
    __tuple_leaf::<1, ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5>::get_mut(
        &raw mut (*__t).__base.base___tuple_leaf_,
    )
}

#[inline]
pub unsafe fn get_mut_test_body_closure_1_5(
    __t: *mut TupleThreadStructTestBodyClosure_5,
) -> *mut ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure {
    __tuple_leaf::<1, ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_test_body_closure_1_6(
    __t: *mut TupleThreadStructTestBodyClosure_6,
) -> *mut ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2 {
    __tuple_leaf::<1, ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_member_1(
    __t: *mut TupleThreadStructMemberBindFrontT,
) -> *mut __bind_front_t<*mut RuntimeWatchdog, TupleMemberPtr<*mut RuntimeWatchdog>> {
    TupleLeafMember::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_i32_1(__t: *mut TupleI32VectorI32) -> *mut i32 {
    __tuple_leaf::<1, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_u8_1(__t: *mut TupleU8U8) -> *mut u8 {
    __tuple_leaf::<1, u8>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_u32_1(__t: *mut TupleU32U32) -> *mut u32 {
    __tuple_leaf::<1, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_u64_1(__t: *mut TupleU64) -> *mut u64 {
    __tuple_leaf::<1, u64>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_usize_1(__t: *mut TupleUsizeUsize) -> *mut usize {
    __tuple_leaf::<1, usize>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_u16_1(__t: *mut TupleU16U16) -> *mut u16 {
    __tuple_leaf::<1, u16>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_independent_heap_type_1_heap_type(
    __t: *mut TupleHeapTypeIndependentHeapType,
) -> *mut IndependentHeapType {
    __tuple_leaf::<1, IndependentHeapType>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_heap_type_1(__t: *mut TupleIndependentHeapTypeHeapType) -> *mut HeapType {
    __tuple_leaf::<1, HeapType>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_independent_heap_type_1_independent_heap_type(
    __t: *mut TupleIndependentHeapTypeIndependentHeapType,
) -> *mut IndependentHeapType {
    __tuple_leaf::<1, IndependentHeapType>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_float32_1(__t: *mut TupleWasmOpcode) -> *mut Float32 {
    __tuple_leaf::<1, Float32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_wasm_opcode_1(__t: *mut TupleWasmOpcodeWasmOpcodeSimd128) -> *mut WasmOpcode {
    __tuple_leaf::<1, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_fuzz_test_fuzzer_impl_1(
    __t: *mut TupleMemberPtr<*mut FuzzTestFuzzerImpl>,
) -> *mut *mut FuzzTestFuzzerImpl {
    __tuple_leaf::<1, *mut FuzzTestFuzzerImpl>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_fuzz_ext_mul_pairwise_op_2(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const WasmOpcode {
    __tuple_leaf::<2, *const WasmOpcode>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_mut_u8_optional_2(__t: *mut tuple_16<optional<u8>>) -> *mut optional<u8> {
    __tuple_leaf::<2, optional<u8>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_mut_wasm_opcode_2(__t: *mut TupleWasmOpcodeWasmOpcodeSimd128) -> *mut WasmOpcode {
    __tuple_leaf::<2, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_mut_fuzz_ext_mul_pairwise_op_3(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const u8 {
    __tuple_leaf::<3, *const u8>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_mut_u8_optional_3(__t: *mut tuple_16<optional<u8>>) -> *mut optional<u8> {
    __tuple_leaf::<3, optional<u8>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_mut_wasm_opcode_3(__t: *mut TupleWasmOpcodeWasmOpcodeSimd128) -> *mut WasmOpcode {
    __tuple_leaf::<3, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_mut_fuzz_ext_mul_pairwise_op_4(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const bool {
    __tuple_leaf::<4, *const bool>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_mut_u8_optional_4(__t: *mut tuple_16<optional<u8>>) -> *mut optional<u8> {
    __tuple_leaf::<4, optional<u8>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_mut_wasm_opcode_4(__t: *mut TupleWasmOpcodeWasmOpcodeSimd128) -> *mut array<Simd128, 2> {
    __tuple_leaf::<4, array<Simd128, 2>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_mut_fuzz_ext_mul_pairwise_op_5(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const WasmOpcode {
    __tuple_leaf::<5, *const WasmOpcode>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_mut_u8_optional_5(__t: *mut tuple_16<optional<u8>>) -> *mut optional<u8> {
    __tuple_leaf::<5, optional<u8>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_mut_wasm_opcode_5(__t: *mut TupleWasmOpcodeWasmOpcodeSimd128) -> *mut i32 {
    __tuple_leaf::<5, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_mut_fuzz_ext_mul_pairwise_op_6(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const bool {
    __tuple_leaf::<6, *const bool>::get_mut_2(&raw mut (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_mut_u8_optional_6(__t: *mut tuple_16<optional<u8>>) -> *mut optional<u8> {
    __tuple_leaf::<6, optional<u8>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_mut_wasm_opcode_6(__t: *mut TupleWasmOpcodeWasmOpcodeSimd128) -> *mut u8 {
    __tuple_leaf::<6, u8>::get_mut(&raw mut (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_mut_u8_optional_7(__t: *mut tuple_16<optional<u8>>) -> *mut optional<u8> {
    __tuple_leaf::<7, optional<u8>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_______)
}

#[inline]
pub unsafe fn get_mut_wasm_opcode_7(__t: *mut TupleWasmOpcodeWasmOpcodeSimd128) -> *mut i32 {
    __tuple_leaf::<7, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_______)
}

#[inline]
pub unsafe fn get_mut_u8_optional_8(__t: *mut tuple_16<optional<u8>>) -> *mut optional<u8> {
    __tuple_leaf::<8, optional<u8>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf________)
}

#[inline]
pub unsafe fn get_mut_wasm_opcode_8(__t: *mut TupleWasmOpcodeWasmOpcodeSimd128) -> *mut bool {
    __tuple_leaf::<8, bool>::get_mut(&raw mut (*__t).__base.base___tuple_leaf________)
}

#[inline]
pub unsafe fn get_mut_u8_optional_9(__t: *mut tuple_16<optional<u8>>) -> *mut optional<u8> {
    __tuple_leaf::<9, optional<u8>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_________)
}

#[inline]
pub unsafe fn get_copy_bool_0_bool(__t: *const TupleBoolBool) -> *const bool {
    __tuple_leaf::<0, bool>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_i8_tuple(__t: *const TupleI8) -> *const i8 {
    __tuple_leaf::<0, i8>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_i32_str_0(__t: *const TupleStr) -> *const *const i8 {
    __tuple_leaf::<0, *const i8>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_embedder_stack_state(__t: *const TupleEmbedderStackState) -> *const EmbedderStackState {
    __tuple_leaf::<0, EmbedderStackState>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_gc_config(__t: *const TupleGCConfig) -> *const GCConfig {
    __tuple_leaf::<0, GCConfig>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_f64_tuple(__t: *const TupleF64) -> *const f64 {
    __tuple_leaf::<0, f64>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_f32(__t: *const TupleF32) -> *const f32 {
    __tuple_leaf::<0, f32>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_value_tuple(__t: *const TupleValueDomain) -> *const Domain<Value> {
    __tuple_leaf::<0, Domain<Value>>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_simd128_0(__t: *const TupleSimd128Domain) -> *const Domain<Simd128> {
    __tuple_leaf::<0, Domain<Simd128>>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_constructor_of_closure_0_num_type(
    __t: *const TupleNumTypeAggregateOfImpl,
) -> *const AggregateOfImpl_2 {
    __tuple_leaf::<0, AggregateOfImpl_2>::get(&raw const (*__t).__base as *const __tuple_leaf<0, AggregateOfImpl_2>)
}

#[inline]
pub unsafe fn get_copy_recursion_group_0(__t: *const TupleRecursionGroup) -> *const AggregateOfImplSubType {
    __tuple_leaf::<0, AggregateOfImplSubType>::get(
        &raw const (*__t).__base as *const __tuple_leaf<0, AggregateOfImplSubType>,
    )
}

#[inline]
pub unsafe fn get_copy_bool_tuple(__t: *const TupleBoolArbitraryImpl) -> *const ArbitraryImplBool {
    __tuple_leaf::<0, ArbitraryImplBool>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_f64_arbitrary_impl(__t: *const TupleF64ArbitraryImpl) -> *const ArbitraryImplF64 {
    __tuple_leaf::<0, ArbitraryImplF64>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_value_0(__t: *const TupleStringArbitraryImplValue) -> *const ArbitraryImplString {
    __tuple_leaf::<0, ArbitraryImplString>::get(&raw const (*__t).__base as *const __tuple_leaf<0, ArbitraryImplString>)
}

#[inline]
pub unsafe fn get_copy_string_arbitrary_impl(__t: *const TupleStringArbitraryImplString) -> *const ArbitraryImplString {
    __tuple_leaf::<0, ArbitraryImplString>::get(&raw const (*__t).__base as *const __tuple_leaf<0, ArbitraryImplString>)
}

#[inline]
pub unsafe fn get_copy_edge_kind_0(__t: *const TupleU8ArbitraryImpl) -> *const ArbitraryImpl<u8> {
    __tuple_leaf::<0, ArbitraryImpl<u8>>::get(&raw const (*__t).__base as *const __tuple_leaf<0, ArbitraryImpl<u8>>)
}

#[inline]
pub unsafe fn get_copy_u32_arbitrary_impl(__t: *const TupleU32ArbitraryImpl) -> *const ArbitraryImpl<u32> {
    __tuple_leaf::<0, ArbitraryImpl<u32>>::get(&raw const (*__t).__base as *const __tuple_leaf<0, ArbitraryImpl<u32>>)
}

#[inline]
pub unsafe fn get_copy_string_map(
    __t: *const TupleStringMap,
) -> *const AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue> {
    __tuple_leaf::<0, AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>::get(
        &raw const (*__t).__base
            as *const __tuple_leaf<0, AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>,
    )
}

#[inline]
pub unsafe fn get_copy_i32_set_0(
    __t: *const TupleI32SetAssociativeContainerOfImpl,
) -> *const AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32> {
    TupleLeafI32Set0::get(&raw const (*__t).__base as *const TupleLeafI32Set0)
}

#[inline]
pub unsafe fn get_copy_flag_0(__t: *const TupleFlagBitFlagCombinationOfImpl) -> *const BitFlagCombinationOfImpl {
    __tuple_leaf::<0, BitFlagCombinationOfImpl>::get(
        &raw const (*__t).__base as *const __tuple_leaf<0, BitFlagCombinationOfImpl>,
    )
}

#[inline]
pub unsafe fn get_copy_copyable_any_copyable_any_0(__t: *const TupleCopyableAnyCopyableAny) -> *const CopyableAny {
    __tuple_leaf::<0, CopyableAny>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_copyable_any_tuple(__t: *const TupleCopyableAny) -> *const CopyableAny {
    __tuple_leaf::<0, CopyableAny>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_value_type(__t: *const TupleValueTypeElementOfImpl) -> *const ElementOfImpl<ValueType> {
    __tuple_leaf::<0, ElementOfImpl<ValueType>>::get(
        &raw const (*__t).__base as *const __tuple_leaf<0, ElementOfImpl<ValueType>>,
    )
}

#[inline]
pub unsafe fn get_copy_float32_domain_0(
    __t: *const TupleWasmOpcodeElementOfImplFloat32,
) -> *const ElementOfImplWasmOpcode {
    __tuple_leaf::<0, ElementOfImplWasmOpcode>::get(
        &raw const (*__t).__base as *const __tuple_leaf<0, ElementOfImplWasmOpcode>,
    )
}

#[inline]
pub unsafe fn get_copy_copyable_any_element_of_impl_corpus_type_0(
    __t: *const TupleElementOfImplCorpusTypeCopyableAny,
) -> *const ElementOfImplCorpusType {
    __tuple_leaf::<0, usize>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_u8_0(__t: *const TupleElementOfImplCorpusTypeU8) -> *const ElementOfImplCorpusType {
    __tuple_leaf::<0, usize>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_i8_element_of_impl_0(__t: *const TupleI8InRangeImpl) -> *const InRangeImpl<i8> {
    __tuple_leaf::<0, InRangeImpl<i8>>::get(&raw const (*__t).__base as *const __tuple_leaf<0, InRangeImpl<i8>>)
}

#[inline]
pub unsafe fn get_copy_u8_in_range_impl_0(__t: *const tuple_16<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    __tuple_leaf::<0, InRangeImpl<u8>>::get(&raw const (*__t).__base as *const __tuple_leaf<0, InRangeImpl<u8>>)
}

#[inline]
pub unsafe fn get_copy_constructor_of_closure_0_constructor_of_closure(
    __t: *const TupleConstructorOfClosure,
) -> *const MapImplNumTypeVariant {
    __tuple_leaf::<0, MapImplNumTypeVariant>::get(
        &raw const (*__t).__base as *const __tuple_leaf<0, MapImplNumTypeVariant>,
    )
}

#[inline]
pub unsafe fn get_copy_fn_map_impl(__t: *const TupleFnMapImpl) -> *const MapImplValue {
    __tuple_leaf::<0, MapImplValue>::get(&raw const (*__t).__base as *const __tuple_leaf<0, MapImplValue>)
}

#[inline]
pub unsafe fn get_copy_bool_arbitrary_impl_0(
    __t: *const TupleConstructorOfClosureOneOfImpl,
) -> *const OneOfImplConstructorOfClosure {
    __tuple_leaf::<0, OneOfImplConstructorOfClosure>::get(
        &raw const (*__t).__base as *const __tuple_leaf<0, OneOfImplConstructorOfClosure>,
    )
}

#[inline]
pub unsafe fn get_copy_i32_in_range_impl_0(
    __t: *const TupleI32VectorSequenceContainerOfImpl,
) -> *const SequenceContainerOfImplI32 {
    __tuple_leaf::<0, SequenceContainerOfImplI32>::get(
        &raw const (*__t).__base as *const __tuple_leaf<0, SequenceContainerOfImplI32>,
    )
}

#[inline]
pub unsafe fn get_copy_bool_element_of_impl_0(
    __t: *const TupleSubTypeSequenceContainerOfImpl,
) -> *const SequenceContainerOfImplConstructorOfClosureSubType {
    __tuple_leaf::<0, SequenceContainerOfImplConstructorOfClosureSubType>::get(
        &raw const (*__t).__base as *const __tuple_leaf<0, SequenceContainerOfImplConstructorOfClosureSubType>,
    )
}

#[inline]
pub unsafe fn get_copy_num_type(__t: *const TupleNumTypeVariant) -> *const VariantOfImplNumType {
    __tuple_leaf::<0, VariantOfImplNumType>::get(
        &raw const (*__t).__base as *const __tuple_leaf<0, VariantOfImplNumType>,
    )
}

#[inline]
pub unsafe fn get_copy_i32_i32_0(__t: *const TupleI32I32) -> *const i32 {
    __tuple_leaf::<0, i32>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_test_case_data_0(__t: *const TupleI32TestCaseData) -> *const i32 {
    __tuple_leaf::<0, i32>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_element_of_impl_corpus_type_0_variant(
    __t: *const TupleVariant,
) -> *const list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>> {
    TupleLeafVariantList::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_copyable_any_string_0(__t: *const TupleStringBasicStringCopyableAny) -> *const string {
    __tuple_leaf::<0, string>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_string_basic_string_0(__t: *const TupleStringBasicStringString) -> *const string {
    __tuple_leaf::<0, string>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_string_tuple(__t: *const TupleStringBasicStringI8) -> *const string {
    __tuple_leaf::<0, string>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_tuple_list(__t: *const TupleU8Tuple) -> *const TupleU8ListTupleU8 {
    __tuple_leaf::<0, TupleU8ListTupleU8>::get(&raw const (*__t).__base as *const __tuple_leaf<0, TupleU8ListTupleU8>)
}

#[inline]
pub unsafe fn get_copy_tuple_variant(
    __t: *const TupleElementOfImplCorpusTypeTuple,
) -> *const TupleElementOfImplCorpusTypeVariantVariant {
    __tuple_leaf::<0, TupleElementOfImplCorpusTypeVariantVariant>::get(
        &raw const (*__t).__base as *const __tuple_leaf<0, TupleElementOfImplCorpusTypeVariantVariant>,
    )
}

#[inline]
pub unsafe fn get_copy_element_of_impl_corpus_type_tuple(
    __t: *const TupleElementOfImplCorpusTypeVariant,
) -> *const variant_3<8, CopyAssignmentElementOfImplCorpusType> {
    __tuple_leaf::<0, variant_3<8, CopyAssignmentElementOfImplCorpusType>>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_bool_0_element_of_impl_corpus_type(
    __t: *const TupleElementOfImplCorpusTypeVariantVariant,
) -> *const variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple> {
    __tuple_leaf::<0, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>::get(
        &raw const (*__t).__base as *const __tuple_leaf<0, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
    )
}

#[inline]
pub unsafe fn get_copy_i32_i32_vector_0(__t: *const TupleI32VectorI32) -> *const vector<i32, allocator<i32>> {
    TupleLeafI32VectorI32::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_string_has_substr_matcher_0(
    __t: *const TupleStringHasSubstrMatcher,
) -> *const PolymorphicMatcher<HasSubstrMatcher> {
    __tuple_leaf::<0, PolymorphicMatcher<HasSubstrMatcher>>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_try_abort_result_0(
    __t: *const TupleTryAbortResultEqMatcher,
) -> *const EqMatcher<TryAbortResult> {
    __tuple_leaf::<0, EqMatcher<TryAbortResult>>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_machine_representation_param_generator_0(
    __t: *const TupleMachineRepresentationParamGeneratorMachineRepresentation,
) -> *const ParamGenerator<MachineRepresentation> {
    __tuple_leaf::<0, ParamGenerator<MachineRepresentation>>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_write_barrier_kind_value_array_0(
    __t: *const TupleMachineRepresentationParamGeneratorWriteBarrierKind,
) -> *const ParamGenerator<MachineRepresentation> {
    __tuple_leaf::<0, ParamGenerator<MachineRepresentation>>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_test_case_data_param_generator_0(
    __t: *const TupleI32ValueArray,
) -> *const ValueArray<FlatTuple3<i32>> {
    __tuple_leaf::<0, ValueArray<FlatTuple3<i32>>>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_shared_flag_value_array_0(
    __t: *const TupleIndependentValueTypeSharedFlag,
) -> *const ValueArray<FlatTuple11<IndependentValueType, IndependentHeapType>> {
    TupleLeafIndependentValueTypeIndependentHeapType::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_element_of_impl_corpus_type_0_u8(__t: *const TupleU8ElementOfImplCorpusType) -> *const u8 {
    __tuple_leaf::<0, u8>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_u32_0(__t: *const TupleIsolateU32) -> *const *mut Isolate {
    __tuple_leaf::<0, *mut Isolate>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_fn_function_ref(__t: *const TupleFnFunctionRef) -> *const FunctionRef<unsafe fn(usize) -> bool> {
    __tuple_leaf::<0, FunctionRef<unsafe fn(usize) -> bool>>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_i8_array_0(__t: *const TupleU32FormattedStringPartU32) -> *const FormattedStringPart<u32> {
    __tuple_leaf::<0, FormattedStringPart<u32>>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_machine_representation_tuple_0(
    __t: *const TupleMachineRepresentationMachineRepresentation,
) -> *const MachineRepresentation {
    __tuple_leaf::<0, MachineRepresentation>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_machine_type_0(
    __t: *const TupleMachineRepresentationMachineType,
) -> *const MachineRepresentation {
    __tuple_leaf::<0, MachineRepresentation>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_write_barrier_kind_0(
    __t: *const TupleMachineRepresentationWriteBarrierKind,
) -> *const MachineRepresentation {
    __tuple_leaf::<0, MachineRepresentation>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_i32_parameter_type_0(__t: *const TupleParameterType) -> *const ParameterType {
    __tuple_leaf::<0, ParameterType>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_shared_flag_strong_alias_0(
    __t: *const TupleValueTypeSharedFlagSharedFlagTag,
) -> *const ValueType {
    __tuple_leaf::<0, ValueType>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_float32_0(__t: *const TupleWasmOpcode) -> *const WasmOpcode {
    __tuple_leaf::<0, u32>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_wasm_opcode_0(__t: *const TupleWasmOpcodeWasmOpcodeSimd128) -> *const WasmOpcode {
    __tuple_leaf::<0, u32>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_bool_1_bool(__t: *const TupleBoolBool) -> *const bool {
    __tuple_leaf::<1, bool>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_i32_str_1(__t: *const TupleStr) -> *const i32 {
    __tuple_leaf::<1, i32>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_simd128_1(__t: *const TupleSimd128Domain) -> *const Domain<Simd128> {
    __tuple_leaf::<1, Domain<Simd128>>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_constructor_of_closure_1_num_type(
    __t: *const TupleNumTypeAggregateOfImpl,
) -> *const MapImplSharedFlag {
    __tuple_leaf::<1, MapImplSharedFlag>::get(
        (&raw const (*__t).__base as *const u8).add(size_of::<__tuple_leaf<0, AggregateOfImpl_2>>())
            as *const __tuple_leaf<1, MapImplSharedFlag>,
    )
}

#[inline]
pub unsafe fn get_copy_recursion_group_1(__t: *const TupleRecursionGroup) -> *const AggregateOfImplSubType {
    __tuple_leaf::<1, AggregateOfImplSubType>::get(
        (&raw const (*__t).__base as *const u8).add(size_of::<__tuple_leaf<0, AggregateOfImplSubType>>())
            as *const __tuple_leaf<1, AggregateOfImplSubType>,
    )
}

#[inline]
pub unsafe fn get_copy_value_1(__t: *const TupleStringArbitraryImplValue) -> *const Domain<Value> {
    __tuple_leaf::<1, Domain<Value>>::get(
        (&raw const (*__t).__base as *const u8).add(size_of::<__tuple_leaf<0, ArbitraryImplString>>())
            as *const __tuple_leaf<1, Domain<Value>>,
    )
}

#[inline]
pub unsafe fn get_copy_edge_kind_1(__t: *const TupleU8ArbitraryImpl) -> *const ElementOfImpl<EdgeKind> {
    __tuple_leaf::<1, ElementOfImpl<EdgeKind>>::get(
        (&raw const (*__t).__base as *const u8).add(size_of::<__tuple_leaf<0, ArbitraryImpl<u8>>>())
            as *const __tuple_leaf<1, ElementOfImpl<EdgeKind>>,
    )
}

#[inline]
pub unsafe fn get_copy_i32_set_1(
    __t: *const TupleI32SetAssociativeContainerOfImpl,
) -> *const AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32> {
    TupleLeafI32Set1::get(
        (&raw const (*__t).__base as *const u8).add(size_of::<TupleLeafI32Set0>()) as *const TupleLeafI32Set1
    )
}

#[inline]
pub unsafe fn get_copy_flag_1(__t: *const TupleFlagBitFlagCombinationOfImpl) -> *const BitFlagCombinationOfImpl {
    __tuple_leaf::<1, BitFlagCombinationOfImpl>::get(
        (&raw const (*__t).__base as *const u8).add(size_of::<__tuple_leaf<0, BitFlagCombinationOfImpl>>())
            as *const __tuple_leaf<1, BitFlagCombinationOfImpl>,
    )
}

#[inline]
pub unsafe fn get_copy_copyable_any_copyable_any_1(__t: *const TupleCopyableAnyCopyableAny) -> *const CopyableAny {
    __tuple_leaf::<1, CopyableAny>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_float32_domain_1(__t: *const TupleWasmOpcodeElementOfImplFloat32) -> *const Domain<Float32> {
    __tuple_leaf::<1, Domain<Float32>>::get(
        (&raw const (*__t).__base as *const u8).add(size_of::<__tuple_leaf<0, ElementOfImplWasmOpcode>>())
            as *const __tuple_leaf<1, Domain<Float32>>,
    )
}

#[inline]
pub unsafe fn get_copy_copyable_any_element_of_impl_corpus_type_1(
    __t: *const TupleElementOfImplCorpusTypeCopyableAny,
) -> *const CopyableAny {
    __tuple_leaf::<1, CopyableAny>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_u8_1(__t: *const TupleElementOfImplCorpusTypeU8) -> *const u8 {
    __tuple_leaf::<1, u8>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_i8_element_of_impl_1(__t: *const TupleI8InRangeImpl) -> *const ElementOfImpl<i8> {
    __tuple_leaf::<1, ElementOfImpl<i8>>::get(
        (&raw const (*__t).__base as *const u8).add(size_of::<__tuple_leaf<0, InRangeImpl<i8>>>())
            as *const __tuple_leaf<1, ElementOfImpl<i8>>,
    )
}

#[inline]
pub unsafe fn get_copy_u8_in_range_impl_1(__t: *const tuple_16<InRangeImpl<u8>>) -> *const InRangeImpl<u8> {
    __tuple_leaf::<1, InRangeImpl<u8>>::get(
        (&raw const (*__t).__base as *const u8).add(size_of::<__tuple_leaf<0, InRangeImpl<u8>>>())
            as *const __tuple_leaf<1, InRangeImpl<u8>>,
    )
}

#[inline]
pub unsafe fn get_copy_constructor_of_closure_1_constructor_of_closure(
    __t: *const TupleConstructorOfClosure,
) -> *const MapImplNumType {
    __tuple_leaf::<1, MapImplNumType>::get(
        (&raw const (*__t).__base as *const u8).add(size_of::<__tuple_leaf<0, MapImplNumTypeVariant>>())
            as *const __tuple_leaf<1, MapImplNumType>,
    )
}

#[inline]
pub unsafe fn get_copy_bool_arbitrary_impl_1(
    __t: *const TupleConstructorOfClosureOneOfImpl,
) -> *const ArbitraryImplBool {
    __tuple_leaf::<1, ArbitraryImplBool>::get(
        (&raw const (*__t).__base as *const u8).add(size_of::<__tuple_leaf<0, OneOfImplConstructorOfClosure>>())
            as *const __tuple_leaf<1, ArbitraryImplBool>,
    )
}

#[inline]
pub unsafe fn get_copy_i32_in_range_impl_1(
    __t: *const TupleI32VectorSequenceContainerOfImpl,
) -> *const InRangeImpl<i32> {
    __tuple_leaf::<1, InRangeImpl<i32>>::get(
        (&raw const (*__t).__base as *const u8).add(size_of::<__tuple_leaf<0, SequenceContainerOfImplI32>>())
            as *const __tuple_leaf<1, InRangeImpl<i32>>,
    )
}

#[inline]
pub unsafe fn get_copy_bool_element_of_impl_1(
    __t: *const TupleSubTypeSequenceContainerOfImpl,
) -> *const ElementOfImpl<bool, VectorBool> {
    __tuple_leaf::<1, ElementOfImpl<bool, VectorBool>>::get(
        (&raw const (*__t).__base as *const u8)
            .add(size_of::<__tuple_leaf<0, SequenceContainerOfImplConstructorOfClosureSubType>>())
            as *const __tuple_leaf<1, ElementOfImpl<bool, VectorBool>>,
    )
}

#[inline]
pub unsafe fn get_copy_i32_i32_1(__t: *const TupleI32I32) -> *const i32 {
    __tuple_leaf::<1, i32>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_test_case_data_1(__t: *const TupleI32TestCaseData) -> *const TestCaseData {
    __tuple_leaf::<1, TestCaseData>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_element_of_impl_corpus_type_1_variant(
    __t: *const TupleVariant,
) -> *const ElementOfImplCorpusType {
    __tuple_leaf::<1, usize>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_copyable_any_string_1(__t: *const TupleStringBasicStringCopyableAny) -> *const CopyableAny {
    __tuple_leaf::<1, CopyableAny>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_string_basic_string_1(__t: *const TupleStringBasicStringString) -> *const string {
    __tuple_leaf::<1, string>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_bool_1_element_of_impl_corpus_type(
    __t: *const TupleElementOfImplCorpusTypeVariantVariant,
) -> *const bool {
    __tuple_leaf::<1, bool>::get(
        (&raw const (*__t).__base as *const u8)
            .add(size_of::<__tuple_leaf<0, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>>())
            as *const __tuple_leaf<1, bool>,
    )
}

#[inline]
pub unsafe fn get_copy_i32_i32_vector_1(__t: *const TupleI32VectorI32) -> *const i32 {
    __tuple_leaf::<1, i32>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_string_has_substr_matcher_1(
    __t: *const TupleStringHasSubstrMatcher,
) -> *const PolymorphicMatcher<HasSubstrMatcher> {
    __tuple_leaf::<1, PolymorphicMatcher<HasSubstrMatcher>>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_try_abort_result_1(
    __t: *const TupleTryAbortResultEqMatcher,
) -> *const EqMatcher<TryAbortResult> {
    __tuple_leaf::<1, EqMatcher<TryAbortResult>>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_machine_representation_param_generator_1(
    __t: *const TupleMachineRepresentationParamGeneratorMachineRepresentation,
) -> *const CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind> {
    __tuple_leaf::<1, CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>>::get(
        &raw const (*__t).__base.base___tuple_leaf_,
    )
}

#[inline]
pub unsafe fn get_copy_write_barrier_kind_value_array_1(
    __t: *const TupleMachineRepresentationParamGeneratorWriteBarrierKind,
) -> *const ValueArray<FlatTuple<WriteBarrierKind>> {
    __tuple_leaf::<1, ValueArray<FlatTuple<WriteBarrierKind>>>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_test_case_data_param_generator_1(
    __t: *const TupleI32ValueArray,
) -> *const ParamGenerator<TestCaseData> {
    __tuple_leaf::<1, ParamGenerator<TestCaseData>>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_shared_flag_value_array_1(
    __t: *const TupleIndependentValueTypeSharedFlag,
) -> *const ValueArray<FlatTuple<SharedFlag>> {
    __tuple_leaf::<1, ValueArray<FlatTuple<SharedFlag>>>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_element_of_impl_corpus_type_1_u8(
    __t: *const TupleU8ElementOfImplCorpusType,
) -> *const ElementOfImplCorpusType {
    __tuple_leaf::<1, usize>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_u32_1(__t: *const TupleIsolateU32) -> *const u32 {
    __tuple_leaf::<1, u32>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_i8_array_1(__t: *const TupleU32FormattedStringPartU32) -> *const FormattedStringPartI8<[i8; 5]> {
    __tuple_leaf::<1, FormattedStringPartI8<[i8; 5]>>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_machine_representation_tuple_1(
    __t: *const TupleMachineRepresentationMachineRepresentation,
) -> *const TupleMachineRepresentationWriteBarrierKind {
    __tuple_leaf::<1, TupleMachineRepresentationWriteBarrierKind>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_machine_type_1(__t: *const TupleMachineRepresentationMachineType) -> *const MachineType {
    __tuple_leaf::<1, MachineType>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_write_barrier_kind_1(
    __t: *const TupleMachineRepresentationWriteBarrierKind,
) -> *const WriteBarrierKind {
    __tuple_leaf::<1, WriteBarrierKind>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_i32_parameter_type_1(__t: *const TupleParameterType) -> *const i32 {
    __tuple_leaf::<1, i32>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_shared_flag_strong_alias_1(
    __t: *const TupleValueTypeSharedFlagSharedFlagTag,
) -> *const SharedFlag {
    __tuple_leaf::<1, SharedFlag>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_float32_1(__t: *const TupleWasmOpcode) -> *const Float32 {
    __tuple_leaf::<1, Float32>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_wasm_opcode_1(__t: *const TupleWasmOpcodeWasmOpcodeSimd128) -> *const WasmOpcode {
    __tuple_leaf::<1, u32>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_wasm_opcode_2(__t: *const TupleWasmOpcodeWasmOpcodeSimd128) -> *const WasmOpcode {
    __tuple_leaf::<2, u32>::get(&raw const (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_copy_wasm_opcode_3(__t: *const TupleWasmOpcodeWasmOpcodeSimd128) -> *const WasmOpcode {
    __tuple_leaf::<3, u32>::get(&raw const (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_copy_wasm_opcode_4(__t: *const TupleWasmOpcodeWasmOpcodeSimd128) -> *const array<Simd128, 2> {
    __tuple_leaf::<4, array<Simd128, 2>>::get(&raw const (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_copy_wasm_opcode_5(__t: *const TupleWasmOpcodeWasmOpcodeSimd128) -> *const i32 {
    __tuple_leaf::<5, i32>::get(&raw const (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_copy_wasm_opcode_6(__t: *const TupleWasmOpcodeWasmOpcodeSimd128) -> *const u8 {
    __tuple_leaf::<6, u8>::get(&raw const (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_copy_wasm_opcode_7(__t: *const TupleWasmOpcodeWasmOpcodeSimd128) -> *const i32 {
    __tuple_leaf::<7, i32>::get(&raw const (*__t).__base.base___tuple_leaf_______)
}

#[inline]
pub unsafe fn get_copy_wasm_opcode_8(__t: *const TupleWasmOpcodeWasmOpcodeSimd128) -> *const bool {
    __tuple_leaf::<8, bool>::get(&raw const (*__t).__base.base___tuple_leaf________)
}

#[inline]
pub unsafe fn get_embedder_stack_state(__t: *mut TupleEmbedderStackState) -> *mut EmbedderStackState {
    __tuple_leaf::<0, EmbedderStackState>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_gc_config(__t: *mut TupleGCConfig) -> *mut GCConfig {
    __tuple_leaf::<0, GCConfig>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_f64(__t: *mut TupleF64) -> *mut f64 { __tuple_leaf::<0, f64>::get_mut(&raw mut (*__t).__base.base) }

#[inline]
pub unsafe fn get_usize(__t: *mut tuple_1_4) -> *mut usize {
    __tuple_leaf::<0, usize>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_isolate_0(__t: *mut TupleIsolateU32) -> *mut *mut Isolate {
    __tuple_leaf::<0, *mut Isolate>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_fn(__t: *mut TupleFnFunctionRef) -> *mut FunctionRef<unsafe fn(usize) -> bool> {
    __tuple_leaf::<0, FunctionRef<unsafe fn(usize) -> bool>>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_member_0(__t: *mut TupleMemberPtr<*mut RuntimeWatchdog>) -> *mut rt::MemberFn {
    __tuple_leaf::<0, rt::MemberFn>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_isolate_1(__t: *mut TupleIsolateU32) -> *mut u32 {
    __tuple_leaf::<1, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_member_1(__t: *mut TupleMemberPtr<*mut RuntimeWatchdog>) -> *mut *mut RuntimeWatchdog {
    __tuple_leaf::<1, *mut RuntimeWatchdog>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

// tie

#[inline]
pub unsafe fn tie() -> tuple_0 { rt::zeroed!(tuple_0) }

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
pub unsafe fn make_tuple_string(ret: *mut TupleStringBasicStringI8, __t: *const string) {
    *ret = TupleStringBasicStringI8::from_copy(__t);
}

#[inline]
pub unsafe fn make_tuple_node_matcher(
    ret: *mut TupleNodeMatcherNode,
    __t: *mut Matcher<*mut Node>,
    __t_2: *mut Matcher<*mut Node>,
    __t_3: *mut Matcher<*mut Node>,
    __t_4: *mut Matcher<*mut Node>,
) {
    *ret = TupleNodeMatcherNode::with_4_u_move(__t, __t_2, __t_3, __t_4);
}

#[inline]
pub unsafe fn make_tuple_node(
    __t: *mut Node,
    __t_2: *mut Node,
    __t_3: *mut Node,
    __t_4: *mut Node,
    __t_5: *mut Node,
) -> TupleNodeNode {
    TupleNodeNode::with_5_t(__t, __t_2, __t_3, __t_4, __t_5)
}

#[inline]
pub unsafe fn eq(
    __x: *const tuple_2_2<*const LifetimePosition, *const LifetimePosition>,
    __y: *const tuple_2_2<*const LifetimePosition, *const LifetimePosition>,
) -> bool {
    __tuple_compare_equal_2(__x, __y)
}

#[inline]
pub unsafe fn __apply_tuple_impl_field_type_aggregate_of_impl(
    __f: *mut AggregateOfImplInitClosure<
        ArrayType,
        { RequireCustomCorpusType::Yes as i32 },
        AggregateOfImplConstructorOfClosure,
    >,
    __t: *mut TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>,
    p3: integer_sequence_1,
) -> TupleElementOfImplCorpusTypeTuple {
    __invoke_field_type_aggregate_of_impl(__f, get_mut_aggregate_of_impl::<AggregateOfImplConstructorOfClosure>(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_wasm_opcode_element_of_impl_12(
    ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    __f: *mut AggregateOfImplInitClosureSimd128Array,
    __t: *mut TupleWasmOpcodeElementOfImplSimd128,
    p3: integer_sequence_12,
) {
    __invoke_wasm_opcode_element_of_impl_simd128(
        ret,
        __f,
        get_mut_0_7::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImplU8,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_mut_1_7::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImplU8,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_mut::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImplU8,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            ElementOfImplWasmOpcode,
            2,
            160,
        >(__t),
        get_mut::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImplU8,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            AggregateOfImplSimd128DomainSimd128Domain,
            3,
            240,
        >(__t),
        get_mut::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImplU8,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            AggregateOfImplU8InRangeImplU8,
            4,
            328,
        >(__t),
        get_mut::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImplU8,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            AggregateOfImplU8InRangeImplU8,
            5,
            2560,
        >(__t),
        get_mut::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImplU8,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            AggregateOfImplU8InRangeImplU8,
            6,
            4792,
        >(__t),
        get_mut::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImplU8,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            AggregateOfImplU8InRangeImplU8,
            7,
            7024,
        >(__t),
        get_mut::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImplU8,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            AggregateOfImplU8InRangeImplU8,
            8,
            9256,
        >(__t),
        get_mut::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImplU8,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            AggregateOfImplU8InRangeImplU8,
            9,
            11488,
        >(__t),
        get_mut::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImplU8,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            InRangeImpl<i32>,
            10,
            13720,
        >(__t),
        get_mut::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128DomainSimd128Domain,
            AggregateOfImplU8InRangeImplU8,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            ArbitraryImplBool,
            11,
            13856,
        >(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_wasm_opcode_element_of_impl_9(
    ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    __f: *mut AggregateOfImplInitClosureWasmOpcodeElementOfImpl,
    __t: *mut TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
    p3: integer_sequence_9<usize>,
) {
    __invoke_wasm_opcode_element_of_impl_wasm_opcode(
        ret,
        __f,
        get_mut_0_12::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_mut_1_12::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
        >(__t),
        get_mut_4::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            ElementOfImplWasmOpcode,
            2,
            160,
        >(__t),
        get_mut_4::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            ElementOfImplWasmOpcode,
            3,
            240,
        >(__t),
        get_mut_4::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            AggregateOfImplSimd128,
            4,
            320,
        >(__t),
        get_mut_4::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            OneOfImplI32,
            5,
            392,
        >(__t),
        get_mut_4::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            InRangeImpl<u8>,
            6,
            640,
        >(__t),
        get_mut_4::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            InRangeImpl<i32>,
            7,
            776,
        >(__t),
        get_mut_4::<
            ElementOfImplWasmOpcode,
            AggregateOfImplSimd128,
            OneOfImplI32,
            InRangeImpl<u8>,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            ArbitraryImplBool,
            8,
            912,
        >(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_constructor_of_closure(
    __f: *mut AggregateOfImplInitClosure_2<
        FieldType,
        { RequireCustomCorpusType::Yes as i32 },
        OneOfImplConstructorOfClosure,
        ArbitraryImplBool,
    >,
    __t: *mut TupleConstructorOfClosureOneOfImpl,
    p3: integer_sequence_2<usize>,
) -> TupleElementOfImplCorpusTypeVariantVariant {
    __invoke_constructor_of_closure(__f, get_mut_bool_arbitrary_impl_0(__t), get_mut_bool_arbitrary_impl_1(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_edge_spec(
    ret: *mut TupleU8ListU8,
    __f: *mut AggregateOfImplInitClosureThenExportSpec,
    __t: *mut TupleEdgeSpecSequenceContainerOfImpl,
    p3: integer_sequence_5<usize>,
) {
    __invoke_edge_spec(
        ret,
        __f,
        get_mut_0_14::<
            SequenceContainerOfImplEdgeSpec,
            ElementOfImpl<DefaultExportKind>,
            InRangeImpl<u8>,
            AggregateOfImplU8ArbitraryImpl,
            SequenceContainerOfImplStmtSpec,
        >(__t),
        get_mut_1_14::<
            SequenceContainerOfImplEdgeSpec,
            ElementOfImpl<DefaultExportKind>,
            InRangeImpl<u8>,
            AggregateOfImplU8ArbitraryImpl,
            SequenceContainerOfImplStmtSpec,
        >(__t),
        get_mut_8::<
            SequenceContainerOfImplEdgeSpec,
            ElementOfImpl<DefaultExportKind>,
            InRangeImpl<u8>,
            AggregateOfImplU8ArbitraryImpl,
            SequenceContainerOfImplStmtSpec,
            InRangeImpl<u8>,
            2,
            464,
        >(__t),
        get_mut_8::<
            SequenceContainerOfImplEdgeSpec,
            ElementOfImpl<DefaultExportKind>,
            InRangeImpl<u8>,
            AggregateOfImplU8ArbitraryImpl,
            SequenceContainerOfImplStmtSpec,
            AggregateOfImplU8ArbitraryImpl,
            3,
            600,
        >(__t),
        get_mut_8::<
            SequenceContainerOfImplEdgeSpec,
            ElementOfImpl<DefaultExportKind>,
            InRangeImpl<u8>,
            AggregateOfImplU8ArbitraryImpl,
            SequenceContainerOfImplStmtSpec,
            SequenceContainerOfImplStmtSpec,
            4,
            928,
        >(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_field_type_vector(
    ret: *mut TupleList<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >,
    __f: *mut AggregateOfImplInitClosure<
        StructType,
        { RequireCustomCorpusType::Yes as i32 },
        SequenceContainerOfImplFieldType,
    >,
    __t: *mut TupleVector<SequenceContainerOfImplFieldType>,
    p3: integer_sequence_1,
) {
    __invoke_field_type_vector(
        ret,
        __f,
        get_mut_vector::<FieldType, AggregateOfImplConstructorOfClosure, TupleElementOfImplCorpusTypeVariantVariant>(
            __t,
        ),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_wasm_opcode_element_of_impl_13(
    __f: *mut MapImplInitClosureU8,
    __t: *mut tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>,
    p3: integer_sequence_13,
) -> tuple_13<ElementOfImplCorpusType, u8, bool> {
    __invoke_wasm_opcode_element_of_impl_u8(
        __f,
        get_mut_0_13::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(__t),
        get_mut_1_13::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(__t),
        get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 2, 160>(__t),
        get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 3, 296>(__t),
        get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 4, 432>(__t),
        get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 5, 512>(__t),
        get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 6, 592>(__t),
        get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 7, 728>(__t),
        get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 8, 864>(__t),
        get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 9, 944>(__t),
        get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ArbitraryImplBool, 10, 1080>(__t),
        get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 11, 1136>(
            __t,
        ),
        get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ArbitraryImplBool, 12, 1216>(__t),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_num_type(
    __f: *mut MapImplInitClosure<ConstructorOfClosureValType<VariantOfImplNumType>, VariantOfImplNumType>,
    __t: *mut TupleNumTypeVariant,
    p3: integer_sequence_1,
) -> TupleElementOfImplCorpusTypeVariant {
    __invoke_num_type(__f, get_mut_num_type(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_i32_tuple(
    __f: *mut FixtureDriverTestClosure<SimplifiedLoweringFuzzTest, tuple_1_3>,
    __t: *mut tuple_1_3,
    p3: integer_sequence_1,
) {
    __invoke_i32(__f, get_mut_i32_0_i32_tuple(__t));
}

#[inline]
pub unsafe fn __apply_tuple_impl_module_graph_spec(
    __f: *mut FixtureDriverTestClosure<ModuleGraphFuzzTest, TupleModuleGraphSpec>,
    __t: *mut TupleModuleGraphSpec,
    p3: integer_sequence_1,
) {
    __invoke_module_graph_spec(__f, get_mut_module_graph_spec(__t));
}

#[inline]
pub unsafe fn __apply_tuple_impl_wasm_opcode_tuple_12(
    __f: *mut FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>,
    __t: *mut TupleWasmOpcodeSimd128Simd128,
    p3: integer_sequence_12,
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
        get_mut_0_7::<WasmOpcode, array<Simd128, 4>, array<u8, 16>, i32, bool>(__t),
        get_mut_1_7::<WasmOpcode, array<Simd128, 4>, array<u8, 16>, i32, bool>(__t),
        get_mut::<WasmOpcode, array<Simd128, 4>, array<u8, 16>, i32, bool, WasmOpcode, 2, 8>(__t),
        get_mut::<WasmOpcode, array<Simd128, 4>, array<u8, 16>, i32, bool, array<Simd128, 4>, 3, 16>(__t),
        get_mut::<WasmOpcode, array<Simd128, 4>, array<u8, 16>, i32, bool, array<u8, 16>, 4, 80>(__t),
        get_mut::<WasmOpcode, array<Simd128, 4>, array<u8, 16>, i32, bool, array<u8, 16>, 5, 96>(__t),
        get_mut::<WasmOpcode, array<Simd128, 4>, array<u8, 16>, i32, bool, array<u8, 16>, 6, 112>(__t),
        get_mut::<WasmOpcode, array<Simd128, 4>, array<u8, 16>, i32, bool, array<u8, 16>, 7, 128>(__t),
        get_mut::<WasmOpcode, array<Simd128, 4>, array<u8, 16>, i32, bool, array<u8, 16>, 8, 144>(__t),
        get_mut::<WasmOpcode, array<Simd128, 4>, array<u8, 16>, i32, bool, array<u8, 16>, 9, 160>(__t),
        get_mut::<WasmOpcode, array<Simd128, 4>, array<u8, 16>, i32, bool, i32, 10, 176>(__t),
        get_mut::<WasmOpcode, array<Simd128, 4>, array<u8, 16>, i32, bool, bool, 11, 180>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_wasm_opcode_tuple_9(
    __f: *mut FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>,
    __t: *mut TupleWasmOpcodeWasmOpcodeSimd128,
    p3: integer_sequence_9<usize>,
) {
    __invoke_wasm_opcode_ref(
        __f,
        get_mut_wasm_opcode_0(__t),
        get_mut_wasm_opcode_1(__t),
        get_mut_wasm_opcode_2(__t),
        get_mut_wasm_opcode_3(__t),
        get_mut_wasm_opcode_4(__t),
        get_mut_wasm_opcode_5(__t),
        get_mut_wasm_opcode_6(__t),
        get_mut_wasm_opcode_7(__t),
        get_mut_wasm_opcode_8(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_i32_array(
    ret: *mut IRObject,
    __f: *mut FromCorpusClosure<array<i32, 4>>,
    __t: *const array<i32, 4>,
    p3: integer_sequence_4<usize>,
) {
    __invoke_move_2::<
        IRObject,
        FromCorpusClosure<array<i32, 4>>,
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
    __f: *mut FromCorpusClosure<array<u8, 16>>,
    __t: *const array<u8, 16>,
    p3: integer_sequence_16,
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
pub unsafe fn apply_field_type_aggregate_of_impl(
    __f: *mut AggregateOfImplInitClosure<
        ArrayType,
        { RequireCustomCorpusType::Yes as i32 },
        AggregateOfImplConstructorOfClosure,
    >,
    __t: *mut TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>,
) -> TupleElementOfImplCorpusTypeTuple {
    __apply_tuple_impl_field_type_aggregate_of_impl(__f, __t, rt::zeroed!(integer_sequence_1))
}

#[inline]
pub unsafe fn apply_wasm_opcode_element_of_impl(
    ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    __f: *mut AggregateOfImplInitClosureSimd128Array,
    __t: *mut TupleWasmOpcodeElementOfImplSimd128,
) {
    __apply_tuple_impl_wasm_opcode_element_of_impl_12(ret, __f, __t, rt::zeroed!(integer_sequence_12));
}

#[inline]
pub unsafe fn apply_wasm_opcode_element_of_impl_2(
    ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    __f: *mut AggregateOfImplInitClosureWasmOpcodeElementOfImpl,
    __t: *mut TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
) {
    __apply_tuple_impl_wasm_opcode_element_of_impl_9(ret, __f, __t, rt::zeroed!(integer_sequence_9<usize>));
}

#[inline]
pub unsafe fn apply_constructor_of_closure(
    __f: *mut AggregateOfImplInitClosure_2<
        FieldType,
        { RequireCustomCorpusType::Yes as i32 },
        OneOfImplConstructorOfClosure,
        ArbitraryImplBool,
    >,
    __t: *mut TupleConstructorOfClosureOneOfImpl,
) -> TupleElementOfImplCorpusTypeVariantVariant {
    __apply_tuple_impl_constructor_of_closure(__f, __t, rt::zeroed!(integer_sequence_2<usize>))
}

#[inline]
pub unsafe fn apply_edge_spec(
    ret: *mut TupleU8ListU8,
    __f: *mut AggregateOfImplInitClosureThenExportSpec,
    __t: *mut TupleEdgeSpecSequenceContainerOfImpl,
) {
    __apply_tuple_impl_edge_spec(ret, __f, __t, rt::zeroed!(integer_sequence_5<usize>));
}

#[inline]
pub unsafe fn apply_field_type_vector(
    ret: *mut TupleList<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >,
    __f: *mut AggregateOfImplInitClosure<
        StructType,
        { RequireCustomCorpusType::Yes as i32 },
        SequenceContainerOfImplFieldType,
    >,
    __t: *mut TupleVector<SequenceContainerOfImplFieldType>,
) {
    __apply_tuple_impl_field_type_vector(ret, __f, __t, rt::zeroed!(integer_sequence_1));
}

#[inline]
pub unsafe fn apply_wasm_opcode_element_of_impl_3(
    __f: *mut MapImplInitClosureU8,
    __t: *mut tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>,
) -> tuple_13<ElementOfImplCorpusType, u8, bool> {
    __apply_tuple_impl_wasm_opcode_element_of_impl_13(__f, __t, rt::zeroed!(integer_sequence_13))
}

#[inline]
pub unsafe fn apply_num_type(
    __f: *mut MapImplInitClosure<ConstructorOfClosureValType<VariantOfImplNumType>, VariantOfImplNumType>,
    __t: *mut TupleNumTypeVariant,
) -> TupleElementOfImplCorpusTypeVariant {
    __apply_tuple_impl_num_type(__f, __t, rt::zeroed!(integer_sequence_1))
}

#[inline]
pub unsafe fn apply_i32_tuple(
    __f: *mut FixtureDriverTestClosure<SimplifiedLoweringFuzzTest, tuple_1_3>,
    __t: *mut tuple_1_3,
) {
    __apply_tuple_impl_i32_tuple(__f, __t, rt::zeroed!(integer_sequence_1));
}

#[inline]
pub unsafe fn apply_module_graph_spec(
    __f: *mut FixtureDriverTestClosure<ModuleGraphFuzzTest, TupleModuleGraphSpec>,
    __t: *mut TupleModuleGraphSpec,
) {
    __apply_tuple_impl_module_graph_spec(__f, __t, rt::zeroed!(integer_sequence_1));
}

#[inline]
pub unsafe fn apply_wasm_opcode_tuple(
    __f: *mut FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>,
    __t: *mut TupleWasmOpcodeWasmOpcodeSimd128,
) {
    __apply_tuple_impl_wasm_opcode_tuple_9(__f, __t, rt::zeroed!(integer_sequence_9<usize>));
}

#[inline]
pub unsafe fn apply_i32_array(
    ret: *mut IRObject,
    __f: *mut FromCorpusClosure<array<i32, 4>>,
    __t: *const array<i32, 4>,
) {
    __apply_tuple_impl_i32_array(ret, __f, __t, rt::zeroed!(integer_sequence_4<usize>));
}

#[inline]
pub unsafe fn apply_u8(ret: *mut IRObject, __f: *mut FromCorpusClosure<array<u8, 16>>, __t: *const array<u8, 16>) {
    __apply_tuple_impl_u8(ret, __f, __t, rt::zeroed!(integer_sequence_16));
}
