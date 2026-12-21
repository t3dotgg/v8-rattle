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

use std::marker::PhantomData;
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, EdgeKind, ModuleGraphSpec, OpKind, ThenSettleKind,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_platform::Task;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::absl::random::internal::uniform_helper::IntervalClosedClosedTag;
use crate::lib::array::{array, get_value};
use crate::lib::filesystem::path;
use crate::lib::functional::__bind_front_t;
use crate::lib::future::__async_assoc_state;
use crate::lib::json::value::Value;
use crate::lib::list::{ListElementOfImplCorpusType, list};
use crate::lib::map::MapValueString;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{
    OptionalCopyableAny, OptionalCopyableAnyTupleCopyableAny, OptionalCopyableAnyTupleCopyableAnyCopyableAny,
    OptionalCopyableAnyTupleCopyableAnyCopyableAny_2, OptionalElementOfImplCorpusTypeList,
    OptionalElementOfImplCorpusTypeListU8, OptionalElementOfImplCorpusTypeVariantI32, OptionalI32Vector,
    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant, OptionalStringBasicString, OptionalU8ListTuple,
    OptionalU8Vector, optional, optional_2, optional_3,
};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::string;
use crate::lib::thread::__thread_struct;
use crate::lib::tuple::{
    TupleArray, TupleCatU32, TupleCopyableAnyOptional, TupleCopyableAnyTupleCopyableAny,
    TupleEdgeSpecSequenceContainerOfImpl, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
    TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
    TupleElementOfImplCorpusTypeOptionalTuple, TupleElementOfImplCorpusTypeVariantList, TupleFormattedStringPart,
    TupleFuzzExtMulPairwiseOp, TupleI32I32U8, TupleI32I32U8Allocator, TupleI32OptionalI32Optional, TupleI8ArrayI8,
    TupleImplBoolElementOfImplCorpusType, TupleImplBoolOptional, TupleImplCopyableAnyCopyableAny,
    TupleImplCopyableAnyOptional, TupleImplCopyableAnyTupleCopyableAny, TupleImplCopyableAnyTupleOptional,
    TupleImplDefaultExportKindElementOfImpl, TupleImplElementOfImplCorpusTypeCopyableAnyCopyableAny,
    TupleImplElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
    TupleImplElementOfImplCorpusTypeOptionalCopyableAnyTuple,
    TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeOptional,
    TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeTuple, TupleImplElementOfImplCorpusTypeTuple_2,
    TupleImplElementOfImplCorpusTypeU8CopyableAny, TupleImplF64, TupleImplFnFlagAndName,
    TupleImplFuzzExtMulPairwiseTreeDomain, TupleImplFuzzExtMulPairwiseTreeSimd128, TupleImplI32ArbitraryImplBool,
    TupleImplI32I32Allocator, TupleImplI32OptionalBool, TupleImplI32OptionalUsize, TupleImplI32Set, TupleImplI32U8,
    TupleImplI32_4U8, TupleImplI8ArrayU32, TupleImplMember, TupleImplMemberBindFrontT, TupleImplNodeMatcherNode,
    TupleImplObjectMatcher, TupleImplOpKindThenSettleKind, TupleImplSharedFlagValueArray,
    TupleImplSimd128AggregateOfImpl, TupleImplSimd128ArraySimd128, TupleImplSimd128DomainUsize,
    TupleImplSourceLocationMatcherTask, TupleImplStringHasSubstrMatcher, TupleImplTestBodyClosure,
    TupleImplTestBodyClosure_2, TupleImplTestBodyClosure_3, TupleImplTestBodyClosure_4, TupleImplTestBodyClosure_5,
    TupleImplTestBodyClosure_6, TupleImplTestCaseData, TupleImplUsize, TupleImplUsize_2,
    TupleImplWasmOpcodeElementOfImplFuzzBinopOp, TupleImplWasmOpcodeElementOfImplSimd128,
    TupleImplWasmOpcodeElementOfImplWasmOpcode, TupleImplWasmOpcodeFuzzBinopOp, TupleImplWasmOpcodeU8ArraySimd128,
    TupleImplWasmOpcodeU8Simd128, TupleImplWriteBarrierKind, TupleLeafCopyableAnyTuple0CopyableAny,
    TupleLeafCopyableAnyTuple1CopyableAny, TupleLeafCopyableAnyTuple3CopyableAny,
    TupleLeafElementOfImplCorpusTypeOptional, TupleLeafElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    TupleLeafElementOfImplCorpusTypeVariant2, TupleLeafElementOfImplCorpusTypeVariant5ElementOfImplCorpusType,
    TupleLeafFuzzBinopOpFilterImpl, TupleLeafFuzzBinopOpFuzzBinopOp, TupleLeafI32Set0, TupleLeafI32Set1,
    TupleLeafI32VectorI32, TupleLeafIndependentValueTypeIndependentHeapType, TupleLeafModuleModule, TupleLeafTask,
    TupleLeafTaskMatcher, TupleLeafThreadStruct, TupleLeafTrue, TupleLeafU8ListU8, TupleLeafU8Optional4,
    TupleLeafU8Optional5, TupleLeafU8Optional6, TupleLeafU8Optional7, TupleLeafU8Optional8, TupleLeafU8Optional9,
    TupleLeafU8_2U8, TupleLeafVariantTuple, TupleMatcher, TupleMatcherMatcher, TupleMember, TupleNode,
    TupleNodeMatcherNode, TupleOptional, TupleOptionalOptional, TupleOptionalOptional_2, TupleParamGenerator,
    TupleSimd128ArraySimd128, TupleStringEndsWithMatcher, TupleTask, TupleThreadStructMember, TupleTuple,
    TupleU32FormattedStringPart, TupleU32FormattedStringPartUsizeMove, TupleU8ListTupleU8, TupleU8ListU8,
    TupleU8Optional, TupleUsize, TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeElementOfImplSimd128,
    TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, __forward_args, __from_tuple, __tuple_cat,
    __tuple_compare_equal, __tuple_impl, __tuple_impl_10, __tuple_impl_3, __tuple_impl_3_2, __tuple_impl_6,
    __tuple_impl_9, __tuple_leaf, forward_as_tuple_with_2_args_2, forward_as_tuple_with_3_args,
    forward_as_tuple_with_arg, get_copy_0, get_copy_0_2, get_copy_0_tuple, get_copy_1, get_copy_1_2, get_copy_1_tuple,
    get_copy_2_2, get_copy_2_tuple, get_copy_3_2, get_copy_formatted_string_part_tuple, get_copy_i8,
    get_formatted_string_part, get_i8, get_mut, get_mut_0, get_mut_0_11, get_mut_0_12, get_mut_0_13, get_mut_0_2,
    get_mut_0_7, get_mut_0_tuple, get_mut_0_tuple_3, get_mut_1, get_mut_1_12, get_mut_1_13, get_mut_1_2, get_mut_1_6,
    get_mut_1_8, get_mut_1_tuple, get_mut_1_tuple_3, get_mut_2, get_mut_2_2, get_mut_2_tuple, get_mut_3_tuple,
    get_mut_4, get_mut_5, get_mut_tuple_ref, get_mut_tuple_ref_2, tuple, tuple_0, tuple_1, tuple_13, tuple_16,
    tuple_1_3, tuple_2, tuple_4,
};
use crate::lib::type_traits::{__invoke_fn, __invoke_from_corpus_closure_i32, __invoke_test_closure_ref_ref};
use crate::lib::utility::{
    __integer_sequence, __integer_sequence_0, __integer_sequence_2, integer_sequence_1, integer_sequence_3,
    integer_sequence_4, integer_sequence_5, integer_sequence_9,
};
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple, UnionElementOfImplCorpusTypeI32,
    UnionElementOfImplCorpusTypeU32, VariantElementOfImplCorpusType, __traits_2, variant_2, variant_3,
};
use crate::lib::vector::vector;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::string_format::{FormattedStringPart, FormattedStringPartI8};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::register_allocator::LifetimePosition;
use crate::src::compiler::node::Node;
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::tuple::{TupleI32I32, TupleU16U16, TupleU32U32};
use crate::src::copies::lib::utility::{integer_sequence_12, integer_sequence_16};
use crate::src::copies::lib::vector::VectorBool;
use crate::src::handles::handles::Handle;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::objects::objects;
use crate::src::objects::smi::Smi;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{HeapType, IndependentHeapType, IndependentValueType, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::api::api_wasm_unittest::{
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4,
};
use crate::test_::unittests::compiler::js_operator_unittest;
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::lib::type_traits;
use crate::test_::unittests::copies::lib::type_traits::{
    __invoke_from_corpus_closure_u8, __invoke_init_closure_simd128, __invoke_init_closure_stmt_spec,
    __invoke_init_closure_u8_array, __invoke_init_closure_wasm_opcode, __invoke_test_closure_simd128,
    __invoke_test_closure_wasm_opcode, __invoke_to_corpus_closure_i32_2,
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
    OneOfImplConstructorOfClosure, OneOfImplFlag, OneOfImplI32, OneOfImplI8, OneOfImplU32,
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
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplSimd128, AggregateOfImplSimd128DomainSimd128, AggregateOfImplSimd128DomainSimd128Domain,
    AggregateOfImplStringValue, AggregateOfImplSubType, AggregateOfImplU8ArbitraryImpl, AggregateOfImpl_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, SequenceContainerOfImplConstructorOfClosureSubType, SequenceContainerOfImplEdgeSpec,
    SequenceContainerOfImplI32, SequenceContainerOfImplStmtSpec,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplInitClosureU8, MapImplNumType, MapImplNumTypeVariant, MapImplSharedFlag, MapImplValue, MapImplWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::FixtureDriverTestClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::RuntimeWatchdog;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{
    FromCorpusClosure, IRObject, IRObjectToCorpusClosure,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    EqMatcher, Matcher, PolymorphicMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    FlatTuple, FlatTuple11, FlatTuple3, FlatTuple4,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductHolder, CartesianProductHolderBool, ParamGenerator, TestParamInfo, ValueArray,
};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __tuple_compare_equal_1(
    __x: Ptr<tuple_2<Ptr<LifetimePosition>, Ptr<LifetimePosition>>>,
    __y: Ptr<tuple_2<Ptr<LifetimePosition>, Ptr<LifetimePosition>>>,
) -> bool {
    __tuple_compare_equal(__x, __y) && (*get_copy_0(__x)).eq(*get_copy_0(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_2(
    __x: Ptr<tuple_2<Ptr<LifetimePosition>, Ptr<LifetimePosition>>>,
    __y: Ptr<tuple_2<Ptr<LifetimePosition>, Ptr<LifetimePosition>>>,
) -> bool {
    __tuple_compare_equal_1(__x, __y) && (*get_copy_1(__x)).eq(*get_copy_1(__y))
}

impl __tuple_leaf<0, ArbitraryImplF64> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn with_value_f64(__t: Ptr<ArbitraryImplF64>) -> Self {
        Self { __value: ArbitraryImplF64::new_move(__t) }
    }

    #[inline]
    pub unsafe fn new_move_f64(__t: Ptr<Self>) -> Self { Self { __value: ArbitraryImplF64::new_move(__t.__value.p()) } }
}

impl __tuple_leaf<0, ArbitraryImplString> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<ArbitraryImplString>) { self.__value.construct_move(__t); }

    #[inline]
    pub unsafe fn construct_copy(&self, __t: Ptr<Self>) { self.__value.construct_copy(__t.__value.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, __t: Ptr<Self>) { self.__value.construct_move(__t.__value.p()); }
}

impl __tuple_leaf<0, ElementOfImplGenericKind> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<ElementOfImplGenericKind>) {
        self.m().__value = ElementOfImplGenericKind::new_move(__t);
    }

    #[inline]
    pub unsafe fn new_move_generic_kind(__t: Ptr<Self>) -> Self {
        Self { __value: ElementOfImplGenericKind::new_move(__t.__value.p()) }
    }
}

impl __tuple_leaf<0, OneOfImplFlag> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<OneOfImplFlag>) { self.__value.construct_move(__t); }

    #[inline]
    pub unsafe fn construct_copy(&self, __t: Ptr<Self>) { self.__value.construct_copy(__t.__value.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, __t: Ptr<Self>) { self.__value.construct_move(__t.__value.p()); }
}

impl __tuple_leaf<0, OneOfImplI8> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<OneOfImplI8>) { self.__value.construct_move(__t); }

    #[inline]
    pub unsafe fn construct_copy(&self, __t: Ptr<Self>) { self.__value.construct_copy(__t.__value.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, __t: Ptr<Self>) { self.__value.construct_move(__t.__value.p()); }
}

impl __tuple_leaf<0, OneOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<OneOfImplConstructorOfClosure>) {
        self.__value.construct_move(__t);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, __t: Ptr<Self>) { self.__value.construct_copy(__t.__value.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, __t: Ptr<Self>) { self.__value.construct_move(__t.__value.p()); }
}

impl __tuple_leaf<0, VariantOfImplGenericKind> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<VariantOfImplGenericKind>) { self.__value.construct_move(__t); }

    #[inline]
    pub unsafe fn construct_copy(&self, __t: Ptr<Self>) { self.__value.construct_copy(__t.__value.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, __t: Ptr<Self>) { self.__value.construct_move(__t.__value.p()); }
}

impl __tuple_leaf<0, VariantOfImplFunctionType> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<VariantOfImplFunctionType>) { self.__value.construct_move(__t); }

    #[inline]
    pub unsafe fn construct_copy(&self, __t: Ptr<Self>) { self.__value.construct_copy(__t.__value.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, __t: Ptr<Self>) { self.__value.construct_move(__t.__value.p()); }
}

impl __tuple_leaf<0, VariantOfImplNumType> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<VariantOfImplNumType>) { self.__value.construct_move(__t); }

    #[inline]
    pub unsafe fn construct_copy(&self, __t: Ptr<Self>) { self.__value.construct_copy(__t.__value.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, __t: Ptr<Self>) { self.__value.construct_move(__t.__value.p()); }
}

impl __tuple_leaf<0, ASTNode> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<ASTNode>) { self.__value.construct_move(__t); }

    #[inline]
    pub unsafe fn construct_copy(&self, __t: Ptr<Self>) { self.__value.construct_copy(__t.__value.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, __t: Ptr<Self>) { self.__value.construct_move(__t.__value.p()); }
}

impl __tuple_leaf<0, InGrammarImpl> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn new_copy_pattern_node(__t: Ptr<Self>) -> Self {
        Self { __value: InGrammarImpl::new_copy(__t.__value.p()) }
    }
}

impl __tuple_leaf<0, TupleCopyableAny> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn with_value_copyable_any(__t: Ptr<TupleCopyableAny>) -> Self {
        Self { __value: TupleCopyableAny::new_move(__t) }
    }

    #[inline]
    pub unsafe fn new_move_copyable_any(__t: Ptr<Self>) -> Self {
        Self { __value: TupleCopyableAny::new_move(__t.__value.p()) }
    }
}

impl __tuple_leaf<0, VariantElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<VariantElementOfImplCorpusType>) {
        self.__value.construct_move(__t);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, __t: Ptr<Self>) { self.__value.construct_copy(__t.__value.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, __t: Ptr<Self>) { self.__value.construct_move(__t.__value.p()); }
}

impl TupleLeafModuleModule {
    #[inline]
    pub unsafe fn destroy_0(&self) { self.__value.destroy_2(); }
}

impl __tuple_leaf<0, ModuleGraphSpec> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }
}

impl __tuple_leaf<1, MapImplSharedFlag> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<MapImplSharedFlag>) { self.__value.construct_move(__t); }

    #[inline]
    pub unsafe fn construct_copy(&self, __t: Ptr<Self>) { self.__value.construct_copy(__t.__value.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, __t: Ptr<Self>) { self.__value.construct_move(__t.__value.p()); }
}

impl __tuple_leaf<1, OptionalElementOfImplCorpusTypeList> {
    #[inline]
    pub unsafe fn destroy_1(&self) { self.__value.destroy_element_of_impl_corpus_type(); }
}

impl __tuple_leaf<2, MapImplWasmOpcode> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<MapImplWasmOpcode>) { self.__value.construct_move(__t); }

    #[inline]
    pub unsafe fn construct_copy(&self, __t: Ptr<Self>) { self.__value.construct_copy(__t.__value.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, __t: Ptr<Self>) { self.__value.construct_move(__t.__value.p()); }
}

impl __tuple_leaf<2, OneOfImplU32> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<OneOfImplU32>) { self.__value.construct_move(__t); }

    #[inline]
    pub unsafe fn construct_copy(&self, __t: Ptr<Self>) { self.__value.construct_copy(__t.__value.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, __t: Ptr<Self>) { self.__value.construct_move(__t.__value.p()); }
}

impl TupleLeafFuzzBinopOpFilterImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>) {
        self.__value.construct_move(__t);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, __t: Ptr<Self>) { self.__value.construct_copy(__t.__value.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, __t: Ptr<Self>) { self.__value.construct_move(__t.__value.p()); }
}

impl __tuple_leaf<4, TupleCopyableAnyCopyableAny> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn with_value_copyable_any(__t: Ptr<TupleCopyableAnyCopyableAny>) -> Self {
        Self { __value: TupleCopyableAnyCopyableAny::new_move(__t) }
    }

    #[inline]
    pub unsafe fn new_move_copyable_any(__t: Ptr<Self>) -> Self {
        Self { __value: TupleCopyableAnyCopyableAny::new_move(__t.__value.p()) }
    }
}

impl __tuple_leaf<5, OneOfImplI32> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<OneOfImplI32>) { self.__value.construct_move(__t); }

    #[inline]
    pub unsafe fn construct_copy(&self, __t: Ptr<Self>) { self.__value.construct_copy(__t.__value.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, __t: Ptr<Self>) { self.__value.construct_move(__t.__value.p()); }
}

impl __tuple_leaf<0, TupleU8ListTupleU8> {
    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<TupleU8ListTupleU8>) { self.__value.construct_move(__t); }

    #[inline]
    pub unsafe fn construct_copy(&self, __t: Ptr<Self>) { self.__value.construct_copy(__t.__value.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, __t: Ptr<Self>) { self.__value.construct_move(__t.__value.p()); }
}

impl TupleLeafTaskMatcher {
    #[inline]
    pub unsafe fn with_value_task(__t: Ptr<Matcher<unique_ptr<Task, default_delete<Task>>>>) -> Self {
        Self { __value: <Matcher<unique_ptr<Task, default_delete<Task>>>>::new_move(__t) }
    }
}

impl __tuple_leaf<0, Matcher<usize>> {
    #[inline]
    pub unsafe fn with_value_usize(__t: Ptr<Matcher<usize>>) -> Self {
        Self { __value: <Matcher<usize>>::new_move(__t) }
    }
}

impl __tuple_leaf<1, Matcher<Ptr<SourceLocation>, SourceLocation>> {
    #[inline]
    pub unsafe fn with_value_source_location(__t: Ptr<Matcher<Ptr<SourceLocation>, SourceLocation>>) -> Self {
        Self { __value: Matcher::<Ptr<SourceLocation>, SourceLocation>::new_move(__t) }
    }
}

impl __tuple_leaf<1, Matcher<Local<Object>>> {
    #[inline]
    pub unsafe fn with_value_object(__t: Ptr<Matcher<Local<Object>>>) -> Self {
        Self { __value: <Matcher<Local<Object>>>::new_move(__t) }
    }
}

impl __tuple_leaf<1, CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>> {
    #[inline]
    pub unsafe fn with_value_machine_representation(
        __t: Ptr<CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>>,
    ) -> Self {
        Self {
            __value: CartesianProductHolder::<TupleMachineRepresentationParamGeneratorWriteBarrierKind>::new_copy(__t),
        }
    }
}

impl __tuple_leaf<1, ParamGenerator<TupleMachineRepresentationWriteBarrierKind>> {
    #[inline]
    pub unsafe fn with_value_machine_representation(
        __t: Ptr<CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>>,
    ) -> Self {
        let mut this = Self { __value: rt::room!(ParamGenerator<TupleMachineRepresentationWriteBarrierKind>) };
        __t.to_param_generator::<MachineRepresentation, WriteBarrierKind, _>(this.__value.p());
        this
    }
}

impl __tuple_leaf<0, Matcher<GCConfig>> {
    #[inline]
    pub unsafe fn new_copy_gc_config(__t: Ptr<Self>) -> Self {
        Self { __value: <Matcher<GCConfig>>::new_copy(__t.__value.p()) }
    }
}

impl __tuple_leaf<0, Matcher<f64>> {
    #[inline]
    pub unsafe fn new_copy_f64(__t: Ptr<Self>) -> Self { Self { __value: <Matcher<f64>>::new_copy(__t.__value.p()) } }
}

impl __tuple_leaf<0, Matcher<Ptr<Isolate>>> {
    #[inline]
    pub unsafe fn new_copy_isolate(__t: Ptr<Self>) -> Self {
        Self { __value: <Matcher<Ptr<Isolate>>>::new_copy(__t.__value.p()) }
    }
}

impl __tuple_leaf<1, ElementOfImpl<bool, VectorBool>> {
    #[inline]
    pub unsafe fn construct_copy(&self, __t: Ptr<Self>) { self.__value.construct_copy(__t.__value.p()); }
}

impl TupleLeafCopyableAnyTuple1CopyableAny {
    #[inline]
    pub unsafe fn new_copy_copyable_any(__t: Ptr<Self>) -> Self { Self { __value: tuple::new_copy(__t.__value.p()) } }
}

impl __tuple_leaf<1, Matcher<u32>> {
    #[inline]
    pub unsafe fn new_copy_u32(__t: Ptr<Self>) -> Self { Self { __value: <Matcher<u32>>::new_copy(__t.__value.p()) } }
}

impl __tuple_leaf<1, Matcher<Local<SharedArrayBuffer>>> {
    #[inline]
    pub unsafe fn new_copy_shared_array_buffer(__t: Ptr<Self>) -> Self {
        Self { __value: <Matcher<Local<SharedArrayBuffer>>>::new_copy(__t.__value.p()) }
    }
}

impl __tuple_impl_9<InRangeImpl<u8>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.base___tuple_leaf_______________.destroy();
        self.base___tuple_leaf______________.destroy();
        self.base___tuple_leaf_____________.destroy();
        self.base___tuple_leaf____________.destroy();
        self.base___tuple_leaf___________.destroy();
        self.base___tuple_leaf__________.destroy();
        self.base___tuple_leaf_________.destroy();
        self.base___tuple_leaf________.destroy();
        self.base___tuple_leaf_______.destroy();
        self.base___tuple_leaf______.destroy();
        self.base___tuple_leaf_____.destroy();
        self.base___tuple_leaf____.destroy();
        self.base___tuple_leaf___.destroy();
        self.base___tuple_leaf__.destroy();
        rt::base_after!(self.p(), __tuple_leaf<0, InRangeImpl<u8>>, __tuple_leaf<1, InRangeImpl<u8>>).destroy();
        __tuple_leaf::<0, InRangeImpl<u8>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: __forward_args,
        __args: Ptr<InRangeImpl<u8>>,
        __args_2: Ptr<InRangeImpl<u8>>,
        __args_3: Ptr<InRangeImpl<u8>>,
        __args_4: Ptr<InRangeImpl<u8>>,
        __args_5: Ptr<InRangeImpl<u8>>,
        __args_6: Ptr<InRangeImpl<u8>>,
        __args_7: Ptr<InRangeImpl<u8>>,
        __args_8: Ptr<InRangeImpl<u8>>,
        __args_9: Ptr<InRangeImpl<u8>>,
        __args_10: Ptr<InRangeImpl<u8>>,
        __args_11: Ptr<InRangeImpl<u8>>,
        __args_12: Ptr<InRangeImpl<u8>>,
        __args_13: Ptr<InRangeImpl<u8>>,
        __args_14: Ptr<InRangeImpl<u8>>,
        __args_15: Ptr<InRangeImpl<u8>>,
        __args_16: Ptr<InRangeImpl<u8>>,
    ) {
        __tuple_leaf::<0, InRangeImpl<u8>>::construct_with_move(self, __args);
        rt::base_after!(self.p(), __tuple_leaf<0, InRangeImpl<u8>>, __tuple_leaf<1, InRangeImpl<u8>>)
            .construct_with_move(__args_2);
        self.base___tuple_leaf__.construct_with_move(__args_3);
        self.base___tuple_leaf___.construct_with_move(__args_4);
        self.base___tuple_leaf____.construct_with_move(__args_5);
        self.base___tuple_leaf_____.construct_with_move(__args_6);
        self.base___tuple_leaf______.construct_with_move(__args_7);
        self.base___tuple_leaf_______.construct_with_move(__args_8);
        self.base___tuple_leaf________.construct_with_move(__args_9);
        self.base___tuple_leaf_________.construct_with_move(__args_10);
        self.base___tuple_leaf__________.construct_with_move(__args_11);
        self.base___tuple_leaf___________.construct_with_move(__args_12);
        self.base___tuple_leaf____________.construct_with_move(__args_13);
        self.base___tuple_leaf_____________.construct_with_move(__args_14);
        self.base___tuple_leaf______________.construct_with_move(__args_15);
        self.base___tuple_leaf_______________.construct_with_move(__args_16);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        __tuple_leaf::<0, InRangeImpl<u8>>::construct_copy(self, other.cast());
        rt::base_after!(self.p(), __tuple_leaf<0, InRangeImpl<u8>>, __tuple_leaf<1, InRangeImpl<u8>>)
            .construct_copy(other.cast::<u8>().add(size_of::<__tuple_leaf<0, InRangeImpl<u8>>>()).cast());
        self.base___tuple_leaf__.construct_copy(other.base___tuple_leaf__.p());
        self.base___tuple_leaf___.construct_copy(other.base___tuple_leaf___.p());
        self.base___tuple_leaf____.construct_copy(other.base___tuple_leaf____.p());
        self.base___tuple_leaf_____.construct_copy(other.base___tuple_leaf_____.p());
        self.base___tuple_leaf______.construct_copy(other.base___tuple_leaf______.p());
        self.base___tuple_leaf_______.construct_copy(other.base___tuple_leaf_______.p());
        self.base___tuple_leaf________.construct_copy(other.base___tuple_leaf________.p());
        self.base___tuple_leaf_________.construct_copy(other.base___tuple_leaf_________.p());
        self.base___tuple_leaf__________.construct_copy(other.base___tuple_leaf__________.p());
        self.base___tuple_leaf___________.construct_copy(other.base___tuple_leaf___________.p());
        self.base___tuple_leaf____________.construct_copy(other.base___tuple_leaf____________.p());
        self.base___tuple_leaf_____________.construct_copy(other.base___tuple_leaf_____________.p());
        self.base___tuple_leaf______________.construct_copy(other.base___tuple_leaf______________.p());
        self.base___tuple_leaf_______________.construct_copy(other.base___tuple_leaf_______________.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        __tuple_leaf::<0, InRangeImpl<u8>>::construct_move(self, other.cast());
        rt::base_after!(self.p(), __tuple_leaf<0, InRangeImpl<u8>>, __tuple_leaf<1, InRangeImpl<u8>>)
            .construct_move(other.cast::<u8>().add(size_of::<__tuple_leaf<0, InRangeImpl<u8>>>()).cast());
        self.base___tuple_leaf__.construct_move(other.base___tuple_leaf__.p());
        self.base___tuple_leaf___.construct_move(other.base___tuple_leaf___.p());
        self.base___tuple_leaf____.construct_move(other.base___tuple_leaf____.p());
        self.base___tuple_leaf_____.construct_move(other.base___tuple_leaf_____.p());
        self.base___tuple_leaf______.construct_move(other.base___tuple_leaf______.p());
        self.base___tuple_leaf_______.construct_move(other.base___tuple_leaf_______.p());
        self.base___tuple_leaf________.construct_move(other.base___tuple_leaf________.p());
        self.base___tuple_leaf_________.construct_move(other.base___tuple_leaf_________.p());
        self.base___tuple_leaf__________.construct_move(other.base___tuple_leaf__________.p());
        self.base___tuple_leaf___________.construct_move(other.base___tuple_leaf___________.p());
        self.base___tuple_leaf____________.construct_move(other.base___tuple_leaf____________.p());
        self.base___tuple_leaf_____________.construct_move(other.base___tuple_leaf_____________.p());
        self.base___tuple_leaf______________.construct_move(other.base___tuple_leaf______________.p());
        self.base___tuple_leaf_______________.construct_move(other.base___tuple_leaf_______________.p());
    }
}

impl __tuple_impl_10<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.base___tuple_leaf____________.destroy();
        self.base___tuple_leaf___________.destroy();
        self.base___tuple_leaf__________.destroy();
        self.base___tuple_leaf_________.destroy();
        self.base___tuple_leaf________.destroy();
        self.base___tuple_leaf_______.destroy();
        self.base___tuple_leaf______.destroy();
        self.base___tuple_leaf_____.destroy();
        self.base___tuple_leaf____.destroy();
        self.base___tuple_leaf___.destroy();
        self.base___tuple_leaf__.destroy();
        rt::base_after!(self.p(), __tuple_leaf<0, ElementOfImplWasmOpcode>, __tuple_leaf<1, ElementOfImplWasmOpcode>)
            .destroy();
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: __forward_args,
        __args: Ptr<ElementOfImplWasmOpcode>,
        __args_2: Ptr<ElementOfImplWasmOpcode>,
        __args_3: Ptr<InRangeImpl<u8>>,
        __args_4: Ptr<InRangeImpl<u8>>,
        __args_5: Ptr<ElementOfImplWasmOpcode>,
        __args_6: Ptr<ElementOfImplWasmOpcode>,
        __args_7: Ptr<InRangeImpl<u8>>,
        __args_8: Ptr<InRangeImpl<u8>>,
        __args_9: Ptr<ElementOfImplWasmOpcode>,
        __args_10: Ptr<InRangeImpl<u8>>,
        __args_11: Ptr<ArbitraryImplBool>,
        __args_12: Ptr<ElementOfImplWasmOpcode>,
        __args_13: Ptr<ArbitraryImplBool>,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_move(self, __args);
        rt::base_after!(self.p(), __tuple_leaf<0, ElementOfImplWasmOpcode>, __tuple_leaf<1, ElementOfImplWasmOpcode>)
            .construct_with_move(__args_2);
        self.base___tuple_leaf__.construct_with_move(__args_3);
        self.base___tuple_leaf___.construct_with_move(__args_4);
        self.base___tuple_leaf____.construct_with_move(__args_5);
        self.base___tuple_leaf_____.construct_with_move(__args_6);
        self.base___tuple_leaf______.construct_with_move(__args_7);
        self.base___tuple_leaf_______.construct_with_move(__args_8);
        self.base___tuple_leaf________.construct_with_move(__args_9);
        self.base___tuple_leaf_________.construct_with_move(__args_10);
        self.m().base___tuple_leaf__________ = __tuple_leaf::<10, ArbitraryImplBool>::with_value_2(__args_11);
        self.base___tuple_leaf___________.construct_with_move(__args_12);
        self.m().base___tuple_leaf____________ = __tuple_leaf::<12, ArbitraryImplBool>::with_value_2(__args_13);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, ElementOfImplWasmOpcode>>().m() = __tuple_leaf::new_copy(other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, ElementOfImplWasmOpcode>, __tuple_leaf<1, ElementOfImplWasmOpcode>).m() = __tuple_leaf::new_copy(other.cast::<u8>().add(size_of::<__tuple_leaf<0, ElementOfImplWasmOpcode>>()).cast());
        self.base___tuple_leaf__.construct_copy(other.base___tuple_leaf__.p());
        self.base___tuple_leaf___.construct_copy(other.base___tuple_leaf___.p());
        self.m().base___tuple_leaf____ = __tuple_leaf::new_copy(other.base___tuple_leaf____.p());
        self.m().base___tuple_leaf_____ = __tuple_leaf::new_copy(other.base___tuple_leaf_____.p());
        self.base___tuple_leaf______.construct_copy(other.base___tuple_leaf______.p());
        self.base___tuple_leaf_______.construct_copy(other.base___tuple_leaf_______.p());
        self.m().base___tuple_leaf________ = __tuple_leaf::new_copy(other.base___tuple_leaf________.p());
        self.base___tuple_leaf_________.construct_copy(other.base___tuple_leaf_________.p());
        self.base___tuple_leaf__________.construct_copy(other.base___tuple_leaf__________.p());
        self.m().base___tuple_leaf___________ = __tuple_leaf::new_copy(other.base___tuple_leaf___________.p());
        self.base___tuple_leaf____________.construct_copy(other.base___tuple_leaf____________.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, ElementOfImplWasmOpcode>>().m() =
            __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move_2(other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, ElementOfImplWasmOpcode>, __tuple_leaf<1, ElementOfImplWasmOpcode>).m() = __tuple_leaf::<1, ElementOfImplWasmOpcode>::new_move_2(other.cast::<u8>().add(size_of::<__tuple_leaf<0, ElementOfImplWasmOpcode>>()).cast());
        self.base___tuple_leaf__.construct_move(other.base___tuple_leaf__.p());
        self.base___tuple_leaf___.construct_move(other.base___tuple_leaf___.p());
        self.m().base___tuple_leaf____ =
            __tuple_leaf::<4, ElementOfImplWasmOpcode>::new_move_2(other.base___tuple_leaf____.p());
        self.m().base___tuple_leaf_____ =
            __tuple_leaf::<5, ElementOfImplWasmOpcode>::new_move_2(other.base___tuple_leaf_____.p());
        self.base___tuple_leaf______.construct_move(other.base___tuple_leaf______.p());
        self.base___tuple_leaf_______.construct_move(other.base___tuple_leaf_______.p());
        self.m().base___tuple_leaf________ =
            __tuple_leaf::<8, ElementOfImplWasmOpcode>::new_move_2(other.base___tuple_leaf________.p());
        self.base___tuple_leaf_________.construct_move(other.base___tuple_leaf_________.p());
        self.m().base___tuple_leaf__________ = __tuple_leaf::new_move(other.base___tuple_leaf__________.p());
        self.m().base___tuple_leaf___________ =
            __tuple_leaf::<11, ElementOfImplWasmOpcode>::new_move_2(other.base___tuple_leaf___________.p());
        self.m().base___tuple_leaf____________ = __tuple_leaf::new_move(other.base___tuple_leaf____________.p());
    }
}

impl TupleImplWasmOpcodeElementOfImplSimd128 {
    #[inline]
    pub unsafe fn destroy_usize(&self) {
        self.base___tuple_leaf___________.destroy();
        self.base___tuple_leaf__________.destroy();
        self.base___tuple_leaf_________.destroy();
        self.base___tuple_leaf________.destroy();
        self.base___tuple_leaf_______.destroy();
        self.base___tuple_leaf______.destroy();
        self.base___tuple_leaf_____.destroy();
        self.base___tuple_leaf____.destroy();
        self.base___tuple_leaf___.destroy();
        self.base___tuple_leaf__.destroy();
        rt::base_after!(self.p(), __tuple_leaf<0, ElementOfImplWasmOpcode>, __tuple_leaf<1, ElementOfImplWasmOpcode>)
            .destroy();
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_with___forward_args(
        &self,
        p1: __forward_args,
        __args: Ptr<ElementOfImplWasmOpcode>,
        __args_2: Ptr<ElementOfImplWasmOpcode>,
        __args_3: Ptr<ElementOfImplWasmOpcode>,
        __args_4: Ptr<AggregateOfImplSimd128DomainSimd128Domain>,
        __args_5: Ptr<AggregateOfImplU8InRangeImplU8>,
        __args_6: Ptr<AggregateOfImplU8InRangeImplU8>,
        __args_7: Ptr<AggregateOfImplU8InRangeImplU8>,
        __args_8: Ptr<AggregateOfImplU8InRangeImplU8>,
        __args_9: Ptr<AggregateOfImplU8InRangeImplU8>,
        __args_10: Ptr<AggregateOfImplU8InRangeImplU8>,
        __args_11: Ptr<InRangeImpl<i32>>,
        __args_12: Ptr<ArbitraryImplBool>,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_move(self, __args);
        rt::base_after!(self.p(), __tuple_leaf<0, ElementOfImplWasmOpcode>, __tuple_leaf<1, ElementOfImplWasmOpcode>)
            .construct_with_move(__args_2);
        self.base___tuple_leaf__.construct_with_move(__args_3);
        self.base___tuple_leaf___.construct_with_move(__args_4);
        self.base___tuple_leaf____.construct_with_move(__args_5);
        self.base___tuple_leaf_____.construct_with_move(__args_6);
        self.base___tuple_leaf______.construct_with_move(__args_7);
        self.base___tuple_leaf_______.construct_with_move(__args_8);
        self.base___tuple_leaf________.construct_with_move(__args_9);
        self.base___tuple_leaf_________.construct_with_move(__args_10);
        self.base___tuple_leaf__________.construct_with_move(__args_11);
        self.m().base___tuple_leaf___________ = __tuple_leaf::<11, ArbitraryImplBool>::with_value_2(__args_12);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, ElementOfImplWasmOpcode>>().m() = __tuple_leaf::new_copy(other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, ElementOfImplWasmOpcode>, __tuple_leaf<1, ElementOfImplWasmOpcode>).m() = __tuple_leaf::new_copy(other.cast::<u8>().add(size_of::<__tuple_leaf<0, ElementOfImplWasmOpcode>>()).cast());
        self.m().base___tuple_leaf__ = __tuple_leaf::new_copy(other.base___tuple_leaf__.p());
        self.base___tuple_leaf___.construct_copy(other.base___tuple_leaf___.p());
        self.base___tuple_leaf____.construct_copy(other.base___tuple_leaf____.p());
        self.base___tuple_leaf_____.construct_copy(other.base___tuple_leaf_____.p());
        self.base___tuple_leaf______.construct_copy(other.base___tuple_leaf______.p());
        self.base___tuple_leaf_______.construct_copy(other.base___tuple_leaf_______.p());
        self.base___tuple_leaf________.construct_copy(other.base___tuple_leaf________.p());
        self.base___tuple_leaf_________.construct_copy(other.base___tuple_leaf_________.p());
        self.base___tuple_leaf__________.construct_copy(other.base___tuple_leaf__________.p());
        self.base___tuple_leaf___________.construct_copy(other.base___tuple_leaf___________.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, ElementOfImplWasmOpcode>>().m() =
            __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move_2(other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, ElementOfImplWasmOpcode>, __tuple_leaf<1, ElementOfImplWasmOpcode>).m() = __tuple_leaf::<1, ElementOfImplWasmOpcode>::new_move_2(other.cast::<u8>().add(size_of::<__tuple_leaf<0, ElementOfImplWasmOpcode>>()).cast());
        self.m().base___tuple_leaf__ =
            __tuple_leaf::<2, ElementOfImplWasmOpcode>::new_move_2(other.base___tuple_leaf__.p());
        self.base___tuple_leaf___.construct_move(other.base___tuple_leaf___.p());
        self.base___tuple_leaf____.construct_move(other.base___tuple_leaf____.p());
        self.base___tuple_leaf_____.construct_move(other.base___tuple_leaf_____.p());
        self.base___tuple_leaf______.construct_move(other.base___tuple_leaf______.p());
        self.base___tuple_leaf_______.construct_move(other.base___tuple_leaf_______.p());
        self.base___tuple_leaf________.construct_move(other.base___tuple_leaf________.p());
        self.base___tuple_leaf_________.construct_move(other.base___tuple_leaf_________.p());
        self.base___tuple_leaf__________.construct_move(other.base___tuple_leaf__________.p());
        self.m().base___tuple_leaf___________ = __tuple_leaf::new_move(other.base___tuple_leaf___________.p());
    }
}

impl TupleImplWasmOpcodeElementOfImplWasmOpcode {
    #[inline]
    pub unsafe fn destroy_usize(&self) {
        self.base___tuple_leaf________.destroy();
        self.base___tuple_leaf_______.destroy();
        self.base___tuple_leaf______.destroy();
        self.base___tuple_leaf_____.destroy();
        self.base___tuple_leaf____.destroy();
        self.base___tuple_leaf___.destroy();
        self.base___tuple_leaf__.destroy();
        rt::base_after!(self.p(), __tuple_leaf<0, ElementOfImplWasmOpcode>, __tuple_leaf<1, ElementOfImplWasmOpcode>)
            .destroy();
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_with___forward_args(
        &self,
        p1: __forward_args,
        __args: Ptr<ElementOfImplWasmOpcode>,
        __args_2: Ptr<ElementOfImplWasmOpcode>,
        __args_3: Ptr<ElementOfImplWasmOpcode>,
        __args_4: Ptr<ElementOfImplWasmOpcode>,
        __args_5: Ptr<AggregateOfImplSimd128>,
        __args_6: Ptr<OneOfImplI32>,
        __args_7: Ptr<InRangeImpl<u8>>,
        __args_8: Ptr<InRangeImpl<i32>>,
        __args_9: Ptr<ArbitraryImplBool>,
    ) {
        __tuple_leaf::<0, ElementOfImplWasmOpcode>::construct_with_move(self, __args);
        rt::base_after!(self.p(), __tuple_leaf<0, ElementOfImplWasmOpcode>, __tuple_leaf<1, ElementOfImplWasmOpcode>)
            .construct_with_move(__args_2);
        self.base___tuple_leaf__.construct_with_move(__args_3);
        self.base___tuple_leaf___.construct_with_move(__args_4);
        self.base___tuple_leaf____.construct_with_move(__args_5);
        self.base___tuple_leaf_____.construct_with_move(__args_6);
        self.base___tuple_leaf______.construct_with_move(__args_7);
        self.base___tuple_leaf_______.construct_with_move(__args_8);
        self.m().base___tuple_leaf________ = __tuple_leaf::<8, ArbitraryImplBool>::with_value_2(__args_9);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, ElementOfImplWasmOpcode>>().m() = __tuple_leaf::new_copy(other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, ElementOfImplWasmOpcode>, __tuple_leaf<1, ElementOfImplWasmOpcode>).m() = __tuple_leaf::new_copy(other.cast::<u8>().add(size_of::<__tuple_leaf<0, ElementOfImplWasmOpcode>>()).cast());
        self.m().base___tuple_leaf__ = __tuple_leaf::new_copy(other.base___tuple_leaf__.p());
        self.m().base___tuple_leaf___ = __tuple_leaf::new_copy(other.base___tuple_leaf___.p());
        self.base___tuple_leaf____.construct_copy(other.base___tuple_leaf____.p());
        self.base___tuple_leaf_____.construct_copy(other.base___tuple_leaf_____.p());
        self.base___tuple_leaf______.construct_copy(other.base___tuple_leaf______.p());
        self.base___tuple_leaf_______.construct_copy(other.base___tuple_leaf_______.p());
        self.base___tuple_leaf________.construct_copy(other.base___tuple_leaf________.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, ElementOfImplWasmOpcode>>().m() =
            __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move_2(other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, ElementOfImplWasmOpcode>, __tuple_leaf<1, ElementOfImplWasmOpcode>).m() = __tuple_leaf::<1, ElementOfImplWasmOpcode>::new_move_2(other.cast::<u8>().add(size_of::<__tuple_leaf<0, ElementOfImplWasmOpcode>>()).cast());
        self.m().base___tuple_leaf__ =
            __tuple_leaf::<2, ElementOfImplWasmOpcode>::new_move_2(other.base___tuple_leaf__.p());
        self.m().base___tuple_leaf___ =
            __tuple_leaf::<3, ElementOfImplWasmOpcode>::new_move_2(other.base___tuple_leaf___.p());
        self.base___tuple_leaf____.construct_move(other.base___tuple_leaf____.p());
        self.base___tuple_leaf_____.construct_move(other.base___tuple_leaf_____.p());
        self.base___tuple_leaf______.construct_move(other.base___tuple_leaf______.p());
        self.base___tuple_leaf_______.construct_move(other.base___tuple_leaf_______.p());
        self.m().base___tuple_leaf________ = __tuple_leaf::new_move(other.base___tuple_leaf________.p());
    }
}

impl TupleImplDefaultExportKindElementOfImpl {
    #[inline]
    pub unsafe fn destroy_usize(&self) {
        self.base___tuple_leaf____.destroy();
        self.base___tuple_leaf___.destroy();
        self.base___tuple_leaf__.destroy();
        rt::base_after!(self.p(), __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>, __tuple_leaf<1, ElementOfImpl<DefaultExportKind>>).destroy();
        __tuple_leaf::<0, SequenceContainerOfImplEdgeSpec>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: __forward_args,
        __args: Ptr<SequenceContainerOfImplEdgeSpec>,
        __args_2: Ptr<ElementOfImpl<DefaultExportKind>>,
        __args_3: Ptr<InRangeImpl<u8>>,
        __args_4: Ptr<AggregateOfImplU8ArbitraryImpl>,
        __args_5: Ptr<SequenceContainerOfImplStmtSpec>,
    ) {
        __tuple_leaf::<0, SequenceContainerOfImplEdgeSpec>::construct_with_move(self, __args);
        rt::base_after!(self.p(), __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>, __tuple_leaf<1, ElementOfImpl<DefaultExportKind>>).construct_with_move_3(__args_2);
        self.base___tuple_leaf__.construct_with_move(__args_3);
        self.base___tuple_leaf___.construct_with_move(__args_4);
        self.base___tuple_leaf____.construct_with_move(__args_5);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        __tuple_leaf::<0, SequenceContainerOfImplEdgeSpec>::construct_copy(self, other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>, __tuple_leaf<1, ElementOfImpl<DefaultExportKind>>).m() = __tuple_leaf::<1, ElementOfImpl<DefaultExportKind>>::new_copy_2(other.cast::<u8>().add(size_of::<__tuple_leaf<0, SequenceContainerOfImplEdgeSpec>>()).cast());
        self.base___tuple_leaf__.construct_copy(other.base___tuple_leaf__.p());
        self.base___tuple_leaf___.construct_copy(other.base___tuple_leaf___.p());
        self.base___tuple_leaf____.construct_copy(other.base___tuple_leaf____.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        __tuple_leaf::<0, SequenceContainerOfImplEdgeSpec>::construct_move(self, other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, SequenceContainerOfImplEdgeSpec>, __tuple_leaf<1, ElementOfImpl<DefaultExportKind>>).m() = __tuple_leaf::new_move(other.cast::<u8>().add(size_of::<__tuple_leaf<0, SequenceContainerOfImplEdgeSpec>>()).cast());
        self.base___tuple_leaf__.construct_move(other.base___tuple_leaf__.p());
        self.base___tuple_leaf___.construct_move(other.base___tuple_leaf___.p());
        self.base___tuple_leaf____.construct_move(other.base___tuple_leaf____.p());
    }
}

impl TupleImplCopyableAnyTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(&self) { self.base___tuple_leaf_.destroy(); }

    #[inline]
    pub unsafe fn with_forward_args_copyable_any_tuple(
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_2: Ptr<tuple<CopyableAny, CopyableAny, CopyableAny>>,
        __args_3: Ptr<i32>,
        __args_4: Ptr<bool>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: TupleLeafCopyableAnyTuple1CopyableAny::with_value_2(__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value(*__args_3),
            base___tuple_leaf___: __tuple_leaf::with_value(*__args_4),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: other.base___tuple_leaf,
            base___tuple_leaf_: TupleLeafCopyableAnyTuple1CopyableAny::new_copy_copyable_any(
                other.base___tuple_leaf_.p(),
            ),
            base___tuple_leaf__: other.base___tuple_leaf__,
            base___tuple_leaf___: other.base___tuple_leaf___,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: other.base___tuple_leaf,
            base___tuple_leaf_: TupleLeafCopyableAnyTuple1CopyableAny::new_move(other.base___tuple_leaf_.p()),
            base___tuple_leaf__: other.base___tuple_leaf__,
            base___tuple_leaf___: other.base___tuple_leaf___,
        }
    }
}

impl TupleImplCopyableAnyTupleOptional {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_optional(&self) {
        rt::base_after!(self.p(), __tuple_leaf<0, optional_2<usize>>, __tuple_leaf<1, OptionalCopyableAnyTupleCopyableAnyCopyableAny_2>).destroy();
    }
}

impl TupleImplWasmOpcodeFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(&self) { self.base___tuple_leaf___.destroy(); }

    #[inline]
    pub unsafe fn with_forward_args_wasm_opcode(
        p1: __forward_args,
        __args: WasmOpcode,
        __args_2: WasmOpcode,
        __args_3: Simd128,
        __args_4: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value(__args_3),
            base___tuple_leaf___: TupleLeafFuzzBinopOpFuzzBinopOp::with_value_2(__args_4),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: other.base___tuple_leaf,
            base___tuple_leaf_: other.base___tuple_leaf_,
            base___tuple_leaf__: other.base___tuple_leaf__,
            base___tuple_leaf___: TupleLeafFuzzBinopOpFuzzBinopOp::new_move(other.base___tuple_leaf___.p()),
        }
    }
}

impl __tuple_impl_3<OptionalU8ListTuple, OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeListU8> {
    #[inline]
    pub unsafe fn destroy_u8(&self) {
        self.base___tuple_leaf__.destroy();
        rt::base_after!(self.p(), __tuple_leaf<0, OptionalU8ListTuple>, __tuple_leaf<1, OptionalElementOfImplCorpusTypeList>).destroy_1();
        __tuple_leaf::<0, OptionalU8ListTuple>::destroy(self);
    }
}

impl __tuple_impl_6<ParamGenerator<path>, GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure> {
    #[inline]
    pub unsafe fn destroy(&self) { __tuple_leaf::<0, ParamGenerator<path>>::destroy(self); }

    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: Ptr<ParamGenerator<path>>,
        __args_2: Ptr<GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure>,
    ) -> Self {
        let this = Self { base: __tuple_leaf::with_value_2(__args), _of: PhantomData };
        _ = TupleLeafTrue::<1, GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure>::new(__args_2);
        this
    }
}

impl TupleImplUsize<vector<Module, allocator<Module>>> {
    #[inline]
    pub unsafe fn destroy_usize(&self) { TupleLeafModuleModule::destroy_0(self); }
}

impl __tuple_impl_9<optional_2<u8>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::new(),
            base___tuple_leaf_: __tuple_leaf::new(),
            base___tuple_leaf__: __tuple_leaf::new(),
            base___tuple_leaf___: __tuple_leaf::new(),
            base___tuple_leaf____: __tuple_leaf::new(),
            base___tuple_leaf_____: __tuple_leaf::new(),
            base___tuple_leaf______: __tuple_leaf::new(),
            base___tuple_leaf_______: __tuple_leaf::new(),
            base___tuple_leaf________: __tuple_leaf::new(),
            base___tuple_leaf_________: __tuple_leaf::new(),
            base___tuple_leaf__________: __tuple_leaf::new(),
            base___tuple_leaf___________: __tuple_leaf::new(),
            base___tuple_leaf____________: __tuple_leaf::new(),
            base___tuple_leaf_____________: __tuple_leaf::new(),
            base___tuple_leaf______________: __tuple_leaf::new(),
            base___tuple_leaf_______________: __tuple_leaf::new(),
        }
    }
}

impl TupleImplElementOfImplCorpusTypeOptionalCopyableAnyTuple {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<__tuple_leaf<0, optional_2<usize>>>().m() = __tuple_leaf::new();
        *rt::base_after!(self.p(), __tuple_leaf<0, optional_2<usize>>, __tuple_leaf<1, optional_2<usize>>).m() =
            __tuple_leaf::new();
        self.m().base___tuple_leaf__ = __tuple_leaf::<2, optional_2<usize>>::new();
        self.base___tuple_leaf___.construct();
        self.m().base___tuple_leaf____ = TupleLeafU8Optional4::new();
        self.m().base___tuple_leaf_____ = TupleLeafU8Optional5::new();
        self.m().base___tuple_leaf______ = TupleLeafU8Optional6::new();
        self.m().base___tuple_leaf_______ = TupleLeafU8Optional7::new();
        self.m().base___tuple_leaf________ = TupleLeafU8Optional8::new();
        self.m().base___tuple_leaf_________ = TupleLeafU8Optional9::new();
        self.m().base___tuple_leaf__________ = __tuple_leaf::<10, optional_2<i32>>::new();
        self.m().base___tuple_leaf___________ = __tuple_leaf::<11, optional_2<bool>>::new();
    }
}

impl TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeOptional {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<__tuple_leaf<0, optional_2<usize>>>().m() = __tuple_leaf::new();
        *rt::base_after!(self.p(), __tuple_leaf<0, optional_2<usize>>, __tuple_leaf<1, optional_2<usize>>).m() =
            __tuple_leaf::new();
        self.m().base___tuple_leaf__ = __tuple_leaf::<2, optional_2<usize>>::new();
        self.m().base___tuple_leaf___ = __tuple_leaf::<3, optional_2<usize>>::new();
        self.m().base___tuple_leaf____ = __tuple_leaf::<4, OptionalCopyableAnyTupleCopyableAny>::new();
        self.m().base___tuple_leaf_____ = __tuple_leaf::<5, OptionalElementOfImplCorpusTypeVariantI32>::new();
        self.m().base___tuple_leaf______ = __tuple_leaf::<6, optional_2<u8>>::new();
        self.m().base___tuple_leaf_______ = __tuple_leaf::<7, optional_2<i32>>::new();
        self.m().base___tuple_leaf________ = __tuple_leaf::<8, optional_2<bool>>::new();
    }
}

impl TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeTuple {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::new(),
            base___tuple_leaf_: __tuple_leaf::new(),
            base___tuple_leaf__: __tuple_leaf::new(),
            base___tuple_leaf___: __tuple_leaf::new(),
            base___tuple_leaf____: __tuple_leaf::new(),
        }
    }
}

impl TupleImplCopyableAnyOptional {
    #[inline]
    pub unsafe fn new_usize() -> Self {
        let mut this = Self {
            base___tuple_leaf: rt::room!(__tuple_leaf<0, OptionalCopyableAnyTupleCopyableAnyCopyableAny>),
            base___tuple_leaf_: rt::room!(__tuple_leaf<1, OptionalCopyableAny>),
            base___tuple_leaf__: rt::room!(__tuple_leaf<2, optional_2<i32>>),
            base___tuple_leaf___: rt::room!(__tuple_leaf<3, optional_2<bool>>),
        };
        __tuple_leaf::<0, OptionalCopyableAnyTupleCopyableAnyCopyableAny>::construct(&this);
        *rt::base_after!(this.p(), __tuple_leaf<0, OptionalCopyableAnyTupleCopyableAnyCopyableAny>, __tuple_leaf<1, OptionalCopyableAny>).m() = __tuple_leaf::new();
        this.base___tuple_leaf__ = __tuple_leaf::<2, optional_2<i32>>::new();
        this.base___tuple_leaf___ = __tuple_leaf::<3, optional_2<bool>>::new();
        this
    }
}

impl TupleImplBoolOptional {
    #[inline]
    pub unsafe fn new_usize() -> Self {
        let mut this = Self {
            base___tuple_leaf: rt::room!(TupleLeafElementOfImplCorpusTypeOptional),
            base___tuple_leaf_: rt::room!(__tuple_leaf<1, optional_2<bool>>),
        };
        TupleLeafElementOfImplCorpusTypeOptional::construct(&this);
        *rt::base_after!(this.p(), TupleLeafElementOfImplCorpusTypeOptional, __tuple_leaf<1, optional_2<bool>>).m() =
            __tuple_leaf::new();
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
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value(__args_3),
            base___tuple_leaf___: __tuple_leaf::with_value(__args_4),
            base___tuple_leaf____: __tuple_leaf::with_value(__args_5),
            base___tuple_leaf_____: __tuple_leaf::with_value(__args_6),
            base___tuple_leaf______: __tuple_leaf::with_value(__args_7),
            base___tuple_leaf_______: __tuple_leaf::with_value(__args_8),
            base___tuple_leaf________: __tuple_leaf::with_value(__args_9),
            base___tuple_leaf_________: __tuple_leaf::with_value(__args_10),
            base___tuple_leaf__________: __tuple_leaf::with_value(__args_11),
            base___tuple_leaf___________: __tuple_leaf::with_value(__args_12),
            base___tuple_leaf____________: __tuple_leaf::with_value(__args_13),
        }
    }
}

impl TupleImplElementOfImplCorpusTypeU8CopyableAny {
    #[inline]
    pub unsafe fn construct_with___forward_args(
        &self,
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_2: ElementOfImplCorpusType,
        __args_3: ElementOfImplCorpusType,
        __args_4: Ptr<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>,
        __args_5: Ptr<array<u8, 16>>,
        __args_6: Ptr<array<u8, 16>>,
        __args_7: Ptr<array<u8, 16>>,
        __args_8: Ptr<array<u8, 16>>,
        __args_9: Ptr<array<u8, 16>>,
        __args_10: Ptr<array<u8, 16>>,
        __args_11: Ptr<i32>,
        __args_12: Ptr<bool>,
    ) {
        *self.p().cast::<__tuple_leaf<0, usize>>().m() = __tuple_leaf::with_value(__args);
        *rt::base_after!(self.p(), __tuple_leaf<0, usize>, __tuple_leaf<1, usize>).m() =
            __tuple_leaf::with_value(__args_2);
        self.m().base___tuple_leaf__ = __tuple_leaf::<2, usize>::with_value(__args_3);
        self.base___tuple_leaf___.construct_with_move(__args_4);
        self.m().base___tuple_leaf____ = __tuple_leaf::<4, array<u8, 16>>::with_value(*__args_5);
        self.m().base___tuple_leaf_____ = __tuple_leaf::<5, array<u8, 16>>::with_value(*__args_6);
        self.m().base___tuple_leaf______ = __tuple_leaf::<6, array<u8, 16>>::with_value(*__args_7);
        self.m().base___tuple_leaf_______ = __tuple_leaf::<7, array<u8, 16>>::with_value(*__args_8);
        self.m().base___tuple_leaf________ = __tuple_leaf::<8, array<u8, 16>>::with_value(*__args_9);
        self.m().base___tuple_leaf_________ = __tuple_leaf::<9, array<u8, 16>>::with_value(*__args_10);
        self.m().base___tuple_leaf__________ = __tuple_leaf::<10, i32>::with_value(*__args_11);
        self.m().base___tuple_leaf___________ = __tuple_leaf::<11, bool>::with_value(*__args_12);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, usize>>().m() = other.base___tuple_leaf;
        *rt::base_after!(self.p(), __tuple_leaf<0, usize>, __tuple_leaf<1, usize>).m() = other.base___tuple_leaf_;
        self.m().base___tuple_leaf__ = other.base___tuple_leaf__;
        self.m().base___tuple_leaf___ = TupleLeafCopyableAnyTuple3CopyableAny::new_copy(other.base___tuple_leaf___.p());
        self.m().base___tuple_leaf____ = other.base___tuple_leaf____;
        self.m().base___tuple_leaf_____ = other.base___tuple_leaf_____;
        self.m().base___tuple_leaf______ = other.base___tuple_leaf______;
        self.m().base___tuple_leaf_______ = other.base___tuple_leaf_______;
        self.m().base___tuple_leaf________ = other.base___tuple_leaf________;
        self.m().base___tuple_leaf_________ = other.base___tuple_leaf_________;
        self.m().base___tuple_leaf__________ = other.base___tuple_leaf__________;
        self.m().base___tuple_leaf___________ = other.base___tuple_leaf___________;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, usize>>().m() = other.base___tuple_leaf;
        *rt::base_after!(self.p(), __tuple_leaf<0, usize>, __tuple_leaf<1, usize>).m() = other.base___tuple_leaf_;
        self.m().base___tuple_leaf__ = other.base___tuple_leaf__;
        self.m().base___tuple_leaf___ =
            TupleLeafCopyableAnyTuple3CopyableAny::new_move_2(other.base___tuple_leaf___.p());
        self.m().base___tuple_leaf____ = other.base___tuple_leaf____;
        self.m().base___tuple_leaf_____ = other.base___tuple_leaf_____;
        self.m().base___tuple_leaf______ = other.base___tuple_leaf______;
        self.m().base___tuple_leaf_______ = other.base___tuple_leaf_______;
        self.m().base___tuple_leaf________ = other.base___tuple_leaf________;
        self.m().base___tuple_leaf_________ = other.base___tuple_leaf_________;
        self.m().base___tuple_leaf__________ = other.base___tuple_leaf__________;
        self.m().base___tuple_leaf___________ = other.base___tuple_leaf___________;
    }
}

impl TupleImplWasmOpcodeU8ArraySimd128 {
    #[inline]
    pub unsafe fn construct_with___forward_args(
        &self,
        p1: __forward_args,
        __args: WasmOpcode,
        __args_2: WasmOpcode,
        __args_3: WasmOpcode,
        __args_4: Ptr<array<Simd128, 4>>,
        __args_5: array<u8, 16>,
        __args_6: array<u8, 16>,
        __args_7: array<u8, 16>,
        __args_8: array<u8, 16>,
        __args_9: array<u8, 16>,
        __args_10: array<u8, 16>,
        __args_11: i32,
        __args_12: bool,
    ) {
        *self.p().cast::<__tuple_leaf<0, u32>>().m() = __tuple_leaf::with_value(__args);
        *rt::base_after!(self.p(), __tuple_leaf<0, u32>, __tuple_leaf<1, u32>).m() = __tuple_leaf::with_value(__args_2);
        self.m().base___tuple_leaf__ = __tuple_leaf::<2, u32>::with_value(__args_3);
        self.base___tuple_leaf___.construct_with_move_2(__args_4);
        self.m().base___tuple_leaf____ = __tuple_leaf::<4, array<u8, 16>>::with_value(__args_5);
        self.m().base___tuple_leaf_____ = __tuple_leaf::<5, array<u8, 16>>::with_value(__args_6);
        self.m().base___tuple_leaf______ = __tuple_leaf::<6, array<u8, 16>>::with_value(__args_7);
        self.m().base___tuple_leaf_______ = __tuple_leaf::<7, array<u8, 16>>::with_value(__args_8);
        self.m().base___tuple_leaf________ = __tuple_leaf::<8, array<u8, 16>>::with_value(__args_9);
        self.m().base___tuple_leaf_________ = __tuple_leaf::<9, array<u8, 16>>::with_value(__args_10);
        self.m().base___tuple_leaf__________ = __tuple_leaf::<10, i32>::with_value(__args_11);
        self.m().base___tuple_leaf___________ = __tuple_leaf::<11, bool>::with_value(__args_12);
    }
}

impl TupleImplElementOfImplCorpusTypeCopyableAnyCopyableAny {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_2: ElementOfImplCorpusType,
        __args_3: ElementOfImplCorpusType,
        __args_4: ElementOfImplCorpusType,
        __args_5: Ptr<TupleCopyableAnyCopyableAny>,
        __args_6: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>,
        __args_7: Ptr<u8>,
        __args_8: Ptr<i32>,
        __args_9: Ptr<bool>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value(__args_3),
            base___tuple_leaf___: __tuple_leaf::with_value(__args_4),
            base___tuple_leaf____: __tuple_leaf::<4, TupleCopyableAnyCopyableAny>::with_value_copyable_any(__args_5),
            base___tuple_leaf_____: TupleLeafElementOfImplCorpusTypeVariant5ElementOfImplCorpusType::with_value(
                *__args_6,
            ),
            base___tuple_leaf______: __tuple_leaf::with_value(*__args_7),
            base___tuple_leaf_______: __tuple_leaf::with_value(*__args_8),
            base___tuple_leaf________: __tuple_leaf::with_value(*__args_9),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: other.base___tuple_leaf,
            base___tuple_leaf_: other.base___tuple_leaf_,
            base___tuple_leaf__: other.base___tuple_leaf__,
            base___tuple_leaf___: other.base___tuple_leaf___,
            base___tuple_leaf____: __tuple_leaf::new_copy(other.base___tuple_leaf____.p()),
            base___tuple_leaf_____: other.base___tuple_leaf_____,
            base___tuple_leaf______: other.base___tuple_leaf______,
            base___tuple_leaf_______: other.base___tuple_leaf_______,
            base___tuple_leaf________: other.base___tuple_leaf________,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: other.base___tuple_leaf,
            base___tuple_leaf_: other.base___tuple_leaf_,
            base___tuple_leaf__: other.base___tuple_leaf__,
            base___tuple_leaf___: other.base___tuple_leaf___,
            base___tuple_leaf____: __tuple_leaf::<4, TupleCopyableAnyCopyableAny>::new_move_copyable_any(
                other.base___tuple_leaf____.p(),
            ),
            base___tuple_leaf_____: other.base___tuple_leaf_____,
            base___tuple_leaf______: other.base___tuple_leaf______,
            base___tuple_leaf_______: other.base___tuple_leaf_______,
            base___tuple_leaf________: other.base___tuple_leaf________,
        }
    }
}

impl TupleImplWasmOpcodeU8Simd128 {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: WasmOpcode,
        __args_2: WasmOpcode,
        __args_3: WasmOpcode,
        __args_4: WasmOpcode,
        __args_5: Ptr<array<Simd128, 2>>,
        __args_6: i32,
        __args_7: u8,
        __args_8: i32,
        __args_9: bool,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value(__args_3),
            base___tuple_leaf___: __tuple_leaf::with_value(__args_4),
            base___tuple_leaf____: __tuple_leaf::with_value_3(__args_5),
            base___tuple_leaf_____: __tuple_leaf::with_value(__args_6),
            base___tuple_leaf______: __tuple_leaf::with_value(__args_7),
            base___tuple_leaf_______: __tuple_leaf::with_value(__args_8),
            base___tuple_leaf________: __tuple_leaf::with_value(__args_9),
        }
    }
}

impl TupleImplElementOfImplCorpusTypeElementOfImplCorpusTypeU8 {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: __forward_args,
        __args: Ptr<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>,
        __args_2: Ptr<ElementOfImplCorpusType>,
        __args_3: Ptr<u8>,
        __args_4: Ptr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
        __args_5: Ptr<ListElementOfImplCorpusType>,
    ) {
        TupleLeafU8ListU8::construct_with_move(self, __args);
        *rt::base_after!(self.p(), TupleLeafU8ListU8, __tuple_leaf<1, usize>).m() = __tuple_leaf::with_value(*__args_2);
        self.m().base___tuple_leaf__ = __tuple_leaf::<2, u8>::with_value(*__args_3);
        self.m().base___tuple_leaf___ =
            TupleLeafElementOfImplCorpusTypeTupleElementOfImplCorpusType::with_value_3(__args_4);
        self.base___tuple_leaf____.construct_with_move(__args_5);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        TupleLeafU8ListU8::construct_copy(self, other.cast());
        *rt::base_after!(self.p(), TupleLeafU8ListU8, __tuple_leaf<1, usize>).m() = other.base___tuple_leaf_;
        self.m().base___tuple_leaf__ = other.base___tuple_leaf__;
        self.m().base___tuple_leaf___ = other.base___tuple_leaf___;
        self.base___tuple_leaf____.construct_copy(other.base___tuple_leaf____.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        TupleLeafU8ListU8::construct_move(self, other.cast());
        *rt::base_after!(self.p(), TupleLeafU8ListU8, __tuple_leaf<1, usize>).m() = other.base___tuple_leaf_;
        self.m().base___tuple_leaf__ = other.base___tuple_leaf__;
        self.m().base___tuple_leaf___ = other.base___tuple_leaf___;
        self.base___tuple_leaf____.construct_move(other.base___tuple_leaf____.p());
    }
}

impl TupleImplUsize_2<CopyableAny, CopyableAny, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn with_forward_args_copyable_any(
        p1: __forward_args,
        __args: Ptr<CopyableAny>,
        __args_2: Ptr<CopyableAny>,
        __args_3: Ptr<CopyableAny>,
        __args_4: Ptr<CopyableAny>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_2(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_2(__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value_2(__args_3),
            base___tuple_leaf___: __tuple_leaf::with_value_2(__args_4),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, CopyableAny>::new_copy_2(other.cast()),
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_copy_2(other.base___tuple_leaf_.p()),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::new_copy_2(other.base___tuple_leaf__.p()),
            base___tuple_leaf___: __tuple_leaf::<3, CopyableAny>::new_copy_2(other.base___tuple_leaf___.p()),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::new_move(other.cast()),
            base___tuple_leaf_: __tuple_leaf::new_move(other.base___tuple_leaf_.p()),
            base___tuple_leaf__: __tuple_leaf::new_move(other.base___tuple_leaf__.p()),
            base___tuple_leaf___: __tuple_leaf::new_move(other.base___tuple_leaf___.p()),
        }
    }
}

impl TupleImplUsize_2<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn with_forward_args_element_of_impl_corpus_type(
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_2: ElementOfImplCorpusType,
        __args_3: Ptr<CopyableAny>,
        __args_4: Ptr<CopyableAny>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value_2(__args_3),
            base___tuple_leaf___: __tuple_leaf::with_value_2(__args_4),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: other.base___tuple_leaf,
            base___tuple_leaf_: other.base___tuple_leaf_,
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::new_copy_2(other.base___tuple_leaf__.p()),
            base___tuple_leaf___: __tuple_leaf::<3, CopyableAny>::new_copy_2(other.base___tuple_leaf___.p()),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: other.base___tuple_leaf,
            base___tuple_leaf_: other.base___tuple_leaf_,
            base___tuple_leaf__: __tuple_leaf::new_move(other.base___tuple_leaf__.p()),
            base___tuple_leaf___: __tuple_leaf::new_move(other.base___tuple_leaf___.p()),
        }
    }
}

impl TupleImplI32_4U8 {
    #[inline]
    pub unsafe fn with___forward_args_i32(
        p1: __forward_args,
        __args: i32,
        __args_2: i32,
        __args_3: Ptr<vector<u8, allocator<u8>>>,
        __args_4: Ptr<bool>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(__args_2),
            base___tuple_leaf__: TupleLeafU8_2U8::with_value_2(__args_3),
            base___tuple_leaf___: __tuple_leaf::with_value(*__args_4),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: other.base___tuple_leaf,
            base___tuple_leaf_: other.base___tuple_leaf_,
            base___tuple_leaf__: TupleLeafU8_2U8::new_copy_2(other.base___tuple_leaf__.p()),
            base___tuple_leaf___: other.base___tuple_leaf___,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: other.base___tuple_leaf,
            base___tuple_leaf_: other.base___tuple_leaf_,
            base___tuple_leaf__: TupleLeafU8_2U8::new_move(other.base___tuple_leaf__.p()),
            base___tuple_leaf___: other.base___tuple_leaf___,
        }
    }
}

impl TupleImplFuzzExtMulPairwiseTreeSimd128 {
    #[inline]
    pub unsafe fn with_forward_args_fuzz_ext_mul_pairwise_tree(
        p1: __forward_args,
        __args: Ptr<array<Simd128, 4>>,
        __args_2: Ptr<FuzzExtMulPairwiseTree>,
        __args_3: i32,
        __args_4: bool,
    ) -> Self {
        let mut this = Self {
            base___tuple_leaf: rt::room!(__tuple_leaf<0, array<Simd128, 4>>),
            base___tuple_leaf_: rt::room!(__tuple_leaf<1, FuzzExtMulPairwiseTree>),
            base___tuple_leaf__: rt::room!(__tuple_leaf<2, i32>),
            base___tuple_leaf___: rt::room!(__tuple_leaf<3, bool>),
        };
        __tuple_leaf::<0, array<Simd128, 4>>::construct_with_move_2(&this, __args);
        *rt::base_after!(this.p(), __tuple_leaf<0, array<Simd128, 4>>, __tuple_leaf<1, FuzzExtMulPairwiseTree>).m() =
            __tuple_leaf::with_value_3(__args_2);
        this.base___tuple_leaf__ = __tuple_leaf::<2, i32>::with_value(__args_3);
        this.base___tuple_leaf___ = __tuple_leaf::<3, bool>::with_value(__args_4);
        this
    }
}

impl TupleImplI32OptionalBool {
    #[inline]
    pub unsafe fn construct_bool_optional(
        &self,
        p1: __forward_args,
        __args: optional_2<i32>,
        __args_2: optional_2<i32>,
        __args_3: Ptr<OptionalU8Vector>,
        __args_4: Ptr<optional_2<bool>>,
    ) {
        *self.p().cast::<__tuple_leaf<0, optional_2<i32>>>().m() = __tuple_leaf::with_value(__args);
        self.m().base___tuple_leaf_ = __tuple_leaf::<1, optional_2<i32>>::with_value(__args_2);
        self.base___tuple_leaf__.construct_with_move(__args_3);
        self.m().base___tuple_leaf___ = __tuple_leaf::<3, optional_2<bool>>::with_value(*__args_4);
    }
}

impl TupleImplCopyableAnyCopyableAny {
    #[inline]
    pub unsafe fn with_forward_args_copyable_any(
        p1: __forward_args,
        __args: Ptr<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>,
        __args_2: Ptr<CopyableAny>,
        __args_3: Ptr<i32>,
        __args_4: Ptr<bool>,
    ) -> Self {
        let mut this = Self {
            base___tuple_leaf: rt::room!(TupleLeafCopyableAnyTuple0CopyableAny),
            base___tuple_leaf_: rt::room!(__tuple_leaf<1, CopyableAny>),
            base___tuple_leaf__: rt::room!(__tuple_leaf<2, i32>),
            base___tuple_leaf___: rt::room!(__tuple_leaf<3, bool>),
        };
        TupleLeafCopyableAnyTuple0CopyableAny::construct_with_move(&this, __args);
        *rt::base_after!(this.p(), TupleLeafCopyableAnyTuple0CopyableAny, __tuple_leaf<1, CopyableAny>).m() =
            __tuple_leaf::with_value_2(__args_2);
        this.base___tuple_leaf__ = __tuple_leaf::<2, i32>::with_value(*__args_3);
        this.base___tuple_leaf___ = __tuple_leaf::<3, bool>::with_value(*__args_4);
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: TupleLeafCopyableAnyTuple0CopyableAny::new_copy(other.cast()),
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_copy_2(
                other.cast::<u8>().add(size_of::<TupleLeafCopyableAnyTuple0CopyableAny>()).cast(),
            ),
            base___tuple_leaf__: other.base___tuple_leaf__,
            base___tuple_leaf___: other.base___tuple_leaf___,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: TupleLeafCopyableAnyTuple0CopyableAny::new_move_2(other.cast()),
            base___tuple_leaf_: __tuple_leaf::new_move(
                other.cast::<u8>().add(size_of::<TupleLeafCopyableAnyTuple0CopyableAny>()).cast(),
            ),
            base___tuple_leaf__: other.base___tuple_leaf__,
            base___tuple_leaf___: other.base___tuple_leaf___,
        }
    }
}

impl TupleImplNodeMatcherNode {
    #[inline]
    pub unsafe fn with_forward_args_node(
        p1: __forward_args,
        __args: Ptr<Matcher<Ptr<Node>>>,
        __args_2: Ptr<Matcher<Ptr<Node>>>,
        __args_3: Ptr<Matcher<Ptr<Node>>>,
        __args_4: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_node(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_node(__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value_node(__args_3),
            base___tuple_leaf___: __tuple_leaf::with_value_node(__args_4),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::new_copy(other.cast()),
            base___tuple_leaf_: __tuple_leaf::new_copy(
                other.cast::<u8>().add(size_of::<__tuple_leaf<0, Matcher<Ptr<Node>>>>()).cast(),
            ),
            base___tuple_leaf__: __tuple_leaf::new_copy(other.base___tuple_leaf__.p()),
            base___tuple_leaf___: __tuple_leaf::new_copy(other.base___tuple_leaf___.p()),
        }
    }
}

impl TupleImplStringHasSubstrMatcher {
    #[inline]
    pub unsafe fn with___forward_args_string(
        p1: __forward_args,
        __args: Ptr<PolymorphicMatcher<EndsWithMatcher>>,
        __args_2: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
        __args_3: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
        __args_4: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_polymorphic_matcher(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_polymorphic_matcher(__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value_polymorphic_matcher(__args_3),
            base___tuple_leaf___: __tuple_leaf::with_value_polymorphic_matcher(__args_4),
        }
    }
}

impl TupleImplSimd128ArraySimd128 {
    #[inline]
    pub unsafe fn with_forward_args_simd128(
        p1: __forward_args,
        __args: WasmOpcode,
        __args_2: Ptr<array<Simd128, 3>>,
        __args_3: i32,
        __args_4: bool,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_3(__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value(__args_3),
            base___tuple_leaf___: __tuple_leaf::with_value(__args_4),
        }
    }
}

impl __tuple_impl_3<ElementOfImplCorpusType, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn with_forward_args_copyable_any(
        p1: __forward_args,
        __args: ElementOfImplCorpusType,
        __args_2: Ptr<CopyableAny>,
        __args_3: Ptr<CopyableAny>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_2(__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value_2(__args_3),
        }
    }

    #[inline]
    pub unsafe fn new_copy_element_of_impl_corpus_type(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: other.base___tuple_leaf,
            base___tuple_leaf_: __tuple_leaf::<1, CopyableAny>::new_copy_2(other.base___tuple_leaf_.p()),
            base___tuple_leaf__: __tuple_leaf::<2, CopyableAny>::new_copy_2(other.base___tuple_leaf__.p()),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: other.base___tuple_leaf,
            base___tuple_leaf_: __tuple_leaf::new_move(other.base___tuple_leaf_.p()),
            base___tuple_leaf__: __tuple_leaf::new_move(other.base___tuple_leaf__.p()),
        }
    }
}

impl __tuple_impl_3<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32> {
    #[inline]
    pub unsafe fn construct_with_forward_args_function_type(
        &self,
        p1: __forward_args,
        __args: Ptr<VariantOfImplFunctionType>,
        __args_2: Ptr<ArbitraryImplBool>,
        __args_3: Ptr<OneOfImplU32>,
    ) {
        __tuple_leaf::<0, VariantOfImplFunctionType>::construct_with_move(self, __args);
        *rt::base_after!(self.p(), __tuple_leaf<0, VariantOfImplFunctionType>, __tuple_leaf<1, ArbitraryImplBool>)
            .m() = __tuple_leaf::with_value_2(__args_2);
        self.base___tuple_leaf__.construct_with_move(__args_3);
    }

    #[inline]
    pub unsafe fn construct_move_function_type(&self, other: Ptr<Self>) {
        __tuple_leaf::<0, VariantOfImplFunctionType>::construct_move(self, other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, VariantOfImplFunctionType>, __tuple_leaf<1, ArbitraryImplBool>)
            .m() = __tuple_leaf::new_move(
            other.cast::<u8>().add(size_of::<__tuple_leaf<0, VariantOfImplFunctionType>>()).cast(),
        );
        self.base___tuple_leaf__.construct_move(other.base___tuple_leaf__.p());
    }
}

impl __tuple_impl_3<ASTNode, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn construct_with_forward_args_ast_node(
        &self,
        p1: __forward_args,
        __args: Ptr<ASTNode>,
        __args_2: Ptr<CopyableAny>,
        __args_3: Ptr<CopyableAny>,
    ) {
        __tuple_leaf::<0, ASTNode>::construct_with_move(self, __args);
        *rt::base_after!(self.p(), __tuple_leaf<0, ASTNode>, __tuple_leaf<1, CopyableAny>).m() =
            __tuple_leaf::with_value_2(__args_2);
        self.m().base___tuple_leaf__ = __tuple_leaf::<2, CopyableAny>::with_value_2(__args_3);
    }
}

impl TupleImplI32U8 {
    #[inline]
    pub unsafe fn with___forward_args_i32(
        p1: __forward_args,
        __args: i32,
        __args_2: i32,
        __args_3: Ptr<vector<u8, allocator<u8>>>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(__args_2),
            base___tuple_leaf__: TupleLeafU8_2U8::with_value_2(__args_3),
        }
    }

    #[inline]
    pub unsafe fn new_copy_i32(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: other.base___tuple_leaf,
            base___tuple_leaf_: other.base___tuple_leaf_,
            base___tuple_leaf__: TupleLeafU8_2U8::new_copy_2(other.base___tuple_leaf__.p()),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: other.base___tuple_leaf,
            base___tuple_leaf_: other.base___tuple_leaf_,
            base___tuple_leaf__: TupleLeafU8_2U8::new_move(other.base___tuple_leaf__.p()),
        }
    }
}

impl TupleImplI32OptionalUsize {
    #[inline]
    pub unsafe fn construct_with___forward_args_i32(
        &self,
        p1: __forward_args,
        __args: optional_2<i32>,
        __args_2: optional_2<i32>,
        __args_3: Ptr<OptionalU8Vector>,
    ) {
        *self.p().cast::<__tuple_leaf<0, optional_2<i32>>>().m() = __tuple_leaf::with_value(__args);
        self.m().base___tuple_leaf_ = __tuple_leaf::<1, optional_2<i32>>::with_value(__args_2);
        self.base___tuple_leaf__.construct_with_move(__args_3);
    }
}

impl TupleImplMember {
    #[inline]
    pub unsafe fn with___forward_args_member(
        p1: __forward_args,
        __args: Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>>,
        __args_2: Ptr<rt::MemberFn>,
        __args_3: Ptr<Ptr<__async_assoc_state>>,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafThreadStruct::with_value_2(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_3(__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value(*__args_3),
        }
    }
}

impl TupleImplF64 {
    #[inline]
    pub unsafe fn with___forward_args_f64(
        p1: __forward_args,
        __args: Ptr<unique_ptr<Task, default_delete<Task>>>,
        __args_2: Ptr<f64>,
        __args_3: Ptr<SourceLocation>,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafTask::with_value_2(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(*__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value(__args_3),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: TupleLeafTask::new_move(other.cast()),
            base___tuple_leaf_: other.base___tuple_leaf_,
            base___tuple_leaf__: other.base___tuple_leaf__,
        }
    }
}

impl TupleImplBoolElementOfImplCorpusType {
    #[inline]
    pub unsafe fn construct_with_forward_args_element_of_impl_corpus_type(
        &self,
        p1: __forward_args,
        __args: Ptr<VariantElementOfImplCorpusType>,
        __args_2: Ptr<bool>,
        __args_3: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>,
    ) {
        __tuple_leaf::<0, VariantElementOfImplCorpusType>::construct_with_move(self, __args);
        *rt::base_after!(self.p(), __tuple_leaf<0, VariantElementOfImplCorpusType>, __tuple_leaf<1, bool>).m() =
            __tuple_leaf::with_value(*__args_2);
        self.m().base___tuple_leaf__ = TupleLeafElementOfImplCorpusTypeVariant2::with_value(*__args_3);
    }

    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(&self, other: Ptr<Self>) {
        __tuple_leaf::<0, VariantElementOfImplCorpusType>::construct_copy(self, other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, VariantElementOfImplCorpusType>, __tuple_leaf<1, bool>).m() =
            other.base___tuple_leaf_;
        self.m().base___tuple_leaf__ = other.base___tuple_leaf__;
    }

    #[inline]
    pub unsafe fn construct_move_element_of_impl_corpus_type(&self, other: Ptr<Self>) {
        __tuple_leaf::<0, VariantElementOfImplCorpusType>::construct_move(self, other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, VariantElementOfImplCorpusType>, __tuple_leaf<1, bool>).m() =
            other.base___tuple_leaf_;
        self.m().base___tuple_leaf__ = other.base___tuple_leaf__;
    }
}

impl __tuple_impl<OneOfImplConstructorOfClosure, ArbitraryImplBool> {
    #[inline]
    pub unsafe fn construct_with_forward_args_constructor_of_closure(
        &self,
        p1: __forward_args,
        __args: Ptr<OneOfImplConstructorOfClosure>,
        __args_2: Ptr<ArbitraryImplBool>,
    ) {
        __tuple_leaf::<0, OneOfImplConstructorOfClosure>::construct_with_move(self, __args);
        *rt::base_after!(self.p(), __tuple_leaf<0, OneOfImplConstructorOfClosure>, __tuple_leaf<1, ArbitraryImplBool>).m() = __tuple_leaf::with_value_2(__args_2);
    }
}

impl TupleImplSourceLocationMatcherTask {
    #[inline]
    pub unsafe fn with_forward_args_task(
        p1: __forward_args,
        __args: Ptr<Matcher<unique_ptr<Task, default_delete<Task>>>>,
        __args_2: Ptr<Matcher<Ptr<SourceLocation>, SourceLocation>>,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafTaskMatcher::with_value_task(__args),
            base___tuple_leaf_:
                __tuple_leaf::<1, Matcher<Ptr<SourceLocation>, SourceLocation>>::with_value_source_location(__args_2),
        }
    }
}

impl TupleImplObjectMatcher {
    #[inline]
    pub unsafe fn with_forward_args_isolate(
        p1: __forward_args,
        __args: Ptr<Matcher<Ptr<Isolate>>>,
        __args_2: Ptr<Matcher<Local<Object>>>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_2(__args),
            base___tuple_leaf_: __tuple_leaf::<1, Matcher<Local<Object>>>::with_value_object(__args_2),
        }
    }
}

impl __tuple_impl<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>> {
    #[inline]
    pub unsafe fn with_forward_args_node_matcher(
        p1: __forward_args,
        __args: Ptr<Matcher<Ptr<Node>>>,
        __args_2: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_node(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_node(__args_2),
        }
    }
}

impl __tuple_impl<PolymorphicMatcher<HasSubstrMatcher>, PolymorphicMatcher<HasSubstrMatcher>> {
    #[inline]
    pub unsafe fn with___forward_args_string(
        p1: __forward_args,
        __args: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
        __args_2: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_polymorphic_matcher(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_polymorphic_matcher(__args_2),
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
    pub unsafe fn with_forward_args_machine_representation(
        p1: __forward_args,
        __args: Ptr<ParamGenerator<MachineRepresentation>>,
        __args_2: Ptr<CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_2(__args),
            base___tuple_leaf_: __tuple_leaf::<
                1,
                CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>,
            >::with_value_machine_representation(__args_2),
        }
    }
}

impl __tuple_impl_6<ValueArray<FlatTuple4<MicrotaskQueueTestConfig>>, GtestMicrotaskQueueTestEvalGenerateNameClosure> {
    #[inline]
    pub unsafe fn new(
        p1: __forward_args,
        __args: ValueArray<FlatTuple4<MicrotaskQueueTestConfig>>,
        __args_2: Ptr<GtestMicrotaskQueueTestEvalGenerateNameClosure>,
    ) -> Self {
        let this = Self { base: __tuple_leaf::with_value(__args), _of: PhantomData };
        _ = TupleLeafTrue::<1, GtestMicrotaskQueueTestEvalGenerateNameClosure>::new(__args_2);
        this
    }
}

impl TupleImplUsize<ArbitraryImplF64> {
    #[inline]
    pub unsafe fn with___forward_args_f64(p1: __forward_args, __args: Ptr<ArbitraryImplF64>) -> Self {
        Self { base: __tuple_leaf::<0, ArbitraryImplF64>::with_value_f64(__args) }
    }
}

impl TupleImplUsize<Ptr<rt::c_void>> {
    #[inline]
    pub unsafe fn with_forward_args_ptrrtcvoid(p1: __forward_args, __args: Ptr<Ptr<rt::c_void>>) -> Self {
        Self { base: __tuple_leaf::with_value_ptrrtcvoid(__args) }
    }
}

impl TupleImplUsize<string> {
    #[inline]
    pub unsafe fn with___forward_args_string(p1: __forward_args, __args: Ptr<string>) -> Self {
        Self { base: __tuple_leaf::with_value_5(__args) }
    }
}

impl TupleImplUsize<TupleCopyableAny> {
    #[inline]
    pub unsafe fn with_forward_args_copyable_any(p1: __forward_args, __args: Ptr<TupleCopyableAny>) -> Self {
        Self { base: __tuple_leaf::<0, TupleCopyableAny>::with_value_copyable_any(__args) }
    }
}

impl TupleImplUsize<Matcher<usize>> {
    #[inline]
    pub unsafe fn with___forward_args_usize(p1: __forward_args, __args: Ptr<Matcher<usize>>) -> Self {
        Self { base: __tuple_leaf::<0, Matcher<usize>>::with_value_usize(__args) }
    }
}

impl TupleImplUsize<Matcher<Ptr<Node>>> {
    #[inline]
    pub unsafe fn with_forward_args_node(p1: __forward_args, __args: Ptr<Matcher<Ptr<Node>>>) -> Self {
        Self { base: __tuple_leaf::with_value_node(__args) }
    }
}

impl __tuple_impl_3<Ptr<i8>, Ptr<i8>, Handle<objects::Object>> {
    #[inline]
    pub unsafe fn with___from_tuple(p1: __from_tuple, __t: Ptr<tuple<Ptr<i8>, Ptr<i8>, Handle<Smi>>>) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(*get_mut_0(__t)),
            base___tuple_leaf_: __tuple_leaf::with_value(*get_mut_1(__t)),
            base___tuple_leaf__: __tuple_leaf::with_value_4::<_, Smi>(*get_mut_2_2(__t)),
        }
    }
}

impl __tuple_impl_3<HeapType, HeapType, bool> {
    #[inline]
    pub unsafe fn with___from_tuple(p1: __from_tuple, __t: Ptr<tuple<IndependentHeapType, HeapType, bool>>) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_independent_heap_type(*get_mut_0(__t)),
            base___tuple_leaf_: __tuple_leaf::with_value(*get_mut_1(__t)),
            base___tuple_leaf__: __tuple_leaf::with_value(*get_mut_2_2(__t)),
        }
    }

    #[inline]
    pub unsafe fn with_from_tuple_independent_heap_type(
        p1: __from_tuple,
        __t: Ptr<tuple<IndependentHeapType, IndependentHeapType, bool>>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_independent_heap_type(*get_mut_0(__t)),
            base___tuple_leaf_: __tuple_leaf::with_value_independent_heap_type(*get_mut_1(__t)),
            base___tuple_leaf__: __tuple_leaf::with_value(*get_mut_2_2(__t)),
        }
    }
}

impl __tuple_impl<ParamGenerator<i32>, ParamGenerator<TestCaseData>> {
    #[inline]
    pub unsafe fn with_from_tuple_test_case_data(p1: __from_tuple, __t: Ptr<TupleI32ValueArray>) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_value_array::<_, ()>(
                get_copy_test_case_data_param_generator_0(__t),
            ),
            base___tuple_leaf_: __tuple_leaf::with_value_2(get_copy_test_case_data_param_generator_1(__t)),
        }
    }
}

impl __tuple_impl<ParamGenerator<MachineRepresentation>, ParamGenerator<TupleMachineRepresentationWriteBarrierKind>> {
    #[inline]
    pub unsafe fn with_from_tuple_machine_representation(
        p1: __from_tuple,
        __t: Ptr<TupleMachineRepresentationParamGeneratorMachineRepresentation>,
    ) -> Self {
        Self { base___tuple_leaf: __tuple_leaf::with_value_2(get_copy_machine_representation_param_generator_0(__t)), base___tuple_leaf_: __tuple_leaf::<1, ParamGenerator<TupleMachineRepresentationWriteBarrierKind>>::with_value_machine_representation(get_copy_machine_representation_param_generator_1(__t)) }
    }
}

impl __tuple_impl<ParamGenerator<MachineRepresentation>, ParamGenerator<WriteBarrierKind>> {
    #[inline]
    pub unsafe fn with_from_tuple_write_barrier_kind(
        p1: __from_tuple,
        __t: Ptr<TupleMachineRepresentationParamGeneratorWriteBarrierKind>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_2(get_copy_write_barrier_kind_value_array_0(__t)),
            base___tuple_leaf_: __tuple_leaf::with_value_value_array::<
                _,
                vector<WriteBarrierKind, allocator<WriteBarrierKind>>,
            >(get_copy_write_barrier_kind_value_array_1(__t)),
        }
    }
}

impl __tuple_impl<ParamGenerator<ValueType>, ParamGenerator<SharedFlag>> {
    #[inline]
    pub unsafe fn with_from_tuple_shared_flag(p1: __from_tuple, __t: Ptr<TupleIndependentValueTypeSharedFlag>) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_value_array::<_, ()>(get_copy_shared_flag_value_array_0(__t)),
            base___tuple_leaf_: __tuple_leaf::with_value_value_array::<_, vector<SharedFlag, allocator<SharedFlag>>>(
                get_copy_shared_flag_value_array_1(__t),
            ),
        }
    }
}

impl __tuple_impl<HeapType, HeapType> {
    #[inline]
    pub unsafe fn with_from_tuple_heap_type(p1: __from_tuple, __t: Ptr<TupleHeapTypeIndependentHeapType>) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(*get_mut_independent_heap_type_0_heap_type(__t)),
            base___tuple_leaf_: __tuple_leaf::with_value_independent_heap_type(
                *get_mut_independent_heap_type_1_heap_type(__t),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_from_tuple_independent_heap_type(
        p1: __from_tuple,
        __t: Ptr<TupleIndependentHeapTypeHeapType>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_independent_heap_type(*get_mut_heap_type_0(__t)),
            base___tuple_leaf_: __tuple_leaf::with_value(*get_mut_heap_type_1(__t)),
        }
    }

    #[inline]
    pub unsafe fn with_from_tuple_independent_heap_type_2(
        p1: __from_tuple,
        __t: Ptr<TupleIndependentHeapTypeIndependentHeapType>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_independent_heap_type(
                *get_mut_independent_heap_type_0_independent_heap_type(__t),
            ),
            base___tuple_leaf_: __tuple_leaf::with_value_independent_heap_type(
                *get_mut_independent_heap_type_1_independent_heap_type(__t),
            ),
        }
    }
}

impl TupleImplFuzzExtMulPairwiseTreeDomain {
    #[inline]
    pub unsafe fn construct_copy_2(&self, other: Ptr<Self>) {
        __tuple_leaf::<0, AggregateOfImplSimd128DomainSimd128Domain>::construct_copy(self, other.cast());
        rt::base_after!(self.p(), __tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>, __tuple_leaf<1, Domain<FuzzExtMulPairwiseTree>>).construct_copy(other.cast::<u8>().add(size_of::<__tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>>()).cast());
        self.base___tuple_leaf__.construct_copy(other.base___tuple_leaf__.p());
        self.base___tuple_leaf___.construct_copy(other.base___tuple_leaf___.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        __tuple_leaf::<0, AggregateOfImplSimd128DomainSimd128Domain>::construct_move(self, other.cast());
        rt::base_after!(self.p(), __tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>, __tuple_leaf<1, Domain<FuzzExtMulPairwiseTree>>).construct_move(other.cast::<u8>().add(size_of::<__tuple_leaf<0, AggregateOfImplSimd128DomainSimd128Domain>>()).cast());
        self.base___tuple_leaf__.construct_move(other.base___tuple_leaf__.p());
        self.m().base___tuple_leaf___ = __tuple_leaf::new_move(other.base___tuple_leaf___.p());
    }
}

impl TupleImplSimd128DomainUsize {
    #[inline]
    pub unsafe fn construct_copy_simd128(&self, other: Ptr<Self>) {
        __tuple_leaf::<0, Domain<Simd128>>::construct_copy(self, other.cast());
        self.base___tuple_leaf_.construct_copy(other.base___tuple_leaf_.p());
        self.base___tuple_leaf__.construct_copy(other.base___tuple_leaf__.p());
    }
}

impl TupleImplOpKindThenSettleKind {
    #[inline]
    pub unsafe fn construct_copy_then_settle_kind(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, ElementOfImpl<ThenSettleKind>>>().m() =
            __tuple_leaf::<0, ElementOfImpl<ThenSettleKind>>::new_copy_2(other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, ElementOfImpl<ThenSettleKind>>, __tuple_leaf<1, ElementOfImpl<OpKind>>).m() = __tuple_leaf::<1, ElementOfImpl<OpKind>>::new_copy_2(other.cast::<u8>().add(size_of::<__tuple_leaf<0, ElementOfImpl<ThenSettleKind>>>()).cast());
        self.m().base___tuple_leaf__ = __tuple_leaf::new_copy(other.base___tuple_leaf__.p());
    }

    #[inline]
    pub unsafe fn construct_move_then_settle_kind(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, ElementOfImpl<ThenSettleKind>>>().m() = __tuple_leaf::new_move(other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, ElementOfImpl<ThenSettleKind>>, __tuple_leaf<1, ElementOfImpl<OpKind>>).m() = __tuple_leaf::new_move(other.cast::<u8>().add(size_of::<__tuple_leaf<0, ElementOfImpl<ThenSettleKind>>>()).cast());
        self.m().base___tuple_leaf__ = __tuple_leaf::<2, ArbitraryImpl<u8>>::new_move_2(other.base___tuple_leaf__.p());
    }
}

impl __tuple_impl<InRangeImpl<i8>, ElementOfImpl<i8>> {
    #[inline]
    pub unsafe fn construct_copy_i8(&self, other: Ptr<Self>) {
        __tuple_leaf::<0, InRangeImpl<i8>>::construct_copy(self, other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, InRangeImpl<i8>>, __tuple_leaf<1, ElementOfImpl<i8>>).m() =
            __tuple_leaf::<1, ElementOfImpl<i8>>::new_copy_2(
                other.cast::<u8>().add(size_of::<__tuple_leaf<0, InRangeImpl<i8>>>()).cast(),
            );
    }
}

impl TupleImplElementOfImplCorpusTypeTuple_2 {
    #[inline]
    pub unsafe fn construct_copy_variant(&self, other: Ptr<Self>) {
        TupleLeafVariantTuple::construct_copy(self, other.cast());
        self.m().base___tuple_leaf_ = other.base___tuple_leaf_;
    }

    #[inline]
    pub unsafe fn construct_move_2(&self, other: Ptr<Self>) {
        TupleLeafVariantTuple::construct_move(self, other.cast());
        self.m().base___tuple_leaf_ = other.base___tuple_leaf_;
    }
}

impl TupleImplI32ArbitraryImplBool {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, ArbitraryImpl<i32>>>().m() =
            __tuple_leaf::<0, ArbitraryImpl<i32>>::new_move_2(other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, ArbitraryImpl<i32>>, __tuple_leaf<1, ArbitraryImpl<i32>>).m() =
            __tuple_leaf::<1, ArbitraryImpl<i32>>::new_move_2(
                other.cast::<u8>().add(size_of::<__tuple_leaf<0, ArbitraryImpl<i32>>>()).cast(),
            );
        self.base___tuple_leaf__.construct_move(other.base___tuple_leaf__.p());
        self.m().base___tuple_leaf___ = __tuple_leaf::new_move(other.base___tuple_leaf___.p());
    }
}

impl TupleImplSimd128AggregateOfImpl {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, ElementOfImplWasmOpcode>>().m() =
            __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move_2(other.cast());
        rt::base_after!(self.p(), __tuple_leaf<0, ElementOfImplWasmOpcode>, __tuple_leaf<1, AggregateOfImplSimd128DomainSimd128>).construct_move(other.cast::<u8>().add(size_of::<__tuple_leaf<0, ElementOfImplWasmOpcode>>()).cast());
        self.base___tuple_leaf__.construct_move(other.base___tuple_leaf__.p());
        self.m().base___tuple_leaf___ = __tuple_leaf::new_move(other.base___tuple_leaf___.p());
    }
}

impl TupleImplWasmOpcodeElementOfImplFuzzBinopOp {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, ElementOfImplWasmOpcode>>().m() =
            __tuple_leaf::<0, ElementOfImplWasmOpcode>::new_move_2(other.cast());
        *rt::base_after!(self.p(), __tuple_leaf<0, ElementOfImplWasmOpcode>, __tuple_leaf<1, ElementOfImplWasmOpcode>).m() = __tuple_leaf::<1, ElementOfImplWasmOpcode>::new_move_2(other.cast::<u8>().add(size_of::<__tuple_leaf<0, ElementOfImplWasmOpcode>>()).cast());
        self.base___tuple_leaf__.construct_move(other.base___tuple_leaf__.p());
        self.base___tuple_leaf___.construct_move(other.base___tuple_leaf___.p());
    }
}

impl __tuple_impl_3<CopyableAny, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::new_move(other.cast()),
            base___tuple_leaf_: __tuple_leaf::new_move(other.base___tuple_leaf_.p()),
            base___tuple_leaf__: __tuple_leaf::new_move(other.base___tuple_leaf__.p()),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleValueDomain {
    pub __base: TupleImplUsize<Domain<Value>>,
}

impl TupleValueDomain {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<Domain<Value>>) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u);
    }

    /// Copy and move constructors (including the allocator_arg_t variants)
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd128Domain {
    pub __base: __tuple_impl<Domain<Simd128>, Domain<Simd128>>,
}

impl TupleSimd128Domain {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_3(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<Domain<Simd128>>, __u_2: Ptr<Domain<Simd128>>) {
        self.__base.construct_with___forward_args_2(__forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy_3(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move_tuple_impl(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleNumTypeAggregateOfImpl {
    pub __base: __tuple_impl<AggregateOfImpl_2, MapImplSharedFlag>,
}

impl TupleNumTypeAggregateOfImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_2(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<AggregateOfImpl_2>, __u_2: Ptr<MapImplSharedFlag>) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleRecursionGroup {
    pub __base: __tuple_impl<AggregateOfImplSubType, AggregateOfImplSubType>,
}

impl TupleRecursionGroup {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_2(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<AggregateOfImplSubType>, __u_2: Ptr<AggregateOfImplSubType>) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBoolArbitraryImpl {
    pub __base: TupleImplUsize<ArbitraryImplBool>,
}

impl TupleBoolArbitraryImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(__u: Ptr<ArbitraryImplBool>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args_2(__forward_args { _empty: 0 }, __u) }
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __base: TupleImplUsize::new_move(other.__base.p()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleF64ArbitraryImpl {
    pub __base: TupleImplUsize<ArbitraryImplF64>,
}

impl TupleF64ArbitraryImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(__u: Ptr<ArbitraryImplF64>) -> Self {
        Self { __base: TupleImplUsize::<ArbitraryImplF64>::with___forward_args_f64(__forward_args { _empty: 0 }, __u) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { __base: TupleImplUsize::new_copy(other.__base.p()) } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __base: TupleImplUsize::new_move(other.__base.p()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringArbitraryImplValue {
    pub __base: __tuple_impl<ArbitraryImplString, Domain<Value>>,
}

impl TupleStringArbitraryImplValue {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_2(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<ArbitraryImplString>, __u_2: Ptr<Domain<Value>>) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringArbitraryImplString {
    pub __base: TupleImplUsize<ArbitraryImplString>,
}

impl TupleStringArbitraryImplString {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<ArbitraryImplString>) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU8ArbitraryImpl {
    pub __base: __tuple_impl<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>>,
}

impl TupleU8ArbitraryImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_2(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<ArbitraryImpl<u8>>, __u_2: Ptr<ElementOfImpl<EdgeKind>>) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy_2(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move_tuple_impl_2(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU32ArbitraryImpl {
    pub __base: TupleImplUsize<ArbitraryImpl<u32>>,
}

impl TupleU32ArbitraryImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(__u: Ptr<ArbitraryImpl<u32>>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args_move(__forward_args { _empty: 0 }, __u) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { __base: TupleImplUsize::new_copy(other.__base.p()) } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __base: TupleImplUsize::new_move(other.__base.p()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringMap {
    pub __base: TupleImplUsize<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>,
}

impl TupleStringMap {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32SetAssociativeContainerOfImpl {
    pub __base: TupleImplI32Set,
}

impl TupleI32SetAssociativeContainerOfImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_2(); }

    #[inline]
    pub unsafe fn construct(
        &self,
        __u: Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>>,
        __u_2: Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>>,
    ) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFlagBitFlagCombinationOfImpl {
    pub __base: __tuple_impl<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>,
}

impl TupleFlagBitFlagCombinationOfImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_2(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<BitFlagCombinationOfImpl>, __u_2: Ptr<BitFlagCombinationOfImpl>) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy_2(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move_tuple_impl_2(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleCopyableAnyCopyableAny {
    pub __base: __tuple_impl<CopyableAny, CopyableAny>,
}

impl TupleCopyableAnyCopyableAny {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_3(); }

    #[inline]
    pub unsafe fn new(__u: Ptr<CopyableAny>, __u_2: Ptr<CopyableAny>) -> Self {
        Self { __base: __tuple_impl::with___forward_args_2(__forward_args { _empty: 0 }, __u, __u_2) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { __base: __tuple_impl::new_copy(other.__base.p()) } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __base: __tuple_impl::new_move(other.__base.p()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleCopyableAny {
    pub __base: TupleImplUsize<CopyableAny>,
}

impl TupleCopyableAny {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(__u: Ptr<CopyableAny>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args_2(__forward_args { _empty: 0 }, __u) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { __base: TupleImplUsize::new_copy(other.__base.p()) } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __base: TupleImplUsize::new_move(other.__base.p()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleValueTypeElementOfImpl {
    pub __base: TupleImplUsize<ElementOfImpl<ValueType>>,
}

impl TupleValueTypeElementOfImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(__u: Ptr<ElementOfImpl<ValueType>>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args_move(__forward_args { _empty: 0 }, __u) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { __base: TupleImplUsize::new_copy(other.__base.p()) } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __base: TupleImplUsize::new_move(other.__base.p()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleWasmOpcodeElementOfImplFloat32 {
    pub __base: __tuple_impl<ElementOfImplWasmOpcode, Domain<Float32>>,
}

impl TupleWasmOpcodeElementOfImplFloat32 {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_2(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<ElementOfImplWasmOpcode>, __u_2: Ptr<Domain<Float32>>) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy_4(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move_tuple_impl_4(other.__base.p()); }
}

impl TupleWasmOpcodeElementOfImplSimd128 {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(&self) { self.__base.destroy_usize(); }
}

impl TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(&self) { self.__base.destroy_usize(); }

    #[inline]
    pub unsafe fn construct_with_9_values(
        &self,
        __u: Ptr<ElementOfImplWasmOpcode>,
        __u_2: Ptr<ElementOfImplWasmOpcode>,
        __u_3: Ptr<ElementOfImplWasmOpcode>,
        __u_4: Ptr<ElementOfImplWasmOpcode>,
        __u_5: Ptr<AggregateOfImplSimd128>,
        __u_6: Ptr<OneOfImplI32>,
        __u_7: Ptr<InRangeImpl<u8>>,
        __u_8: Ptr<InRangeImpl<i32>>,
        __u_9: Ptr<ArbitraryImplBool>,
    ) {
        self.__base.construct_with___forward_args(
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
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move(other.__base.p()); }
}

impl tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn construct(
        &self,
        __u: Ptr<ElementOfImplWasmOpcode>,
        __u_2: Ptr<ElementOfImplWasmOpcode>,
        __u_3: Ptr<InRangeImpl<u8>>,
        __u_4: Ptr<InRangeImpl<u8>>,
        __u_5: Ptr<ElementOfImplWasmOpcode>,
        __u_6: Ptr<ElementOfImplWasmOpcode>,
        __u_7: Ptr<InRangeImpl<u8>>,
        __u_8: Ptr<InRangeImpl<u8>>,
        __u_9: Ptr<ElementOfImplWasmOpcode>,
        __u_10: Ptr<InRangeImpl<u8>>,
        __u_11: Ptr<ArbitraryImplBool>,
        __u_12: Ptr<ElementOfImplWasmOpcode>,
        __u_13: Ptr<ArbitraryImplBool>,
    ) {
        self.__base.construct(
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
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleElementOfImplCorpusTypeCopyableAny {
    pub __base: __tuple_impl<ElementOfImplCorpusType, CopyableAny>,
}

impl TupleElementOfImplCorpusTypeCopyableAny {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_4(); }

    #[inline]
    pub unsafe fn new(__u: ElementOfImplCorpusType, __u_2: Ptr<CopyableAny>) -> Self {
        Self { __base: __tuple_impl::with___forward_args_6(__forward_args { _empty: 0 }, __u, __u_2) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { __base: __tuple_impl::new_copy_2(other.__base.p()) } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __base: __tuple_impl::new_move_3(other.__base.p()) } }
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
    pub unsafe fn destroy(&self) { self.__base.destroy_2(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<InRangeImpl<i8>>, __u_2: Ptr<ElementOfImpl<i8>>) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy_i8(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move_tuple_impl_3(other.__base.p()); }
}

impl tuple_16<InRangeImpl<u8>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn construct(
        &self,
        __u: Ptr<InRangeImpl<u8>>,
        __u_2: Ptr<InRangeImpl<u8>>,
        __u_3: Ptr<InRangeImpl<u8>>,
        __u_4: Ptr<InRangeImpl<u8>>,
        __u_5: Ptr<InRangeImpl<u8>>,
        __u_6: Ptr<InRangeImpl<u8>>,
        __u_7: Ptr<InRangeImpl<u8>>,
        __u_8: Ptr<InRangeImpl<u8>>,
        __u_9: Ptr<InRangeImpl<u8>>,
        __u_10: Ptr<InRangeImpl<u8>>,
        __u_11: Ptr<InRangeImpl<u8>>,
        __u_12: Ptr<InRangeImpl<u8>>,
        __u_13: Ptr<InRangeImpl<u8>>,
        __u_14: Ptr<InRangeImpl<u8>>,
        __u_15: Ptr<InRangeImpl<u8>>,
        __u_16: Ptr<InRangeImpl<u8>>,
    ) {
        self.__base.construct(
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
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleConstructorOfClosure {
    pub __base: __tuple_impl<MapImplNumTypeVariant, MapImplNumType>,
}

impl TupleConstructorOfClosure {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_2(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<MapImplNumTypeVariant>, __u_2: Ptr<MapImplNumType>) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFnMapImpl {
    pub __base: TupleImplUsize<MapImplValue>,
}

impl TupleFnMapImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<MapImplValue>) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleConstructorOfClosureOneOfImpl {
    pub __base: __tuple_impl<OneOfImplConstructorOfClosure, ArbitraryImplBool>,
}

impl TupleConstructorOfClosureOneOfImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_2(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<OneOfImplConstructorOfClosure>, __u_2: Ptr<ArbitraryImplBool>) {
        self.__base.construct_with_forward_args_constructor_of_closure(__forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move_tuple_impl_3(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32VectorSequenceContainerOfImpl {
    pub __base: __tuple_impl<SequenceContainerOfImplI32, InRangeImpl<i32>>,
}

impl TupleI32VectorSequenceContainerOfImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_2(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<SequenceContainerOfImplI32>, __u_2: Ptr<InRangeImpl<i32>>) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move(other.__base.p()); }
}

impl TupleEdgeSpecSequenceContainerOfImpl {
    #[inline]
    pub unsafe fn destroy_edge_spec(&self) { self.__base.destroy_usize(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSubTypeSequenceContainerOfImpl {
    pub __base: __tuple_impl<SequenceContainerOfImplConstructorOfClosureSubType, ElementOfImpl<bool, VectorBool>>,
}

impl TupleSubTypeSequenceContainerOfImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_2(); }

    #[inline]
    pub unsafe fn construct(
        &self,
        __u: Ptr<SequenceContainerOfImplConstructorOfClosureSubType>,
        __u_2: Ptr<ElementOfImpl<bool, VectorBool>>,
    ) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move_tuple_impl_3(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleNumTypeVariant {
    pub __base: TupleImplUsize<VariantOfImplNumType>,
}

impl TupleNumTypeVariant {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<VariantOfImplNumType>) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move(other.__base.p()); }
}

impl TupleI32TestCaseData {
    // What `std::get` gives of each of them.
    #[inline(always)]
    pub unsafe fn parts(self) -> (i32, TestCaseData) { (self.__base.__value, self.__base.base___tuple_leaf_.__value) }

    /// tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new(__t: i32, __t_2: Ptr<TestCaseData>) -> Self {
        Self { __base: __tuple_impl::with___forward_args_5(__forward_args { _empty: 0 }, __t, __t_2) }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleVariant {
    pub __base: TupleImplElementOfImplCorpusTypeTuple_2,
}

impl TupleVariant {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn construct(
        &self,
        __u: Ptr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>,
        __u_2: Ptr<ElementOfImplCorpusType>,
    ) {
        self.__base.construct_with___forward_args_3(__forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy_variant(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move_2(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny {
    pub __base: __tuple_impl<optional_2<usize>, OptionalCopyableAny>,
}

impl TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_4(); }

    // [tuple.cnstr]

    /// tuple() constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new() -> Self { Self { __base: __tuple_impl::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32Array {
    pub __base: TupleImplUsize<optional_3<array<i32, 4>>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32Set {
    pub __base: __tuple_impl<SetI32AllocatorI32, SetI32AllocatorI32>,
}

impl TupleI32Set {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_3(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<SetI32AllocatorI32>, __u_2: Ptr<SetI32AllocatorI32>) {
        self.__base.construct_with___forward_args_2(__forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move_tuple_impl(other.__base.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringBasicStringCopyableAny {
    pub __base: __tuple_impl<string, CopyableAny>,
}

impl TupleStringBasicStringCopyableAny {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_3(); }

    #[inline]
    pub unsafe fn new(__u: Ptr<string>, __u_2: Ptr<CopyableAny>) -> Self {
        Self { __base: __tuple_impl::with___forward_args_2(__forward_args { _empty: 0 }, __u, __u_2) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { __base: __tuple_impl::new_copy(other.__base.p()) } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __base: __tuple_impl::new_move(other.__base.p()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringBasicStringString {
    pub __base: __tuple_impl<string, string>,
}

impl TupleStringBasicStringString {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_3(); }

    #[inline]
    pub unsafe fn new(__u: Ptr<string>, __u_2: Ptr<string>) -> Self {
        Self { __base: __tuple_impl::with___forward_args_2(__forward_args { _empty: 0 }, __u, __u_2) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { __base: __tuple_impl::new_copy(other.__base.p()) } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __base: __tuple_impl::new_move(other.__base.p()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringBasicStringI8 {
    pub __base: TupleImplUsize<string>,
}

impl TupleStringBasicStringI8 {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn from_copy(__t: Ptr<string>) -> Self {
        Self { __base: TupleImplUsize::<string>::with___forward_args_string(__forward_args { _empty: 0 }, __t) }
    }

    #[inline]
    pub unsafe fn new(__u: Ptr<string>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args_2(__forward_args { _empty: 0 }, __u) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { __base: TupleImplUsize::new_copy(other.__base.p()) } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __base: TupleImplUsize::new_move(other.__base.p()) } }
}

impl TupleTuple<TupleCopyableAny> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(__u: Ptr<TupleCopyableAny>) -> Self {
        Self {
            __base: TupleImplUsize::<TupleCopyableAny>::with_forward_args_copyable_any(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { __base: TupleImplUsize::new_copy(other.__base.p()) } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __base: TupleImplUsize::new_move(other.__base.p()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU8Tuple {
    pub __base: TupleImplUsize<TupleU8ListTupleU8>,
}

impl TupleU8Tuple {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<TupleU8ListTupleU8>) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.__base.construct_move(other.__base.p()); }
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
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(
        __u: Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>>,
        __u_2: Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure>,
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
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(
        __u: Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>>,
        __u_2: Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2>,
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
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(
        __u: Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>>,
        __u_2: Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3>,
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
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(
        __u: Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>>,
        __u_2: Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4>,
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
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(
        __u: Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>>,
        __u_2: Ptr<ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure>,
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
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(
        __u: Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>>,
        __u_2: Ptr<ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2>,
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
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(
        __u: Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>>,
        __u_2: Ptr<__bind_front_t<Ptr<RuntimeWatchdog>>>,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleElementOfImplCorpusTypeVariant {
    pub __base: TupleImplUsize<variant_2<8, CopyAssignmentElementOfImplCorpusType>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleElementOfImplCorpusTypeVariantVariant {
    pub __base: __tuple_impl<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>, bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32VectorI32 {
    pub __base: TupleImplI32I32Allocator,
}

impl TupleI32VectorI32 {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(__u: Ptr<vector<i32, allocator<i32>>>, __u_2: Ptr<i32>) -> Self {
        Self { __base: TupleImplI32I32Allocator::with___forward_args_3(__forward_args { _empty: 0 }, __u, __u_2) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { __base: TupleImplI32I32Allocator::new_copy_3(other.__base.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { __base: TupleImplI32I32Allocator::new_move_2(other.__base.p()) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleModule {
    pub __base: TupleImplUsize<vector<Module, allocator<Module>>>,
}

impl TupleModule {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_usize(); }

    #[inline]
    pub unsafe fn new(__u: Ptr<vector<Module, allocator<Module>>>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args_2(__forward_args { _empty: 0 }, __u) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __base: TupleImplUsize::new_move(other.__base.p()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringHasSubstrMatcher {
    pub __base: __tuple_impl<PolymorphicMatcher<HasSubstrMatcher>, PolymorphicMatcher<HasSubstrMatcher>>,
}

impl TupleStringHasSubstrMatcher {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_3(); }

    #[inline]
    pub unsafe fn new(
        __t: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
        __t_2: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
    ) -> Self {
        Self { __base: __tuple_impl::<PolymorphicMatcher<HasSubstrMatcher>, PolymorphicMatcher<HasSubstrMatcher>>::with___forward_args_string(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBoolParamGenerator {
    pub __base: __tuple_impl<CartesianProductHolderBool, Option<unsafe fn(*mut string, TestParamInfo<TupleBoolBool>)>>,
}

impl TupleBoolParamGenerator {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(
        __u: Ptr<CartesianProductHolderBool>,
        __u_2: Option<unsafe fn(*mut string, TestParamInfo<TupleBoolBool>)>,
    ) -> Self {
        Self {
            __base: __tuple_impl::<
                CartesianProductHolderBool,
                Option<unsafe fn(*mut string, TestParamInfo<TupleBoolBool>)>,
            >::with___forward_args_move(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleTryAbortResultEqMatcher {
    pub __base: __tuple_impl<EqMatcher<TryAbortResult>, EqMatcher<TryAbortResult>>,
}

impl
    TupleParamGenerator<
        __tuple_impl_6<ParamGenerator<path>, GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure>,
    >
{
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(
        __u: Ptr<ParamGenerator<path>>,
        __u_2: Ptr<GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure>,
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
    pub unsafe fn destroy(&self) { self.__base.destroy_3(); }

    #[inline]
    pub unsafe fn new(
        __t: Ptr<ParamGenerator<MachineRepresentation>>,
        __t_2: Ptr<CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>>,
    ) -> Self {
        Self {
            __base: __tuple_impl::<
                ParamGenerator<MachineRepresentation>,
                CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>,
            >::with_forward_args_machine_representation(__forward_args { _empty: 0 }, __t, __t_2),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __base: __tuple_impl::new_move(other.__base.p()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleMachineRepresentationParamGeneratorWriteBarrierKind {
    pub __base: TupleImplWriteBarrierKind,
}

impl TupleMachineRepresentationParamGeneratorWriteBarrierKind {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(
        __t: Ptr<ParamGenerator<MachineRepresentation>>,
        __t_2: Ptr<ValueArray<FlatTuple<WriteBarrierKind>>>,
    ) -> Self {
        Self { __base: TupleImplWriteBarrierKind::with___forward_args_3(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { __base: TupleImplWriteBarrierKind::new_copy_3(other.__base.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { __base: TupleImplWriteBarrierKind::new_move_2(other.__base.p()) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32ValueArray {
    pub __base: TupleImplTestCaseData,
}

impl TupleI32ValueArray {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_4(); }

    #[inline]
    pub unsafe fn new(__t: ValueArray<FlatTuple3<i32>>, __t_2: Ptr<ParamGenerator<TestCaseData>>) -> Self {
        Self { __base: TupleImplTestCaseData::with___forward_args_6(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { __base: TupleImplTestCaseData::new_move_3(other.__base.p()) }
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
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new(__u: Ptr<ModuleGraphSpec>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args_move(__forward_args { _empty: 0 }, __u) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __base: TupleImplUsize::new_move(other.__base.p()) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIsolateU32 {
    pub __base: __tuple_impl<Ptr<Isolate>, u32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFnFunctionRef {
    pub __base: TupleImplUsize<FunctionRef<unsafe fn(usize) -> bool>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU32FormattedStringPartU32 {
    pub __base: TupleImplI8ArrayU32,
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
    pub unsafe fn parts(self) -> (HeapType, HeapType) { (self.__base.__value, self.__base.base___tuple_leaf_.__value) }

    #[inline]
    pub unsafe fn with_value(__u: HeapType, __u_2: HeapType) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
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
        (self.__base.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[inline]
    pub unsafe fn new(__t: ValueType, __t_2: SharedFlag) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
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

impl TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional {
    #[inline]
    pub unsafe fn construct(&self) { self.__base.construct(); }
}

impl TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple {
    #[inline]
    pub unsafe fn construct(&self) { self.__base.construct(); }
}

impl TupleU8Optional {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __base: TupleImplElementOfImplCorpusTypeOptionalElementOfImplCorpusTypeTuple::new() }
    }
}

impl TupleCopyableAnyOptional {
    #[inline]
    pub unsafe fn new_copyable_any() -> Self { Self { __base: TupleImplCopyableAnyOptional::new_usize() } }
}

impl TupleElementOfImplCorpusTypeOptionalTuple {
    #[inline]
    pub unsafe fn new() -> Self { Self { __base: TupleImplBoolOptional::new_usize() } }
}

impl tuple_16<optional_2<u8>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __base: __tuple_impl_9::<optional_2<u8>>::new() } }

    #[inline]
    pub unsafe fn with_16_values_and_value(
        __u: optional_2<u8>,
        __u_2: optional_2<u8>,
        __u_3: optional_2<u8>,
        __u_4: optional_2<u8>,
        __u_5: optional_2<u8>,
        __u_6: optional_2<u8>,
        __u_7: optional_2<u8>,
        __u_8: optional_2<u8>,
        __u_9: optional_2<u8>,
        __u_10: optional_2<u8>,
        __u_11: optional_2<u8>,
        __u_12: optional_2<u8>,
        __u_13: optional_2<u8>,
        __u_14: optional_2<u8>,
        __u_15: optional_2<u8>,
        __u_16: optional_2<u8>,
    ) -> Self {
        Self {
            __base: __tuple_impl_9::with___forward_args(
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
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleF64 {
    #[inline]
    pub unsafe fn new(__t: f64) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleF32 {
    #[inline]
    pub unsafe fn from_copy(__t: f32) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }

    #[inline]
    pub unsafe fn new(__u: f32) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleI32I32 {
    #[inline]
    pub unsafe fn new(__t: i32, __t_2: i32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl tuple_1<Ptr<rt::c_void>> {
    #[inline]
    pub unsafe fn from_ptrrtcvoid(__t: Ptr<Ptr<rt::c_void>>) -> Self {
        Self {
            __base: TupleImplUsize::<Ptr<rt::c_void>>::with_forward_args_ptrrtcvoid(__forward_args { _empty: 0 }, __t),
        }
    }
}

impl TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>> {
    #[inline]
    pub unsafe fn new(__t: Ptr<Matcher<Ptr<Node>>>, __t_2: Ptr<Matcher<Ptr<Node>>>) -> Self {
        Self { __base: __tuple_impl::with___forward_args_2(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleStringEndsWithMatcher {
    #[inline]
    pub unsafe fn with_4_values_string(
        __t: Ptr<PolymorphicMatcher<EndsWithMatcher>>,
        __t_2: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
        __t_3: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
        __t_4: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
    ) -> Self {
        Self {
            __base: TupleImplStringHasSubstrMatcher::with___forward_args_string(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
                __t_3,
                __t_4,
            ),
        }
    }
}

impl TupleTryAbortResultEqMatcher {
    #[inline]
    pub unsafe fn new(__t: EqMatcher<TryAbortResult>, __t_2: EqMatcher<TryAbortResult>) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleIndependentValueTypeSharedFlag {
    #[inline]
    pub unsafe fn new(
        __t: Ptr<ValueArray<FlatTuple11<IndependentValueType, IndependentHeapType>>>,
        __t_2: ValueArray<FlatTuple<SharedFlag>>,
    ) -> Self {
        Self { __base: TupleImplSharedFlagValueArray::with___forward_args_4(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleMachineRepresentationMachineRepresentation {
    #[inline]
    pub unsafe fn new(__t: MachineRepresentation, __t_2: TupleMachineRepresentationWriteBarrierKind) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleMachineRepresentationMachineType {
    #[inline]
    pub unsafe fn new(__t: MachineRepresentation, __t_2: MachineType) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleMachineRepresentationWriteBarrierKind {
    #[inline]
    pub unsafe fn new(__t: MachineRepresentation, __t_2: WriteBarrierKind) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleParameterType {
    #[inline]
    pub unsafe fn new(__t: ParameterType, __t_2: i32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleIndependentHeapTypeIndependentHeapType {
    #[inline]
    pub unsafe fn new(__t: IndependentHeapType, __t_2: IndependentHeapType) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleUsize<IntervalClosedClosedTag> {
    #[inline]
    pub unsafe fn new(__u: IntervalClosedClosedTag, __u_2: usize, __u_3: usize) -> Self {
        Self { __base: __tuple_impl_3_2::new(__forward_args { _empty: 0 }, __u, __u_2, __u_3), _of: PhantomData }
    }
}

impl TupleI8 {
    #[inline]
    pub unsafe fn new(__u: i8) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleEmbedderStackState {
    #[inline]
    pub unsafe fn new(__u: EmbedderStackState) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleGCConfig {
    #[inline]
    pub unsafe fn new(__u: GCConfig) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleF64F64 {
    #[inline]
    pub unsafe fn new(__u: f64, __u_2: f64) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn with_4_values_0_copyable_any(
        __u: Ptr<CopyableAny>,
        __u_2: Ptr<CopyableAny>,
        __u_3: Ptr<CopyableAny>,
        __u_4: Ptr<CopyableAny>,
    ) -> Self {
        Self {
            __base:
                TupleImplUsize_2::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>::with_forward_args_copyable_any(
                    __forward_args { _empty: 0 },
                    __u,
                    __u_2,
                    __u_3,
                    __u_4,
                ),
        }
    }
}

impl tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn with_3_values_0_copyable_any(
        __u: ElementOfImplCorpusType,
        __u_2: Ptr<CopyableAny>,
        __u_3: Ptr<CopyableAny>,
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
}

impl tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny> {
    #[inline]
    pub unsafe fn with_4_values_0_element_of_impl_corpus_type(
        __u: ElementOfImplCorpusType,
        __u_2: ElementOfImplCorpusType,
        __u_3: Ptr<CopyableAny>,
        __u_4: Ptr<CopyableAny>,
    ) -> Self {
        Self { __base: TupleImplUsize_2::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>::with_forward_args_element_of_impl_corpus_type(__forward_args { _empty: 0 }, __u, __u_2, __u_3, __u_4) }
    }
}

impl TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny {
    #[inline]
    pub unsafe fn new_element_of_impl_corpus_type(
        __u: ElementOfImplCorpusType,
        __u_2: ElementOfImplCorpusType,
        __u_3: ElementOfImplCorpusType,
        __u_4: ElementOfImplCorpusType,
        __u_5: Ptr<TupleCopyableAnyCopyableAny>,
        __u_6: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>,
        __u_7: Ptr<u8>,
        __u_8: Ptr<i32>,
        __u_9: Ptr<bool>,
    ) -> Self {
        Self {
            __base: TupleImplElementOfImplCorpusTypeCopyableAnyCopyableAny::new(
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
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { __base: TupleImplElementOfImplCorpusTypeCopyableAnyCopyableAny::new_copy(other.__base.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { __base: TupleImplElementOfImplCorpusTypeCopyableAnyCopyableAny::new_move(other.__base.p()) }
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

impl TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny {
    #[inline]
    pub unsafe fn with_4_values_0_copyable_any_tuple(
        __u: ElementOfImplCorpusType,
        __u_2: Ptr<tuple<CopyableAny, CopyableAny, CopyableAny>>,
        __u_3: Ptr<i32>,
        __u_4: Ptr<bool>,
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

impl TupleElementOfImplCorpusTypeU8 {
    #[inline]
    pub unsafe fn new(__u: ElementOfImplCorpusType, __u_2: u8) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleI32I32U8Allocator {
    #[inline]
    pub unsafe fn with_4_values_0_i32(
        __u: i32,
        __u_2: i32,
        __u_3: Ptr<vector<u8, allocator<u8>>>,
        __u_4: Ptr<bool>,
    ) -> Self {
        Self {
            __base: TupleImplI32_4U8::with___forward_args_i32(__forward_args { _empty: 0 }, __u, __u_2, __u_3, __u_4),
        }
    }
}

impl TupleI32I32U8 {
    #[inline]
    pub unsafe fn with_3_values_0_i32(__u: i32, __u_2: i32, __u_3: Ptr<vector<u8, allocator<u8>>>) -> Self {
        Self { __base: TupleImplI32U8::with___forward_args_i32(__forward_args { _empty: 0 }, __u, __u_2, __u_3) }
    }
}

impl TupleArray<array<i32, 4>> {
    #[inline]
    pub unsafe fn from_i32(__u: array<i32, 4>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleSimd128ArraySimd128 {
    #[inline]
    pub unsafe fn with_4_values_0_fuzz_ext_mul_pairwise_tree(
        __u: Ptr<array<Simd128, 4>>,
        __u_2: Ptr<FuzzExtMulPairwiseTree>,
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

impl TupleI32Array {
    #[inline]
    pub unsafe fn new(__u: Ptr<optional_3<array<i32, 4>>>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args_3(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleOptionalOptional<OptionalStringBasicString, OptionalStringBasicString> {
    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<OptionalStringBasicString>, __u_2: Ptr<OptionalStringBasicString>) {
        self.__base.construct_with___forward_args_2(__forward_args { _empty: 0 }, __u, __u_2);
    }
}

impl TupleOptional<OptionalStringBasicString> {
    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<OptionalStringBasicString>) {
        self.__base.construct_with___forward_args(__forward_args { _empty: 0 }, __u);
    }
}

impl TupleOptionalOptional_2<OptionalI32Vector, optional_2<i32>> {
    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<OptionalI32Vector>, __u_2: Ptr<optional_2<i32>>) {
        self.__base.construct_with___forward_args_3(__forward_args { _empty: 0 }, __u, __u_2);
    }
}

impl TupleCopyableAnyTupleCopyableAny {
    #[inline]
    pub unsafe fn with_4_values_0_copyable_any(
        __u: Ptr<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>,
        __u_2: Ptr<CopyableAny>,
        __u_3: Ptr<i32>,
        __u_4: Ptr<bool>,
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

impl TupleTuple<tuple_1_3> {
    #[inline]
    pub unsafe fn new(__u: tuple_1_3) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleElementOfImplCorpusTypeTuple {
    #[inline]
    pub unsafe fn new(__u: Ptr<TupleElementOfImplCorpusTypeVariantVariant>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args_move(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleThreadStructMember {
    #[inline]
    pub unsafe fn with_3_values_0_member(
        __u: Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>>,
        __u_2: Ptr<rt::MemberFn>,
        __u_3: Ptr<Ptr<__async_assoc_state>>,
    ) -> Self {
        Self { __base: TupleImplMember::with___forward_args_member(__forward_args { _empty: 0 }, __u, __u_2, __u_3) }
    }
}

impl TupleTask {
    #[inline]
    pub unsafe fn with_3_values_0_f64(
        __u: Ptr<unique_ptr<Task, default_delete<Task>>>,
        __u_2: Ptr<f64>,
        __u_3: Ptr<SourceLocation>,
    ) -> Self {
        Self { __base: TupleImplF64::with___forward_args_f64(__forward_args { _empty: 0 }, __u, __u_2, __u_3) }
    }
}

impl TupleElementOfImplCorpusTypeVariant {
    #[inline]
    pub unsafe fn new(__u: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusType>>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args_3(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleElementOfImplCorpusTypeVariantVariant {
    #[inline]
    pub unsafe fn new(__u: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>, __u_2: bool) -> Self {
        Self { __base: __tuple_impl::with___forward_args_move_2(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleMatcher<Matcher<usize>> {
    #[inline]
    pub unsafe fn from_usize(__u: Ptr<Matcher<usize>>) -> Self {
        Self { __base: TupleImplUsize::<Matcher<usize>>::with___forward_args_usize(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleNodeMatcherNode {
    #[inline]
    pub unsafe fn with_4_values_0_node(
        __u: Ptr<Matcher<Ptr<Node>>>,
        __u_2: Ptr<Matcher<Ptr<Node>>>,
        __u_3: Ptr<Matcher<Ptr<Node>>>,
        __u_4: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        Self {
            __base: TupleImplNodeMatcherNode::with_forward_args_node(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
                __u_4,
            ),
        }
    }
}

impl TupleMatcher<Matcher<Ptr<Node>>> {
    #[inline]
    pub unsafe fn from_node(__u: Ptr<Matcher<Ptr<Node>>>) -> Self {
        Self { __base: TupleImplUsize::<Matcher<Ptr<Node>>>::with_forward_args_node(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleFlagAndName {
    #[inline]
    pub unsafe fn new(
        __u: Ptr<ValueArray<FlatTuple4<FlagAndName>>>,
        __u_2: Option<unsafe fn(*mut string, TestParamInfo<FlagAndName>)>,
    ) -> Self {
        Self { __base: TupleImplFnFlagAndName::with___forward_args_move_2(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleMicrotaskQueueTestConfig {
    #[inline]
    pub unsafe fn new(
        __u: ValueArray<FlatTuple4<MicrotaskQueueTestConfig>>,
        __u_2: Ptr<GtestMicrotaskQueueTestEvalGenerateNameClosure>,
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
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleIsolateU32 {
    #[inline]
    pub unsafe fn new(__u: Ptr<Isolate>, __u_2: u32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleFnFunctionRef {
    #[inline]
    pub unsafe fn new(__u: FunctionRef<unsafe fn(usize) -> bool>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleU32FormattedStringPartU32 {
    #[inline]
    pub unsafe fn new(__u: FormattedStringPart<u32>, __u_2: FormattedStringPartI8<[i8; 5]>) -> Self {
        Self { __base: TupleImplI8ArrayU32::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleHeapTypeIndependentHeapType {
    #[inline]
    pub unsafe fn new(__u: HeapType, __u_2: IndependentHeapType) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleIndependentHeapTypeHeapType {
    #[inline]
    pub unsafe fn new(__u: IndependentHeapType, __u_2: HeapType) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleWasmOpcodeBoolSimd128 {
    #[inline]
    pub unsafe fn with_4_values_0_simd128(
        __u: WasmOpcode,
        __u_2: Ptr<array<Simd128, 3>>,
        __u_3: i32,
        __u_4: bool,
    ) -> Self {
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
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleWasmOpcodeFuzzBinopOpFuzzBinopOp {
    #[inline]
    pub unsafe fn with_4_values_0_wasm_opcode(
        __u: WasmOpcode,
        __u_2: WasmOpcode,
        __u_3: Simd128,
        __u_4: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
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

impl rt::Destroy for TupleCopyableAnyCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAnyCopyableAny) { TupleCopyableAnyCopyableAny::destroy(&*this) }
}

impl rt::Destroy for TupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleCopyableAny) { TupleCopyableAny::destroy(&*this) }
}

impl rt::Destroy for TupleElementOfImplCorpusTypeCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleElementOfImplCorpusTypeCopyableAny) {
        TupleElementOfImplCorpusTypeCopyableAny::destroy(&*this)
    }
}

impl rt::Destroy for TupleVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleVariant) { TupleVariant::destroy(&*this) }
}

impl rt::Destroy for TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny) {
        TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny::destroy(&*this)
    }
}

impl rt::Destroy for TupleI32Set {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleI32Set) { TupleI32Set::destroy(&*this) }
}

impl rt::Destroy for TupleStringBasicStringCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleStringBasicStringCopyableAny) {
        TupleStringBasicStringCopyableAny::destroy(&*this)
    }
}

impl rt::Destroy for TupleStringBasicStringString {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleStringBasicStringString) { TupleStringBasicStringString::destroy(&*this) }
}

impl rt::Destroy for TupleStringBasicStringI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleStringBasicStringI8) { TupleStringBasicStringI8::destroy(&*this) }
}

impl rt::Destroy for TupleTuple<TupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleTuple<TupleCopyableAny>) { TupleTuple::<TupleCopyableAny>::destroy(&*this) }
}

impl rt::Destroy for TupleU8Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleU8Tuple) { TupleU8Tuple::destroy(&*this) }
}

impl rt::Destroy for TupleI32VectorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleI32VectorI32) { TupleI32VectorI32::destroy(&*this) }
}

impl rt::Destroy for TupleModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleModule) { TupleModule::destroy(&*this) }
}

impl rt::Destroy for TupleBoolParamGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleBoolParamGenerator) { TupleBoolParamGenerator::destroy(&*this) }
}

impl rt::Destroy
    for TupleParamGenerator<
        __tuple_impl_6<ParamGenerator<path>, GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut TupleParamGenerator<
            __tuple_impl_6<ParamGenerator<path>, GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure>,
        >,
    ) {
        TupleParamGenerator::<
            __tuple_impl_6<ParamGenerator<path>, GtestAllGoldenBytecodeGeneratorTestEvalGenerateNameClosure>,
        >::destroy(&*this)
    }
}

impl rt::Destroy for TupleParamGenerator<TupleImplUsize<ParamGenerator<ElementAccess>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleParamGenerator<TupleImplUsize<ParamGenerator<ElementAccess>>>) {
        TupleParamGenerator::<TupleImplUsize<ParamGenerator<ElementAccess>>>::destroy(&*this)
    }
}

impl rt::Destroy for TupleParamGenerator<TupleImplUsize<ParamGenerator<SharedOperator>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleParamGenerator<TupleImplUsize<ParamGenerator<SharedOperator>>>) {
        TupleParamGenerator::<TupleImplUsize<ParamGenerator<SharedOperator>>>::destroy(&*this)
    }
}

impl rt::Destroy for TupleParamGenerator<TupleImplUsize<ParamGenerator<js_operator_unittest::SharedOperator>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut TupleParamGenerator<TupleImplUsize<ParamGenerator<js_operator_unittest::SharedOperator>>>,
    ) {
        TupleParamGenerator::<TupleImplUsize<ParamGenerator<js_operator_unittest::SharedOperator>>>::destroy(&*this)
    }
}

impl rt::Destroy for TupleParamGenerator<TupleImplUsize<ParamGenerator<PureOperator>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleParamGenerator<TupleImplUsize<ParamGenerator<PureOperator>>>) {
        TupleParamGenerator::<TupleImplUsize<ParamGenerator<PureOperator>>>::destroy(&*this)
    }
}

impl rt::Destroy for TupleParamGenerator<TupleImplUsize<ParamGenerator<BinaryOperation>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleParamGenerator<TupleImplUsize<ParamGenerator<BinaryOperation>>>) {
        TupleParamGenerator::<TupleImplUsize<ParamGenerator<BinaryOperation>>>::destroy(&*this)
    }
}

impl rt::Destroy for TupleParamGenerator<TupleImplUsize<ParamGenerator<LoadWithToInt64Extension>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleParamGenerator<TupleImplUsize<ParamGenerator<LoadWithToInt64Extension>>>) {
        TupleParamGenerator::<TupleImplUsize<ParamGenerator<LoadWithToInt64Extension>>>::destroy(&*this)
    }
}

impl rt::Destroy for TupleParamGenerator<TupleImplUsize<ParamGenerator<MachInst2>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleParamGenerator<TupleImplUsize<ParamGenerator<MachInst2>>>) {
        TupleParamGenerator::<TupleImplUsize<ParamGenerator<MachInst2>>>::destroy(&*this)
    }
}

impl rt::Destroy for TupleParamGenerator<TupleImplUsize<ParamGenerator<MemoryAccess>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleParamGenerator<TupleImplUsize<ParamGenerator<MemoryAccess>>>) {
        TupleParamGenerator::<TupleImplUsize<ParamGenerator<MemoryAccess>>>::destroy(&*this)
    }
}

impl rt::Destroy for TupleParamGenerator<TupleImplUsize<ParamGenerator<AddOrSub128>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleParamGenerator<TupleImplUsize<ParamGenerator<AddOrSub128>>>) {
        TupleParamGenerator::<TupleImplUsize<ParamGenerator<AddOrSub128>>>::destroy(&*this)
    }
}

impl rt::Destroy for TupleParamGenerator<TupleImplUsize<ParamGenerator<ArchShuffle>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleParamGenerator<TupleImplUsize<ParamGenerator<ArchShuffle>>>) {
        TupleParamGenerator::<TupleImplUsize<ParamGenerator<ArchShuffle>>>::destroy(&*this)
    }
}

impl rt::Destroy for TupleParamGenerator<TupleImplUsize<ParamGenerator<BoundedLoop>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleParamGenerator<TupleImplUsize<ParamGenerator<BoundedLoop>>>) {
        TupleParamGenerator::<TupleImplUsize<ParamGenerator<BoundedLoop>>>::destroy(&*this)
    }
}

impl rt::Destroy for TupleParamGenerator<TupleImplUsize<ParamGenerator<BoundedPartialLoop>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleParamGenerator<TupleImplUsize<ParamGenerator<BoundedPartialLoop>>>) {
        TupleParamGenerator::<TupleImplUsize<ParamGenerator<BoundedPartialLoop>>>::destroy(&*this)
    }
}

impl rt::Destroy for TupleParamGenerator<TupleImplUsize<ParamGenerator<OverflowBinopOp>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleParamGenerator<TupleImplUsize<ParamGenerator<OverflowBinopOp>>>) {
        TupleParamGenerator::<TupleImplUsize<ParamGenerator<OverflowBinopOp>>>::destroy(&*this)
    }
}

impl rt::Destroy for TupleParamGenerator<TupleImplUsize<ParamGenerator<ShuffleWithZeroInput>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleParamGenerator<TupleImplUsize<ParamGenerator<ShuffleWithZeroInput>>>) {
        TupleParamGenerator::<TupleImplUsize<ParamGenerator<ShuffleWithZeroInput>>>::destroy(&*this)
    }
}

impl rt::Destroy for TupleParamGenerator<TupleImplUsize<ParamGenerator<SwizzleConstants>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleParamGenerator<TupleImplUsize<ParamGenerator<SwizzleConstants>>>) {
        TupleParamGenerator::<TupleImplUsize<ParamGenerator<SwizzleConstants>>>::destroy(&*this)
    }
}

impl rt::Destroy for TupleModuleGraphSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleModuleGraphSpec) { TupleModuleGraphSpec::destroy(&*this) }
}

// get

#[inline]
pub unsafe fn get_mut_bool_0(__t: Ptr<TupleBoolBool>) -> Ptr<bool> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_i8_tuple(__t: Ptr<TupleI8>) -> Ptr<i8> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_fuzz_ext_mul_pairwise_op_0(__t: Ptr<TupleFuzzExtMulPairwiseOp>) -> Ptr<FuzzExtMulPairwiseOp> {
    __tuple_leaf::<0, Ptr<FuzzExtMulPairwiseOp>>::get_mut_2(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_f64_0(__t: Ptr<TupleF64F64>) -> Ptr<f64> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_f64_tuple(__t: Ptr<TupleF64>) -> Ptr<f64> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_f32_0(__t: Ptr<TupleF32F32>) -> Ptr<f32> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_f32_tuple(__t: Ptr<TupleF32>) -> Ptr<f32> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_value_tuple(__t: Ptr<TupleValueDomain>) -> Ptr<Domain<Value>> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_simd128_0(__t: Ptr<TupleSimd128Domain>) -> Ptr<Domain<Simd128>> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_constructor_of_closure_0_num_type(
    __t: Ptr<TupleNumTypeAggregateOfImpl>,
) -> Ptr<AggregateOfImpl_2> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_recursion_group_0(__t: Ptr<TupleRecursionGroup>) -> Ptr<AggregateOfImplSubType> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_bool_ref(__t: Ptr<TupleBoolArbitraryImpl>) -> Ptr<ArbitraryImplBool> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_f64_arbitrary_impl(__t: Ptr<TupleF64ArbitraryImpl>) -> Ptr<ArbitraryImplF64> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_value_0(__t: Ptr<TupleStringArbitraryImplValue>) -> Ptr<ArbitraryImplString> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_string_arbitrary_impl(__t: Ptr<TupleStringArbitraryImplString>) -> Ptr<ArbitraryImplString> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_edge_kind_0(__t: Ptr<TupleU8ArbitraryImpl>) -> Ptr<ArbitraryImpl<u8>> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_u32_arbitrary_impl(__t: Ptr<TupleU32ArbitraryImpl>) -> Ptr<ArbitraryImpl<u32>> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_string_map(
    __t: Ptr<TupleStringMap>,
) -> Ptr<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_associative_container_of_impl_0(
    __t: Ptr<TupleI32SetAssociativeContainerOfImpl>,
) -> Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>> {
    TupleLeafI32Set0::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_flag_0(__t: Ptr<TupleFlagBitFlagCombinationOfImpl>) -> Ptr<BitFlagCombinationOfImpl> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_copyable_any_tuple(__t: Ptr<TupleCopyableAny>) -> Ptr<CopyableAny> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_value_type(__t: Ptr<TupleValueTypeElementOfImpl>) -> Ptr<ElementOfImpl<ValueType>> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_float32_domain_0(__t: Ptr<TupleWasmOpcodeElementOfImplFloat32>) -> Ptr<ElementOfImplWasmOpcode> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_i8_element_of_impl_0(__t: Ptr<TupleI8InRangeImpl>) -> Ptr<InRangeImpl<i8>> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_u8_in_range_impl_0(__t: Ptr<tuple_16<InRangeImpl<u8>>>) -> Ptr<InRangeImpl<u8>> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_constructor_of_closure_0_constructor_of_closure(
    __t: Ptr<TupleConstructorOfClosure>,
) -> Ptr<MapImplNumTypeVariant> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_fn(__t: Ptr<TupleFnMapImpl>) -> Ptr<MapImplValue> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_bool_arbitrary_impl_0(
    __t: Ptr<TupleConstructorOfClosureOneOfImpl>,
) -> Ptr<OneOfImplConstructorOfClosure> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_in_range_impl_0(
    __t: Ptr<TupleI32VectorSequenceContainerOfImpl>,
) -> Ptr<SequenceContainerOfImplI32> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_bool_element_of_impl_0(
    __t: Ptr<TupleSubTypeSequenceContainerOfImpl>,
) -> Ptr<SequenceContainerOfImplConstructorOfClosureSubType> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_num_type(__t: Ptr<TupleNumTypeVariant>) -> Ptr<VariantOfImplNumType> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_i64_0(__t: Ptr<TupleI64>) -> Ptr<i64> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_isize_0(__t: Ptr<TupleIsize>) -> Ptr<isize> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_i16_0(__t: Ptr<TupleI16I16>) -> Ptr<i16> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_copyable_any_optional_0(
    __t: Ptr<TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny>,
) -> Ptr<optional_2<usize>> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_ref(__t: Ptr<TupleI32Array>) -> Ptr<optional_3<array<i32, 4>>> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_bool_optional_0(
    __t: Ptr<TupleElementOfImplCorpusTypeOptionalTuple>,
) -> Ptr<
    optional<
        variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
    >,
> {
    TupleLeafElementOfImplCorpusTypeOptional::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_u8_optional_0(__t: Ptr<tuple_16<optional_2<u8>>>) -> Ptr<optional_2<u8>> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_i32_set_0(__t: Ptr<TupleI32Set>) -> Ptr<SetI32AllocatorI32> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_string_basic_string_0(__t: Ptr<TupleStringBasicStringString>) -> Ptr<string> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_string_tuple(__t: Ptr<TupleStringBasicStringI8>) -> Ptr<string> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_element_of_impl_corpus_type_tuple(__t: Ptr<TupleTuple<tuple_1_3>>) -> Ptr<tuple_1_3> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_test_body_closure_0(
    __t: Ptr<TupleThreadStructTestBodyClosure>,
) -> Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>> {
    TupleLeafThreadStruct::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_test_body_closure_0_2(
    __t: Ptr<TupleThreadStructTestBodyClosure_2>,
) -> Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>> {
    TupleLeafThreadStruct::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_test_body_closure_0_3(
    __t: Ptr<TupleThreadStructTestBodyClosure_3>,
) -> Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>> {
    TupleLeafThreadStruct::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_test_body_closure_0_4(
    __t: Ptr<TupleThreadStructTestBodyClosure_4>,
) -> Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>> {
    TupleLeafThreadStruct::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_test_body_closure_0_5(
    __t: Ptr<TupleThreadStructTestBodyClosure_5>,
) -> Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>> {
    TupleLeafThreadStruct::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_test_body_closure_0_6(
    __t: Ptr<TupleThreadStructTestBodyClosure_6>,
) -> Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>> {
    TupleLeafThreadStruct::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_member_0(
    __t: Ptr<TupleThreadStructMemberBindFrontT>,
) -> Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>> {
    TupleLeafThreadStruct::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_element_of_impl_corpus_type_variant(
    __t: Ptr<TupleElementOfImplCorpusTypeVariant>,
) -> Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusType>> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_0(__t: Ptr<TupleI32VectorI32>) -> Ptr<vector<i32, allocator<i32>>> {
    TupleLeafI32VectorI32::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_module(__t: Ptr<TupleModule>) -> Ptr<vector<Module, allocator<Module>>> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_u8_0(__t: Ptr<TupleU8U8>) -> Ptr<u8> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_u32_0(__t: Ptr<TupleU32U32>) -> Ptr<u32> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_u64_0(__t: Ptr<TupleU64>) -> Ptr<u64> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_usize_0(__t: Ptr<TupleUsizeUsize>) -> Ptr<usize> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_u16_0(__t: Ptr<TupleU16U16>) -> Ptr<u16> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_module_graph_spec(__t: Ptr<TupleModuleGraphSpec>) -> Ptr<ModuleGraphSpec> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_independent_heap_type_0_heap_type(__t: Ptr<TupleHeapTypeIndependentHeapType>) -> Ptr<HeapType> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_heap_type_0(__t: Ptr<TupleIndependentHeapTypeHeapType>) -> Ptr<IndependentHeapType> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_independent_heap_type_0_independent_heap_type(
    __t: Ptr<TupleIndependentHeapTypeIndependentHeapType>,
) -> Ptr<IndependentHeapType> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_float32_0(__t: Ptr<TupleWasmOpcode>) -> Ptr<WasmOpcode> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_wasm_opcode_0(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<WasmOpcode> {
    __tuple_leaf::<0, u32>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_u8_optional_10(__t: Ptr<tuple_16<optional_2<u8>>>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf__________.get_mut()
}

#[inline]
pub unsafe fn get_mut_u8_optional_11(__t: Ptr<tuple_16<optional_2<u8>>>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf___________.get_mut()
}

#[inline]
pub unsafe fn get_mut_u8_optional_12(__t: Ptr<tuple_16<optional_2<u8>>>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf____________.get_mut()
}

#[inline]
pub unsafe fn get_mut_u8_optional_13(__t: Ptr<tuple_16<optional_2<u8>>>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf_____________.get_mut()
}

#[inline]
pub unsafe fn get_mut_u8_optional_14(__t: Ptr<tuple_16<optional_2<u8>>>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf______________.get_mut()
}

#[inline]
pub unsafe fn get_mut_u8_optional_15(__t: Ptr<tuple_16<optional_2<u8>>>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf_______________.get_mut()
}

#[inline]
pub unsafe fn get_mut_bool_1(__t: Ptr<TupleBoolBool>) -> Ptr<bool> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_fuzz_ext_mul_pairwise_op_1(__t: Ptr<TupleFuzzExtMulPairwiseOp>) -> Ptr<FuzzExtMulPairwiseOp> {
    __t.__base.base___tuple_leaf_.get_mut_2()
}

#[inline]
pub unsafe fn get_mut_f64_1(__t: Ptr<TupleF64F64>) -> Ptr<f64> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_f32_1(__t: Ptr<TupleF32F32>) -> Ptr<f32> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_simd128_1(__t: Ptr<TupleSimd128Domain>) -> Ptr<Domain<Simd128>> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_constructor_of_closure_1_num_type(
    __t: Ptr<TupleNumTypeAggregateOfImpl>,
) -> Ptr<MapImplSharedFlag> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, AggregateOfImpl_2>, __tuple_leaf<1, MapImplSharedFlag>).get_mut()
}

#[inline]
pub unsafe fn get_mut_recursion_group_1(__t: Ptr<TupleRecursionGroup>) -> Ptr<AggregateOfImplSubType> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, AggregateOfImplSubType>, __tuple_leaf<1, AggregateOfImplSubType>)
        .get_mut()
}

#[inline]
pub unsafe fn get_mut_value_1(__t: Ptr<TupleStringArbitraryImplValue>) -> Ptr<Domain<Value>> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, ArbitraryImplString>, __tuple_leaf<1, Domain<Value>>).get_mut()
}

#[inline]
pub unsafe fn get_mut_edge_kind_1(__t: Ptr<TupleU8ArbitraryImpl>) -> Ptr<ElementOfImpl<EdgeKind>> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, ArbitraryImpl<u8>>, __tuple_leaf<1, ElementOfImpl<EdgeKind>>)
        .get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_associative_container_of_impl_1(
    __t: Ptr<TupleI32SetAssociativeContainerOfImpl>,
) -> Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>> {
    rt::base_after!(__t.__base.p(), TupleLeafI32Set0, TupleLeafI32Set1).get_mut()
}

#[inline]
pub unsafe fn get_mut_flag_1(__t: Ptr<TupleFlagBitFlagCombinationOfImpl>) -> Ptr<BitFlagCombinationOfImpl> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, BitFlagCombinationOfImpl>, __tuple_leaf<1, BitFlagCombinationOfImpl>).get_mut()
}

#[inline]
pub unsafe fn get_mut_float32_domain_1(__t: Ptr<TupleWasmOpcodeElementOfImplFloat32>) -> Ptr<Domain<Float32>> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, ElementOfImplWasmOpcode>, __tuple_leaf<1, Domain<Float32>>)
        .get_mut()
}

#[inline]
pub unsafe fn get_mut_i8_element_of_impl_1(__t: Ptr<TupleI8InRangeImpl>) -> Ptr<ElementOfImpl<i8>> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, InRangeImpl<i8>>, __tuple_leaf<1, ElementOfImpl<i8>>).get_mut()
}

#[inline]
pub unsafe fn get_mut_u8_in_range_impl_1(__t: Ptr<tuple_16<InRangeImpl<u8>>>) -> Ptr<InRangeImpl<u8>> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, InRangeImpl<u8>>, __tuple_leaf<1, InRangeImpl<u8>>).get_mut()
}

#[inline]
pub unsafe fn get_mut_constructor_of_closure_1_constructor_of_closure(
    __t: Ptr<TupleConstructorOfClosure>,
) -> Ptr<MapImplNumType> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, MapImplNumTypeVariant>, __tuple_leaf<1, MapImplNumType>).get_mut()
}

#[inline]
pub unsafe fn get_mut_bool_arbitrary_impl_1(__t: Ptr<TupleConstructorOfClosureOneOfImpl>) -> Ptr<ArbitraryImplBool> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, OneOfImplConstructorOfClosure>, __tuple_leaf<1, ArbitraryImplBool>)
        .get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_in_range_impl_1(__t: Ptr<TupleI32VectorSequenceContainerOfImpl>) -> Ptr<InRangeImpl<i32>> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, SequenceContainerOfImplI32>, __tuple_leaf<1, InRangeImpl<i32>>)
        .get_mut()
}

#[inline]
pub unsafe fn get_mut_bool_element_of_impl_1(
    __t: Ptr<TupleSubTypeSequenceContainerOfImpl>,
) -> Ptr<ElementOfImpl<bool, VectorBool>> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, SequenceContainerOfImplConstructorOfClosureSubType>, __tuple_leaf<1, ElementOfImpl<bool, VectorBool>>).get_mut()
}

#[inline]
pub unsafe fn get_mut_i64_1(__t: Ptr<TupleI64>) -> Ptr<i64> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_isize_1(__t: Ptr<TupleIsize>) -> Ptr<isize> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_i16_1(__t: Ptr<TupleI16I16>) -> Ptr<i16> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_copyable_any_optional_1(
    __t: Ptr<TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny>,
) -> Ptr<OptionalCopyableAny> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_bool_optional_1(__t: Ptr<TupleElementOfImplCorpusTypeOptionalTuple>) -> Ptr<optional_2<bool>> {
    rt::base_after!(__t.__base.p(), TupleLeafElementOfImplCorpusTypeOptional, __tuple_leaf<1, optional_2<bool>>)
        .get_mut()
}

#[inline]
pub unsafe fn get_mut_u8_optional_1(__t: Ptr<tuple_16<optional_2<u8>>>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_set_1(__t: Ptr<TupleI32Set>) -> Ptr<SetI32AllocatorI32> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_string_basic_string_1(__t: Ptr<TupleStringBasicStringString>) -> Ptr<string> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_test_body_closure_1(
    __t: Ptr<TupleThreadStructTestBodyClosure>,
) -> Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_test_body_closure_1_2(
    __t: Ptr<TupleThreadStructTestBodyClosure_2>,
) -> Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_test_body_closure_1_3(
    __t: Ptr<TupleThreadStructTestBodyClosure_3>,
) -> Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_test_body_closure_1_4(
    __t: Ptr<TupleThreadStructTestBodyClosure_4>,
) -> Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_test_body_closure_1_5(
    __t: Ptr<TupleThreadStructTestBodyClosure_5>,
) -> Ptr<ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_test_body_closure_1_6(
    __t: Ptr<TupleThreadStructTestBodyClosure_6>,
) -> Ptr<ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_member_1(
    __t: Ptr<TupleThreadStructMemberBindFrontT>,
) -> Ptr<__bind_front_t<Ptr<RuntimeWatchdog>>> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_1(__t: Ptr<TupleI32VectorI32>) -> Ptr<i32> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_u8_1(__t: Ptr<TupleU8U8>) -> Ptr<u8> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_u32_1(__t: Ptr<TupleU32U32>) -> Ptr<u32> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_u64_1(__t: Ptr<TupleU64>) -> Ptr<u64> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_usize_1(__t: Ptr<TupleUsizeUsize>) -> Ptr<usize> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_u16_1(__t: Ptr<TupleU16U16>) -> Ptr<u16> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_independent_heap_type_1_heap_type(
    __t: Ptr<TupleHeapTypeIndependentHeapType>,
) -> Ptr<IndependentHeapType> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_heap_type_1(__t: Ptr<TupleIndependentHeapTypeHeapType>) -> Ptr<HeapType> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_independent_heap_type_1_independent_heap_type(
    __t: Ptr<TupleIndependentHeapTypeIndependentHeapType>,
) -> Ptr<IndependentHeapType> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_float32_1(__t: Ptr<TupleWasmOpcode>) -> Ptr<Float32> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_wasm_opcode_1(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<WasmOpcode> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_fuzz_ext_mul_pairwise_op_2(__t: Ptr<TupleFuzzExtMulPairwiseOp>) -> Ptr<WasmOpcode> {
    __t.__base.base___tuple_leaf__.get_mut_2()
}

#[inline]
pub unsafe fn get_mut_u8_optional_2(__t: Ptr<tuple_16<optional_2<u8>>>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf__.get_mut()
}

#[inline]
pub unsafe fn get_mut_wasm_opcode_2(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<WasmOpcode> {
    __t.__base.base___tuple_leaf__.get_mut()
}

#[inline]
pub unsafe fn get_mut_fuzz_ext_mul_pairwise_op_3(__t: Ptr<TupleFuzzExtMulPairwiseOp>) -> Ptr<u8> {
    __t.__base.base___tuple_leaf___.get_mut_2()
}

#[inline]
pub unsafe fn get_mut_u8_optional_3(__t: Ptr<tuple_16<optional_2<u8>>>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf___.get_mut()
}

#[inline]
pub unsafe fn get_mut_wasm_opcode_3(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<WasmOpcode> {
    __t.__base.base___tuple_leaf___.get_mut()
}

#[inline]
pub unsafe fn get_mut_fuzz_ext_mul_pairwise_op_4(__t: Ptr<TupleFuzzExtMulPairwiseOp>) -> Ptr<bool> {
    __t.__base.base___tuple_leaf____.get_mut_2()
}

#[inline]
pub unsafe fn get_mut_u8_optional_4(__t: Ptr<tuple_16<optional_2<u8>>>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf____.get_mut()
}

#[inline]
pub unsafe fn get_mut_wasm_opcode_4(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<array<Simd128, 2>> {
    __t.__base.base___tuple_leaf____.get_mut()
}

#[inline]
pub unsafe fn get_mut_fuzz_ext_mul_pairwise_op_5(__t: Ptr<TupleFuzzExtMulPairwiseOp>) -> Ptr<WasmOpcode> {
    __t.__base.base___tuple_leaf_____.get_mut_2()
}

#[inline]
pub unsafe fn get_mut_u8_optional_5(__t: Ptr<tuple_16<optional_2<u8>>>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf_____.get_mut()
}

#[inline]
pub unsafe fn get_mut_wasm_opcode_5(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<i32> {
    __t.__base.base___tuple_leaf_____.get_mut()
}

#[inline]
pub unsafe fn get_mut_fuzz_ext_mul_pairwise_op_6(__t: Ptr<TupleFuzzExtMulPairwiseOp>) -> Ptr<bool> {
    __t.__base.base___tuple_leaf______.get_mut_2()
}

#[inline]
pub unsafe fn get_mut_u8_optional_6(__t: Ptr<tuple_16<optional_2<u8>>>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf______.get_mut()
}

#[inline]
pub unsafe fn get_mut_wasm_opcode_6(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<u8> {
    __t.__base.base___tuple_leaf______.get_mut()
}

#[inline]
pub unsafe fn get_mut_u8_optional_7(__t: Ptr<tuple_16<optional_2<u8>>>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf_______.get_mut()
}

#[inline]
pub unsafe fn get_mut_wasm_opcode_7(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<i32> {
    __t.__base.base___tuple_leaf_______.get_mut()
}

#[inline]
pub unsafe fn get_mut_u8_optional_8(__t: Ptr<tuple_16<optional_2<u8>>>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf________.get_mut()
}

#[inline]
pub unsafe fn get_mut_wasm_opcode_8(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<bool> {
    __t.__base.base___tuple_leaf________.get_mut()
}

#[inline]
pub unsafe fn get_mut_u8_optional_9(__t: Ptr<tuple_16<optional_2<u8>>>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf_________.get_mut()
}

#[inline]
pub unsafe fn get_copy_bool_0_bool(__t: Ptr<TupleBoolBool>) -> Ptr<bool> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_i8_tuple(__t: Ptr<TupleI8>) -> Ptr<i8> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_embedder_stack_state(__t: Ptr<TupleEmbedderStackState>) -> Ptr<EmbedderStackState> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_gc_config(__t: Ptr<TupleGCConfig>) -> Ptr<GCConfig> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_f64_tuple(__t: Ptr<TupleF64>) -> Ptr<f64> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_f32(__t: Ptr<TupleF32>) -> Ptr<f32> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_value_tuple(__t: Ptr<TupleValueDomain>) -> Ptr<Domain<Value>> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_simd128_0(__t: Ptr<TupleSimd128Domain>) -> Ptr<Domain<Simd128>> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_constructor_of_closure_0_num_type(
    __t: Ptr<TupleNumTypeAggregateOfImpl>,
) -> Ptr<AggregateOfImpl_2> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_recursion_group_0(__t: Ptr<TupleRecursionGroup>) -> Ptr<AggregateOfImplSubType> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_bool_tuple(__t: Ptr<TupleBoolArbitraryImpl>) -> Ptr<ArbitraryImplBool> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_f64_arbitrary_impl(__t: Ptr<TupleF64ArbitraryImpl>) -> Ptr<ArbitraryImplF64> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_value_0(__t: Ptr<TupleStringArbitraryImplValue>) -> Ptr<ArbitraryImplString> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_string_arbitrary_impl(__t: Ptr<TupleStringArbitraryImplString>) -> Ptr<ArbitraryImplString> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_edge_kind_0(__t: Ptr<TupleU8ArbitraryImpl>) -> Ptr<ArbitraryImpl<u8>> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_u32_arbitrary_impl(__t: Ptr<TupleU32ArbitraryImpl>) -> Ptr<ArbitraryImpl<u32>> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_string_map(
    __t: Ptr<TupleStringMap>,
) -> Ptr<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_i32_set_0(
    __t: Ptr<TupleI32SetAssociativeContainerOfImpl>,
) -> Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>> {
    TupleLeafI32Set0::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_flag_0(__t: Ptr<TupleFlagBitFlagCombinationOfImpl>) -> Ptr<BitFlagCombinationOfImpl> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_copyable_any_copyable_any_0(__t: Ptr<TupleCopyableAnyCopyableAny>) -> Ptr<CopyableAny> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_copyable_any_tuple(__t: Ptr<TupleCopyableAny>) -> Ptr<CopyableAny> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_value_type(__t: Ptr<TupleValueTypeElementOfImpl>) -> Ptr<ElementOfImpl<ValueType>> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_float32_domain_0(__t: Ptr<TupleWasmOpcodeElementOfImplFloat32>) -> Ptr<ElementOfImplWasmOpcode> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_copyable_any_element_of_impl_corpus_type_0(
    __t: Ptr<TupleElementOfImplCorpusTypeCopyableAny>,
) -> Ptr<ElementOfImplCorpusType> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_u8_0(__t: Ptr<TupleElementOfImplCorpusTypeU8>) -> Ptr<ElementOfImplCorpusType> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_i8_element_of_impl_0(__t: Ptr<TupleI8InRangeImpl>) -> Ptr<InRangeImpl<i8>> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_u8_in_range_impl_0(__t: Ptr<tuple_16<InRangeImpl<u8>>>) -> Ptr<InRangeImpl<u8>> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_constructor_of_closure_0_constructor_of_closure(
    __t: Ptr<TupleConstructorOfClosure>,
) -> Ptr<MapImplNumTypeVariant> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_fn_map_impl(__t: Ptr<TupleFnMapImpl>) -> Ptr<MapImplValue> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_bool_arbitrary_impl_0(
    __t: Ptr<TupleConstructorOfClosureOneOfImpl>,
) -> Ptr<OneOfImplConstructorOfClosure> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_i32_in_range_impl_0(
    __t: Ptr<TupleI32VectorSequenceContainerOfImpl>,
) -> Ptr<SequenceContainerOfImplI32> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_bool_element_of_impl_0(
    __t: Ptr<TupleSubTypeSequenceContainerOfImpl>,
) -> Ptr<SequenceContainerOfImplConstructorOfClosureSubType> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_num_type(__t: Ptr<TupleNumTypeVariant>) -> Ptr<VariantOfImplNumType> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_i32_i32_0(__t: Ptr<TupleI32I32>) -> Ptr<i32> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_test_case_data_0(__t: Ptr<TupleI32TestCaseData>) -> Ptr<i32> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_element_of_impl_corpus_type_0_variant(
    __t: Ptr<TupleVariant>,
) -> Ptr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>> {
    TupleLeafVariantTuple::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_copyable_any_string_0(__t: Ptr<TupleStringBasicStringCopyableAny>) -> Ptr<string> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_string_basic_string_0(__t: Ptr<TupleStringBasicStringString>) -> Ptr<string> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_string_tuple(__t: Ptr<TupleStringBasicStringI8>) -> Ptr<string> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_tuple_list(__t: Ptr<TupleU8Tuple>) -> Ptr<TupleU8ListTupleU8> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_tuple_variant(
    __t: Ptr<TupleElementOfImplCorpusTypeTuple>,
) -> Ptr<TupleElementOfImplCorpusTypeVariantVariant> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_element_of_impl_corpus_type_tuple(
    __t: Ptr<TupleElementOfImplCorpusTypeVariant>,
) -> Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusType>> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_bool_0_element_of_impl_corpus_type(
    __t: Ptr<TupleElementOfImplCorpusTypeVariantVariant>,
) -> Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_i32_i32_vector_0(__t: Ptr<TupleI32VectorI32>) -> Ptr<vector<i32, allocator<i32>>> {
    TupleLeafI32VectorI32::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_string_has_substr_matcher_0(
    __t: Ptr<TupleStringHasSubstrMatcher>,
) -> Ptr<PolymorphicMatcher<HasSubstrMatcher>> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_try_abort_result_0(__t: Ptr<TupleTryAbortResultEqMatcher>) -> Ptr<EqMatcher<TryAbortResult>> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_machine_representation_param_generator_0(
    __t: Ptr<TupleMachineRepresentationParamGeneratorMachineRepresentation>,
) -> Ptr<ParamGenerator<MachineRepresentation>> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_write_barrier_kind_value_array_0(
    __t: Ptr<TupleMachineRepresentationParamGeneratorWriteBarrierKind>,
) -> Ptr<ParamGenerator<MachineRepresentation>> {
    __tuple_leaf::<0, ParamGenerator<MachineRepresentation>>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_test_case_data_param_generator_0(
    __t: Ptr<TupleI32ValueArray>,
) -> Ptr<ValueArray<FlatTuple3<i32>>> {
    __tuple_leaf::<0, ValueArray<FlatTuple3<i32>>>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_shared_flag_value_array_0(
    __t: Ptr<TupleIndependentValueTypeSharedFlag>,
) -> Ptr<ValueArray<FlatTuple11<IndependentValueType, IndependentHeapType>>> {
    TupleLeafIndependentValueTypeIndependentHeapType::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_element_of_impl_corpus_type_0_u8(__t: Ptr<TupleU8ElementOfImplCorpusType>) -> Ptr<u8> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_u32_0(__t: Ptr<TupleIsolateU32>) -> Ptr<Ptr<Isolate>> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_fn_function_ref(__t: Ptr<TupleFnFunctionRef>) -> Ptr<FunctionRef<unsafe fn(usize) -> bool>> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_i8_array_0(__t: Ptr<TupleU32FormattedStringPartU32>) -> Ptr<FormattedStringPart<u32>> {
    __tuple_leaf::<0, FormattedStringPart<u32>>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_machine_representation_tuple_0(
    __t: Ptr<TupleMachineRepresentationMachineRepresentation>,
) -> Ptr<MachineRepresentation> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_machine_type_0(__t: Ptr<TupleMachineRepresentationMachineType>) -> Ptr<MachineRepresentation> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_write_barrier_kind_0(
    __t: Ptr<TupleMachineRepresentationWriteBarrierKind>,
) -> Ptr<MachineRepresentation> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_i32_parameter_type_0(__t: Ptr<TupleParameterType>) -> Ptr<ParameterType> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_shared_flag_strong_alias_0(__t: Ptr<TupleValueTypeSharedFlagSharedFlagTag>) -> Ptr<ValueType> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_float32_0(__t: Ptr<TupleWasmOpcode>) -> Ptr<WasmOpcode> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_wasm_opcode_0(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<WasmOpcode> {
    __tuple_leaf::<0, u32>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_bool_1_bool(__t: Ptr<TupleBoolBool>) -> Ptr<bool> { __t.__base.base___tuple_leaf_.get() }

#[inline]
pub unsafe fn get_copy_simd128_1(__t: Ptr<TupleSimd128Domain>) -> Ptr<Domain<Simd128>> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_constructor_of_closure_1_num_type(
    __t: Ptr<TupleNumTypeAggregateOfImpl>,
) -> Ptr<MapImplSharedFlag> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, AggregateOfImpl_2>, __tuple_leaf<1, MapImplSharedFlag>).get()
}

#[inline]
pub unsafe fn get_copy_recursion_group_1(__t: Ptr<TupleRecursionGroup>) -> Ptr<AggregateOfImplSubType> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, AggregateOfImplSubType>, __tuple_leaf<1, AggregateOfImplSubType>)
        .get()
}

#[inline]
pub unsafe fn get_copy_value_1(__t: Ptr<TupleStringArbitraryImplValue>) -> Ptr<Domain<Value>> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, ArbitraryImplString>, __tuple_leaf<1, Domain<Value>>).get()
}

#[inline]
pub unsafe fn get_copy_edge_kind_1(__t: Ptr<TupleU8ArbitraryImpl>) -> Ptr<ElementOfImpl<EdgeKind>> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, ArbitraryImpl<u8>>, __tuple_leaf<1, ElementOfImpl<EdgeKind>>).get()
}

#[inline]
pub unsafe fn get_copy_i32_set_1(
    __t: Ptr<TupleI32SetAssociativeContainerOfImpl>,
) -> Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>> {
    rt::base_after!(__t.__base.p(), TupleLeafI32Set0, TupleLeafI32Set1).get()
}

#[inline]
pub unsafe fn get_copy_flag_1(__t: Ptr<TupleFlagBitFlagCombinationOfImpl>) -> Ptr<BitFlagCombinationOfImpl> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, BitFlagCombinationOfImpl>, __tuple_leaf<1, BitFlagCombinationOfImpl>).get()
}

#[inline]
pub unsafe fn get_copy_copyable_any_copyable_any_1(__t: Ptr<TupleCopyableAnyCopyableAny>) -> Ptr<CopyableAny> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_float32_domain_1(__t: Ptr<TupleWasmOpcodeElementOfImplFloat32>) -> Ptr<Domain<Float32>> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, ElementOfImplWasmOpcode>, __tuple_leaf<1, Domain<Float32>>).get()
}

#[inline]
pub unsafe fn get_copy_copyable_any_element_of_impl_corpus_type_1(
    __t: Ptr<TupleElementOfImplCorpusTypeCopyableAny>,
) -> Ptr<CopyableAny> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_u8_1(__t: Ptr<TupleElementOfImplCorpusTypeU8>) -> Ptr<u8> { __t.__base.base___tuple_leaf_.get() }

#[inline]
pub unsafe fn get_copy_i8_element_of_impl_1(__t: Ptr<TupleI8InRangeImpl>) -> Ptr<ElementOfImpl<i8>> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, InRangeImpl<i8>>, __tuple_leaf<1, ElementOfImpl<i8>>).get()
}

#[inline]
pub unsafe fn get_copy_u8_in_range_impl_1(__t: Ptr<tuple_16<InRangeImpl<u8>>>) -> Ptr<InRangeImpl<u8>> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, InRangeImpl<u8>>, __tuple_leaf<1, InRangeImpl<u8>>).get()
}

#[inline]
pub unsafe fn get_copy_constructor_of_closure_1_constructor_of_closure(
    __t: Ptr<TupleConstructorOfClosure>,
) -> Ptr<MapImplNumType> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, MapImplNumTypeVariant>, __tuple_leaf<1, MapImplNumType>).get()
}

#[inline]
pub unsafe fn get_copy_bool_arbitrary_impl_1(__t: Ptr<TupleConstructorOfClosureOneOfImpl>) -> Ptr<ArbitraryImplBool> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, OneOfImplConstructorOfClosure>, __tuple_leaf<1, ArbitraryImplBool>)
        .get()
}

#[inline]
pub unsafe fn get_copy_i32_in_range_impl_1(__t: Ptr<TupleI32VectorSequenceContainerOfImpl>) -> Ptr<InRangeImpl<i32>> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, SequenceContainerOfImplI32>, __tuple_leaf<1, InRangeImpl<i32>>)
        .get()
}

#[inline]
pub unsafe fn get_copy_bool_element_of_impl_1(
    __t: Ptr<TupleSubTypeSequenceContainerOfImpl>,
) -> Ptr<ElementOfImpl<bool, VectorBool>> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, SequenceContainerOfImplConstructorOfClosureSubType>, __tuple_leaf<1, ElementOfImpl<bool, VectorBool>>).get()
}

#[inline]
pub unsafe fn get_copy_i32_i32_1(__t: Ptr<TupleI32I32>) -> Ptr<i32> { __t.__base.base___tuple_leaf_.get() }

#[inline]
pub unsafe fn get_copy_test_case_data_1(__t: Ptr<TupleI32TestCaseData>) -> Ptr<TestCaseData> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_element_of_impl_corpus_type_1_variant(__t: Ptr<TupleVariant>) -> Ptr<ElementOfImplCorpusType> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_copyable_any_string_1(__t: Ptr<TupleStringBasicStringCopyableAny>) -> Ptr<CopyableAny> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_string_basic_string_1(__t: Ptr<TupleStringBasicStringString>) -> Ptr<string> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_bool_1_element_of_impl_corpus_type(
    __t: Ptr<TupleElementOfImplCorpusTypeVariantVariant>,
) -> Ptr<bool> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>, __tuple_leaf<1, bool>).get()
}

#[inline]
pub unsafe fn get_copy_i32_i32_vector_1(__t: Ptr<TupleI32VectorI32>) -> Ptr<i32> { __t.__base.base___tuple_leaf_.get() }

#[inline]
pub unsafe fn get_copy_string_has_substr_matcher_1(
    __t: Ptr<TupleStringHasSubstrMatcher>,
) -> Ptr<PolymorphicMatcher<HasSubstrMatcher>> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_try_abort_result_1(__t: Ptr<TupleTryAbortResultEqMatcher>) -> Ptr<EqMatcher<TryAbortResult>> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_machine_representation_param_generator_1(
    __t: Ptr<TupleMachineRepresentationParamGeneratorMachineRepresentation>,
) -> Ptr<CartesianProductHolder<TupleMachineRepresentationParamGeneratorWriteBarrierKind>> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_write_barrier_kind_value_array_1(
    __t: Ptr<TupleMachineRepresentationParamGeneratorWriteBarrierKind>,
) -> Ptr<ValueArray<FlatTuple<WriteBarrierKind>>> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_test_case_data_param_generator_1(
    __t: Ptr<TupleI32ValueArray>,
) -> Ptr<ParamGenerator<TestCaseData>> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_shared_flag_value_array_1(
    __t: Ptr<TupleIndependentValueTypeSharedFlag>,
) -> Ptr<ValueArray<FlatTuple<SharedFlag>>> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_element_of_impl_corpus_type_1_u8(
    __t: Ptr<TupleU8ElementOfImplCorpusType>,
) -> Ptr<ElementOfImplCorpusType> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_u32_1(__t: Ptr<TupleIsolateU32>) -> Ptr<u32> { __t.__base.base___tuple_leaf_.get() }

#[inline]
pub unsafe fn get_copy_i8_array_1(__t: Ptr<TupleU32FormattedStringPartU32>) -> Ptr<FormattedStringPartI8<[i8; 5]>> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_machine_representation_tuple_1(
    __t: Ptr<TupleMachineRepresentationMachineRepresentation>,
) -> Ptr<TupleMachineRepresentationWriteBarrierKind> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_machine_type_1(__t: Ptr<TupleMachineRepresentationMachineType>) -> Ptr<MachineType> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_write_barrier_kind_1(
    __t: Ptr<TupleMachineRepresentationWriteBarrierKind>,
) -> Ptr<WriteBarrierKind> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_i32_parameter_type_1(__t: Ptr<TupleParameterType>) -> Ptr<i32> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_shared_flag_strong_alias_1(__t: Ptr<TupleValueTypeSharedFlagSharedFlagTag>) -> Ptr<SharedFlag> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_float32_1(__t: Ptr<TupleWasmOpcode>) -> Ptr<Float32> { __t.__base.base___tuple_leaf_.get() }

#[inline]
pub unsafe fn get_copy_wasm_opcode_1(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<WasmOpcode> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_wasm_opcode_2(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<WasmOpcode> {
    __t.__base.base___tuple_leaf__.get()
}

#[inline]
pub unsafe fn get_copy_wasm_opcode_3(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<WasmOpcode> {
    __t.__base.base___tuple_leaf___.get()
}

#[inline]
pub unsafe fn get_copy_wasm_opcode_4(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<array<Simd128, 2>> {
    __t.__base.base___tuple_leaf____.get()
}

#[inline]
pub unsafe fn get_copy_wasm_opcode_5(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<i32> {
    __t.__base.base___tuple_leaf_____.get()
}

#[inline]
pub unsafe fn get_copy_wasm_opcode_6(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<u8> {
    __t.__base.base___tuple_leaf______.get()
}

#[inline]
pub unsafe fn get_copy_wasm_opcode_7(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<i32> {
    __t.__base.base___tuple_leaf_______.get()
}

#[inline]
pub unsafe fn get_copy_wasm_opcode_8(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<bool> {
    __t.__base.base___tuple_leaf________.get()
}

#[inline]
pub unsafe fn get_embedder_stack_state(__t: Ptr<TupleEmbedderStackState>) -> Ptr<EmbedderStackState> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_gc_config(__t: Ptr<TupleGCConfig>) -> Ptr<GCConfig> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_f64(__t: Ptr<TupleF64>) -> Ptr<f64> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_usize(__t: Ptr<tuple_1_3>) -> Ptr<usize> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_isolate_0(__t: Ptr<TupleIsolateU32>) -> Ptr<Ptr<Isolate>> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_fn(__t: Ptr<TupleFnFunctionRef>) -> Ptr<FunctionRef<unsafe fn(usize) -> bool>> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_member_0(__t: Ptr<TupleMember<Ptr<RuntimeWatchdog>>>) -> Ptr<rt::MemberFn> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_isolate_1(__t: Ptr<TupleIsolateU32>) -> Ptr<u32> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_member_1(__t: Ptr<TupleMember<Ptr<RuntimeWatchdog>>>) -> Ptr<Ptr<RuntimeWatchdog>> {
    __t.__base.base___tuple_leaf_.get_mut()
}

// tie

#[inline]
pub unsafe fn tie() -> tuple_0 { rt::zeroed!(tuple_0) }

#[inline]
pub unsafe fn tie_fuzz_ext_mul_pairwise_op(
    __t: Ptr<FuzzExtMulPairwiseOp>,
    __t_2: Ptr<FuzzExtMulPairwiseOp>,
    __t_3: Ptr<WasmOpcode>,
    __t_4: Ptr<u8>,
    __t_5: Ptr<bool>,
    __t_6: Ptr<WasmOpcode>,
    __t_7: Ptr<bool>,
) -> TupleFuzzExtMulPairwiseOp {
    TupleFuzzExtMulPairwiseOp::new(__t, __t_2, __t_3, __t_4, __t_5, __t_6, __t_7)
}

#[inline]
pub unsafe fn make_tuple_ptrrtcvoid(__t: Ptr<Ptr<rt::c_void>>) -> tuple_1<Ptr<rt::c_void>> {
    tuple_1::<Ptr<rt::c_void>>::from_ptrrtcvoid(__t)
}

#[inline]
pub unsafe fn make_tuple_string(ret: Ptr<TupleStringBasicStringI8>, __t: Ptr<string>) {
    *ret.m() = TupleStringBasicStringI8::from_copy(__t);
}

#[inline]
pub unsafe fn make_tuple_node_matcher(
    ret: Ptr<TupleNodeMatcherNode>,
    __t: Ptr<Matcher<Ptr<Node>>>,
    __t_2: Ptr<Matcher<Ptr<Node>>>,
    __t_3: Ptr<Matcher<Ptr<Node>>>,
    __t_4: Ptr<Matcher<Ptr<Node>>>,
) {
    *ret.m() = TupleNodeMatcherNode::with_4_values_0_node(__t, __t_2, __t_3, __t_4);
}

#[inline]
pub unsafe fn make_tuple_node(
    __t: Ptr<Node>,
    __t_2: Ptr<Node>,
    __t_3: Ptr<Node>,
    __t_4: Ptr<Node>,
    __t_5: Ptr<Node>,
) -> TupleNode {
    TupleNode::with_5_values(__t, __t_2, __t_3, __t_4, __t_5)
}

#[inline]
pub unsafe fn eq(
    __x: Ptr<tuple_2<Ptr<LifetimePosition>, Ptr<LifetimePosition>>>,
    __y: Ptr<tuple_2<Ptr<LifetimePosition>, Ptr<LifetimePosition>>>,
) -> bool {
    __tuple_compare_equal_2(__x, __y)
}

impl __tuple_cat<TupleU32FormattedStringPart, __integer_sequence_2, __integer_sequence_0> {
    #[inline]
    pub unsafe fn call(
        &self,
        mut __t: TupleU32FormattedStringPart,
        __t0: Ptr<TupleFormattedStringPart<FormattedStringPart<usize>>>,
    ) -> TupleU32FormattedStringPartUsizeMove {
        forward_as_tuple_with_3_args(get_mut_0_2(__t.p()), get_mut_1_2(__t.p()), get_formatted_string_part(__t0))
    }
}

impl TupleCatU32 {
    #[inline]
    pub unsafe fn call(
        &self,
        mut __t: tuple_1<Ptr<FormattedStringPart<u32>>>,
        __t0: Ptr<TupleI8ArrayI8<FormattedStringPartI8<[i8; 5]>>>,
    ) -> TupleU32FormattedStringPart {
        forward_as_tuple_with_2_args_2(get_mut_tuple_ref_2(__t.p()), get_i8(__t0))
    }
}

impl __tuple_cat<tuple_0, __integer_sequence, __integer_sequence_0> {
    #[inline]
    pub unsafe fn call_tuple_u32(
        &self,
        __t: tuple_0,
        __t0: Ptr<TupleFormattedStringPart<FormattedStringPart<u32>>>,
        __t1: Ptr<TupleI8ArrayI8<FormattedStringPartI8<[i8; 5]>>>,
    ) -> TupleU32FormattedStringPart {
        Ptr::to(&mut rt::zeroed!(TupleCatU32))
            .call(forward_as_tuple_with_arg(get_copy_formatted_string_part_tuple(__t0)), __t1)
    }
}

#[inline]
pub unsafe fn __apply_tuple_impl_wasm_opcode_element_of_impl_12(
    ret: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    __f: Ptr<AggregateOfImplInitClosureSimd128Array>,
    __t: Ptr<TupleWasmOpcodeElementOfImplSimd128>,
    p3: integer_sequence_12,
) {
    __invoke_init_closure_u8_array(
        ret,
        __f,
        get_mut_0_7(__t),
        get_mut_1_6(__t),
        get_mut::<2, _, _, _, _, _, ElementOfImplWasmOpcode, 160>(__t),
        get_mut::<3, _, _, _, _, _, AggregateOfImplSimd128DomainSimd128Domain, 240>(__t),
        get_mut::<4, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 328>(__t),
        get_mut::<5, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 2560>(__t),
        get_mut::<6, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 4792>(__t),
        get_mut::<7, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 7024>(__t),
        get_mut::<8, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 9256>(__t),
        get_mut::<9, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 11488>(__t),
        get_mut::<10, _, _, _, _, _, InRangeImpl<i32>, 13720>(__t),
        get_mut::<11, _, _, _, _, _, ArbitraryImplBool, 13856>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_wasm_opcode_element_of_impl_9(
    ret: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    __f: Ptr<AggregateOfImplInitClosureWasmOpcodeElementOfImpl>,
    __t: Ptr<TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl>,
    p3: integer_sequence_9<usize>,
) {
    __invoke_init_closure_simd128(
        ret,
        __f,
        get_mut_0_11(__t),
        get_mut_1_12(__t),
        get_mut_5::<2, _, _, _, _, _, _, ElementOfImplWasmOpcode, 160>(__t),
        get_mut_5::<3, _, _, _, _, _, _, ElementOfImplWasmOpcode, 240>(__t),
        get_mut_5::<4, _, _, _, _, _, _, AggregateOfImplSimd128, 320>(__t),
        get_mut_5::<5, _, _, _, _, _, _, OneOfImplI32, 392>(__t),
        get_mut_5::<6, _, _, _, _, _, _, InRangeImpl<u8>, 640>(__t),
        get_mut_5::<7, _, _, _, _, _, _, InRangeImpl<i32>, 776>(__t),
        get_mut_5::<8, _, _, _, _, _, _, ArbitraryImplBool, 912>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_edge_spec(
    ret: Ptr<TupleU8ListU8>,
    __f: Ptr<AggregateOfImplInitClosureThenExportSpec>,
    __t: Ptr<TupleEdgeSpecSequenceContainerOfImpl>,
    p3: integer_sequence_5<usize>,
) {
    __invoke_init_closure_stmt_spec(
        ret,
        __f,
        get_mut_0_13(__t),
        get_mut_1_8(__t),
        get_mut_tuple_ref::<2, _, _, _, _, _, InRangeImpl<u8>, 464>(__t),
        get_mut_tuple_ref::<3, _, _, _, _, _, AggregateOfImplU8ArbitraryImpl, 600>(__t),
        get_mut_tuple_ref::<4, _, _, _, _, _, SequenceContainerOfImplStmtSpec, 928>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_wasm_opcode_element_of_impl_13(
    __f: Ptr<MapImplInitClosureU8>,
    __t: Ptr<tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>>,
    p3: integer_sequence_13,
) -> tuple_13<ElementOfImplCorpusType, u8, bool> {
    __invoke_init_closure_wasm_opcode(
        __f,
        get_mut_0_12(__t),
        get_mut_1_13(__t),
        get_mut_4::<2, _, _, _, InRangeImpl<u8>, 160>(__t),
        get_mut_4::<3, _, _, _, InRangeImpl<u8>, 296>(__t),
        get_mut_4::<4, _, _, _, ElementOfImplWasmOpcode, 432>(__t),
        get_mut_4::<5, _, _, _, ElementOfImplWasmOpcode, 512>(__t),
        get_mut_4::<6, _, _, _, InRangeImpl<u8>, 592>(__t),
        get_mut_4::<7, _, _, _, InRangeImpl<u8>, 728>(__t),
        get_mut_4::<8, _, _, _, ElementOfImplWasmOpcode, 864>(__t),
        get_mut_4::<9, _, _, _, InRangeImpl<u8>, 944>(__t),
        get_mut_4::<10, _, _, _, ArbitraryImplBool, 1080>(__t),
        get_mut_4::<11, _, _, _, ElementOfImplWasmOpcode, 1136>(__t),
        get_mut_4::<12, _, _, _, ArbitraryImplBool, 1216>(__t),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_simd128(
    __f: Ptr<FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleSimd128ArraySimd128>>,
    __t: Ptr<TupleSimd128ArraySimd128>,
    p3: integer_sequence_4<usize>,
) {
    __invoke_test_closure_ref_ref(
        __f,
        get_mut_0_tuple_3(__t),
        get_mut_1_tuple_3(__t),
        get_mut_2::<2, _, _, _, _, i32, 104>(__t),
        get_mut_2::<3, _, _, _, _, bool, 108>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_wasm_opcode_tuple_12(
    __f: Ptr<FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeSimd128Simd128>>,
    __t: Ptr<TupleWasmOpcodeSimd128Simd128>,
    p3: integer_sequence_12,
) {
    __invoke_test_closure_simd128(
        __f,
        get_mut_0_7(__t),
        get_mut_1_6(__t),
        get_mut::<2, _, _, _, _, _, WasmOpcode, 8>(__t),
        get_mut::<3, _, _, _, _, _, array<Simd128, 4>, 16>(__t),
        get_mut::<4, _, _, _, _, _, array<u8, 16>, 80>(__t),
        get_mut::<5, _, _, _, _, _, array<u8, 16>, 96>(__t),
        get_mut::<6, _, _, _, _, _, array<u8, 16>, 112>(__t),
        get_mut::<7, _, _, _, _, _, array<u8, 16>, 128>(__t),
        get_mut::<8, _, _, _, _, _, array<u8, 16>, 144>(__t),
        get_mut::<9, _, _, _, _, _, array<u8, 16>, 160>(__t),
        get_mut::<10, _, _, _, _, _, i32, 176>(__t),
        get_mut::<11, _, _, _, _, _, bool, 180>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_wasm_opcode_tuple_9(
    __f: Ptr<FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>>,
    __t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>,
    p3: integer_sequence_9<usize>,
) {
    __invoke_test_closure_wasm_opcode(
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
    ret: Ptr<IRObject>,
    __f: Ptr<FromCorpusClosure<array<i32, 4>>>,
    __t: Ptr<array<i32, 4>>,
    p3: integer_sequence_4<usize>,
) {
    __invoke_from_corpus_closure_i32(
        ret,
        __f,
        get_value::<0, _, _>(__t),
        get_value::<1, _, _>(__t),
        get_value::<2, _, _>(__t),
        get_value::<3, _, _>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_u8(
    ret: Ptr<IRObject>,
    __f: Ptr<FromCorpusClosure<array<u8, 16>>>,
    __t: Ptr<array<u8, 16>>,
    p3: integer_sequence_16,
) {
    __invoke_from_corpus_closure_u8(
        ret,
        __f,
        get_value::<0, _, _>(__t),
        get_value::<1, _, _>(__t),
        get_value::<2, _, _>(__t),
        get_value::<3, _, _>(__t),
        get_value::<4, _, _>(__t),
        get_value::<5, _, _>(__t),
        get_value::<6, _, _>(__t),
        get_value::<7, _, _>(__t),
        get_value::<8, _, _>(__t),
        get_value::<9, _, _>(__t),
        get_value::<10, _, _>(__t),
        get_value::<11, _, _>(__t),
        get_value::<12, _, _>(__t),
        get_value::<13, _, _>(__t),
        get_value::<14, _, _>(__t),
        get_value::<15, _, _>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_i32_tuple_4(
    ret: Ptr<IRObject>,
    __f: Ptr<FromCorpusClosure<TupleI32I32U8Allocator>>,
    __t: Ptr<TupleI32I32U8Allocator>,
    p3: integer_sequence_4<usize>,
) {
    __invoke_from_corpus_closure_i32(
        ret,
        __f,
        get_copy_0_2(__t),
        get_copy_1_2(__t),
        get_copy_2_tuple(__t),
        get_copy_3_2(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_i32_tuple_3(
    ret: Ptr<IRObject>,
    __f: Ptr<FromCorpusClosure<TupleI32I32U8>>,
    __t: Ptr<TupleI32I32U8>,
    p3: integer_sequence_3<usize>,
) {
    type_traits::__invoke_from_corpus_closure_i32(
        ret,
        __f,
        get_copy_0_tuple(__t),
        get_copy_1_tuple(__t),
        get_copy_2_2(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_i32_optional(
    __f: Ptr<IRObjectToCorpusClosure<array<i32, 4>>>,
    __t: Ptr<TupleI32OptionalI32Optional>,
    p3: integer_sequence_4<usize>,
) -> optional_3<array<i32, 4>> {
    __invoke_to_corpus_closure_i32_2(
        __f,
        get_mut_0_tuple(__t),
        get_mut_1_tuple(__t),
        get_mut_2_tuple(__t),
        get_mut_3_tuple(__t),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_i8(
    __f: Option<unsafe fn(usize) -> array<i8, 4>>,
    __t: Ptr<TupleI8ArrayI8<FormattedStringPartI8<[i8; 4]>>>,
    p3: integer_sequence_1,
) -> array<i8, 4> {
    __invoke_fn::<usize, 4, _>(__f, *get_copy_i8(__t))
}

#[inline]
pub unsafe fn apply_wasm_opcode_element_of_impl(
    ret: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    __f: Ptr<AggregateOfImplInitClosureSimd128Array>,
    __t: Ptr<TupleWasmOpcodeElementOfImplSimd128>,
) {
    __apply_tuple_impl_wasm_opcode_element_of_impl_12(ret, __f, __t, rt::zeroed!(integer_sequence_12));
}

#[inline]
pub unsafe fn apply_wasm_opcode_element_of_impl_2(
    ret: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    __f: Ptr<AggregateOfImplInitClosureWasmOpcodeElementOfImpl>,
    __t: Ptr<TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl>,
) {
    __apply_tuple_impl_wasm_opcode_element_of_impl_9(ret, __f, __t, rt::zeroed!(integer_sequence_9<usize>));
}

#[inline]
pub unsafe fn apply_edge_spec(
    ret: Ptr<TupleU8ListU8>,
    __f: Ptr<AggregateOfImplInitClosureThenExportSpec>,
    __t: Ptr<TupleEdgeSpecSequenceContainerOfImpl>,
) {
    __apply_tuple_impl_edge_spec(ret, __f, __t, rt::zeroed!(integer_sequence_5<usize>));
}

#[inline]
pub unsafe fn apply_wasm_opcode_element_of_impl_3(
    __f: Ptr<MapImplInitClosureU8>,
    __t: Ptr<tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>>,
) -> tuple_13<ElementOfImplCorpusType, u8, bool> {
    __apply_tuple_impl_wasm_opcode_element_of_impl_13(__f, __t, rt::zeroed!(integer_sequence_13))
}

#[inline]
pub unsafe fn apply_wasm_opcode_tuple(
    __f: Ptr<FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>>,
    __t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>,
) {
    __apply_tuple_impl_wasm_opcode_tuple_9(__f, __t, rt::zeroed!(integer_sequence_9<usize>));
}

#[inline]
pub unsafe fn apply_u8(ret: Ptr<IRObject>, __f: Ptr<FromCorpusClosure<array<u8, 16>>>, __t: Ptr<array<u8, 16>>) {
    __apply_tuple_impl_u8(ret, __f, __t, rt::zeroed!(integer_sequence_16));
}

#[inline]
pub unsafe fn apply_i8(
    __f: Option<unsafe fn(usize) -> array<i8, 4>>,
    __t: Ptr<TupleI8ArrayI8<FormattedStringPartI8<[i8; 4]>>>,
) -> array<i8, 4> {
    __apply_tuple_impl_i8(__f, __t, rt::zeroed!(integer_sequence_1))
}
