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
// From third_party/libc++/src/include/__type_traits/invoke.h, third_party/libc++/src/include/__type_traits/is_same.h

use crate::experimental::fuzztests::modules_fuzztest::{DefaultExportKind, ModuleGraphSpec};
use crate::include::cppgc::member::BasicMemberGCedConstUntracedMemberTag;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::absl::functional::any_invocable::AnyInvocable;
use crate::lib::absl::functional::internal::any_invocable::{CoreImplStringView, Impl_2};
use crate::lib::absl::types::span::Span;
use crate::lib::algorithm::{AllOfClosureGetValidCompiledModuleBytesClosure, FindGenericClosure, __equal_to};
use crate::lib::array::array;
use crate::lib::functional::{__bind_front_t, __perfect_forward_impl, function_2, function_6, plus};
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType, TupleElementOfImplCorpusTypeU8U8,
    TupleWasmOpcodeWasmOpcodeSimd128, tuple, tuple_2,
};
use crate::lib::type_traits::{__invoke_9, __invoke_void_return_wrapper};
use crate::lib::utility::pair;
use crate::lib::variant::{
    AltElementOfImplCorpusTypeTupleVariantTupleListTuple, AltStringTupleListTuple,
    AltTupleVariantTupleVariantTupleListTuple, CtorGenericConstructClosureCopyableAnyList,
    CtorGenericConstructClosureCopyableAnyListTuple, CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple,
    DestroyClosure, TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple, __alt,
};
use crate::lib::vector::VectorASTNodeAllocator;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::tagged::TaggedObject;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::compiler::code_generator_unittest::AddStackSlotsClosure;
use crate::test_::unittests::copies::lib::variant::{
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::heap::cppgc::member_unittest::GCed;
use crate::test_::unittests::heap::heap_unittest::TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure;
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure;
use crate::test_::unittests::wasm::run_wasm_unittest::{
    RunWasmI32ShrUOnDifferentRegistersClosure, RunWasmI64ShrUOnDifferentRegistersClosure,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::SimdCrossCompilerDeterminismTest;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::fuzzing_bit_gen::FuzzingBitGenInvokeMockClosure;
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::ListRegisteredTestsClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplInitClosureConstructorOfClosure,
    AggregateOfImplInitClosureU8InRangeImplSourceModuleSpec, AggregateOfImplInitClosureWasmOpcodeElementOfImplSimd128,
    AggregateOfImplInitClosureWasmOpcodeElementOfImplWasmOpcode, AggregateOfImplInitClosureYes,
    AggregateOfImplSimd128DomainSimd128, AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplThenSettleKind,
    AggregateOfImplU8InRangeImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImplBool;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplStmtSpec,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::NodeCountClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplInitClosureNumTypeVariant, MapImplInitClosureWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplI32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::VariantOfImplNumType;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{
    FixtureDriverTestClosure, FixtureDriverTestClosureI32TupleDomain, FixtureDriverTestClosureModuleGraphSpec,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    ForEachInputClosure, FuzzTest, FuzzTestFuzzerImpl, FuzzTestFuzzerImplInput, RuntimeWatchdog,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{IRObject, IRObjectFromCorpusClosureU8};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    OnceActionIgnoreIncomingArguments, OnceActionIgnoreIncomingArgumentsReduction, OnceActionStdFunctionAdaptor,
    OnceActionStdFunctionAdaptorUsize, ReturnActionImpl, ReturnActionOnceImplU32,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::TypedExpectationActionAdaptor;

#[inline]
pub unsafe fn __invoke_machine_representation(
    __args: *mut AddStackSlotsClosure,
    __args_2: pair<MachineRepresentation, i32>,
) -> bool {
    AddStackSlotsClosure::call(__args, pair::<MachineRepresentation, i32>::from_pair_2(__args_2))
}

#[inline]
pub unsafe fn __invoke_fast_type_id_type(
    __args: *mut FuzzingBitGenInvokeMockClosure,
    __args_2: FastTypeIdType,
    __args_3: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) {
    FuzzingBitGenInvokeMockClosure::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_fuzz_test(__args: *mut ListRegisteredTestsClosure, __args_2: *mut FuzzTest) {
    ListRegisteredTestsClosure::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_field_type(
    __args: *mut AggregateOfImplInitClosureYes,
    __args_2: *mut AggregateOfImplConstructorOfClosure,
) -> TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType {
    AggregateOfImplInitClosureYes::call_field_type(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_wasm_opcode_element_of_impl_ref_simd128(
    ret: *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    __args: *mut AggregateOfImplInitClosureWasmOpcodeElementOfImplSimd128,
    __args_2: *mut ElementOfImplWasmOpcode,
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
    AggregateOfImplInitClosureWasmOpcodeElementOfImplSimd128::call(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10,
        __args_11, __args_12, __args_13,
    );
}

#[inline]
pub unsafe fn __invoke_wasm_opcode_element_of_impl_ref_wasm_opcode(
    ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    __args: *mut AggregateOfImplInitClosureWasmOpcodeElementOfImplWasmOpcode,
    __args_2: *mut ElementOfImplWasmOpcode,
    __args_3: *mut ElementOfImplWasmOpcode,
    __args_4: *mut ElementOfImplWasmOpcode,
    __args_5: *mut ElementOfImplWasmOpcode,
    __args_6: *mut AggregateOfImplSimd128DomainSimd128,
    __args_7: *mut OneOfImplI32,
    __args_8: *mut InRangeImpl<u8>,
    __args_9: *mut InRangeImpl<i32>,
    __args_10: *mut ArbitraryImplBool,
) {
    AggregateOfImplInitClosureWasmOpcodeElementOfImplWasmOpcode::call(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10,
    );
}

#[inline]
pub unsafe fn __invoke_constructor_of_closure(
    __args: *mut AggregateOfImplInitClosureConstructorOfClosure,
    __args_2: *mut OneOfImplConstructorOfClosure,
    __args_3: *mut ArbitraryImplBool,
) -> tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool> {
    AggregateOfImplInitClosureConstructorOfClosure::call_constructor_of_closure(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_edge_spec(
    ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    __args: *mut AggregateOfImplInitClosureU8InRangeImplSourceModuleSpec,
    __args_2: *mut SequenceContainerOfImplEdgeSpec,
    __args_3: *mut ElementOfImpl<DefaultExportKind>,
    __args_4: *mut InRangeImpl<u8>,
    __args_5: *mut AggregateOfImplThenSettleKind,
    __args_6: *mut SequenceContainerOfImplStmtSpec,
) {
    AggregateOfImplInitClosureU8InRangeImplSourceModuleSpec::call(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6,
    );
}

#[inline]
pub unsafe fn __invoke_ast_node(__args: *mut NodeCountClosure, __args_2: *const VectorASTNodeAllocator) -> usize {
    NodeCountClosure::call_ast_node(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_wasm_opcode_element_of_impl_ref_u8(
    __args: *mut MapImplInitClosureWasmOpcode,
    __args_2: *mut ElementOfImplWasmOpcode,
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
) -> TupleElementOfImplCorpusTypeU8U8 {
    MapImplInitClosureWasmOpcode::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14,
    )
}

#[inline]
pub unsafe fn __invoke_num_type(
    __args: *mut MapImplInitClosureNumTypeVariant,
    __args_2: *mut VariantOfImplNumType,
) -> tuple<VariantElementOfImplCorpusTypeVariantTuple> {
    MapImplInitClosureNumTypeVariant::call_num_type(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_i32(__args: *mut FixtureDriverTestClosureI32TupleDomain, __args_2: *mut i32) {
    FixtureDriverTestClosureI32TupleDomain::call_simplified_lowering_fuzz_test(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_module_graph_spec(
    __args: *mut FixtureDriverTestClosureModuleGraphSpec,
    __args_2: *mut ModuleGraphSpec,
) {
    FixtureDriverTestClosureModuleGraphSpec::call_module_graph_fuzz_test(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_wasm_opcode_ref(
    __args: *mut FixtureDriverTestClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>,
    __args_2: *mut WasmOpcode,
    __args_3: *mut WasmOpcode,
    __args_4: *mut WasmOpcode,
    __args_5: *mut WasmOpcode,
    __args_6: *mut array<Simd128, 2>,
    __args_7: *mut i32,
    __args_8: *mut u8,
    __args_9: *mut i32,
    __args_10: *mut bool,
) {
    FixtureDriverTestClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::call_wasm_opcode_ref(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10);
}

#[inline]
pub unsafe fn __invoke_string_view_for_each_input_closure(
    ret: *mut Status,
    __args: *mut ForEachInputClosure,
    __args_2: basic_string_view<i8, CharTraitsI8>,
    __args_3: optional<i32>,
    __args_4: *mut basic_string<i8>,
) {
    {
        rt::temp!(t, basic_string<i8>);
        ForEachInputClosure::call(ret, __args, __args_2, __args_3, {
            <basic_string<i8>>::construct_move(t.p(), __args_4);
            t.live()
        });
    }
}

#[inline]
pub unsafe fn __invoke_u8(
    ret: *mut IRObject,
    __args: *mut IRObjectFromCorpusClosureU8,
    __args_2: *const u8,
    __args_3: *const u8,
    __args_4: *const u8,
    __args_5: *const u8,
    __args_6: *const u8,
    __args_7: *const u8,
    __args_8: *const u8,
    __args_9: *const u8,
    __args_10: *const u8,
    __args_11: *const u8,
    __args_12: *const u8,
    __args_13: *const u8,
    __args_14: *const u8,
    __args_15: *const u8,
    __args_16: *const u8,
    __args_17: *const u8,
) {
    IRObjectFromCorpusClosureU8::call(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10,
        __args_11, __args_12, __args_13, __args_14, __args_15, __args_16, __args_17,
    );
}

#[inline]
pub unsafe fn __invoke_wasm_code(
    __args: *mut AllOfClosureGetValidCompiledModuleBytesClosure,
    __args_2: *mut WasmCode,
) -> bool {
    AllOfClosureGetValidCompiledModuleBytesClosure::call_wasm_code(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_g_ced(
    __args: *mut FindGenericClosure<*const BasicMemberGCedConstUntracedMemberTag, *const GCed>,
    __args_2: *const BasicMemberGCedConstUntracedMemberTag,
) -> bool {
    FindGenericClosure::<*const BasicMemberGCedConstUntracedMemberTag, *const GCed>::call_g_ced(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_alt_ref(
    __args: *mut DestroyClosure<TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple>,
    __args_2: *mut AltElementOfImplCorpusTypeTupleVariantTupleListTuple,
) {
    DestroyClosure::<TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple>::call_element_of_impl_corpus_type(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_alt_ref_2(
    __args: *mut DestroyClosure<TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple>,
    __args_2: *mut AltTupleVariantTupleVariantTupleListTuple,
) {
    DestroyClosure::<TraitsElementOfImplCorpusTypeTupleVariantTupleListTuple>::call_element_of_impl_corpus_type_2(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_alt_alt(
    __args: *mut CtorGenericConstructClosureCopyableAnyList,
    __args_2: *const __alt<0, CopyableAny>,
) {
    CtorGenericConstructClosureCopyableAnyList::call_copyable_any_traits_copy_constructor_copyable_any_list_tuple(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_alt_alt_move(
    __args: *mut CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple,
    __args_2: *mut AltElementOfImplCorpusTypeTupleVariantTupleListTuple,
) {
    CtorGenericConstructClosureTupleVariantTupleVariantTupleListTuple::call_tuple(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_alt_alt_move_2(
    __args: *mut CtorGenericConstructClosureCopyableAnyListTuple,
    __args_2: *mut AltStringTupleListTuple,
) {
    CtorGenericConstructClosureCopyableAnyListTuple::call_copyable_any_traits_move_constructor_copyable_any_list_tuple(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_string_view_fn(
    __args: *const AnyInvocable<Impl_2<CoreImplStringView>>,
    __args_2: basic_string_view<i8, CharTraitsI8>,
    __args_3: Span<basic_string<i8>>,
) {
    Impl_2::<CoreImplStringView>::call_string_view(__args as *const Impl_2<CoreImplStringView>, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_string_view_member(
    __args: *mut __bind_front_t<*mut FuzzTestFuzzerImpl>,
    __args_2: basic_string_view<i8, CharTraitsI8>,
    __args_3: optional<i32>,
    __args_4: *mut FuzzTestFuzzerImplInput,
) {
    __perfect_forward_impl::<*mut FuzzTestFuzzerImpl>::call_with_args(
        __args as *mut __perfect_forward_impl<*mut FuzzTestFuzzerImpl>,
        __args_2,
        __args_3,
        __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_member(__args: *mut __bind_front_t<*mut RuntimeWatchdog>) {
    __perfect_forward_impl::<*mut RuntimeWatchdog>::call(__args as *mut __perfect_forward_impl<*mut RuntimeWatchdog>);
}

#[inline]
pub unsafe fn __invoke_test_class1(__args: __equal_to, __args_2: TestClass1, __args_3: TestClass1) -> bool {
    __args.call_test_class1(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_number_format_span(
    __args: __equal_to,
    __args_2: *const NumberFormatSpan,
    __args_3: *const NumberFormatSpan,
) -> bool {
    __args.call_number_format_span(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_object(__args: __equal_to, __args_2: TaggedObject, __args_3: TaggedObject) -> bool {
    __args.call_object(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_string(
    __args: __equal_to,
    __args_2: *mut basic_string<i8>,
    __args_3: *mut basic_string<i8>,
) -> bool {
    __args.call_string(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_u32(__args: plus<u32>, __args_2: u32, __args_3: u32) -> u32 { __args.call(__args_2, __args_3) }

#[inline]
pub unsafe fn __invoke_u16(__args: plus<u16>, __args_2: u16, __args_3: u16) -> u16 { __args.call(__args_2, __args_3) }

#[inline]
pub unsafe fn __invoke_usize_once_impl_std_function_adaptor_ref(__args: OnceActionStdFunctionAdaptorUsize) -> usize {
    __args.call_fn()
}

#[inline]
pub unsafe fn __invoke_isolate(
    __args: OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>>,
    __args_2: *mut *mut Isolate,
    __args_3: *mut Local<SharedArrayBuffer>,
) -> Maybe<u32> {
    __args.call_shared_array_buffer(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_node(
    __args: OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsReduction>,
    __args_2: *mut *mut Node,
) -> Reduction {
    __args.call_reduction(__args_2)
}

#[inline]
pub unsafe fn __invoke_test_body_closure(
    __args: OnceActionStdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>,
) {
    __args.call_fn();
}

#[inline]
pub unsafe fn __invoke_usize_impl_ref(__args: ReturnActionImpl<i32, usize>) -> usize { __args.call() }

#[inline]
pub unsafe fn __invoke_action_adaptor(__args: TypedExpectationActionAdaptor<function_2<usize>>) -> usize {
    __args.call_fn()
}

#[inline]
pub unsafe fn __invoke_action_adaptor_2(__args: TypedExpectationActionAdaptor<function_6>) { __args.call_fn(); }

#[inline]
pub unsafe fn __invoke_fuzz_test_fuzzer_impl(
    __args: *mut rt::MemberFn,
    __args_2: *mut FuzzTestFuzzerImpl,
    __args_3: basic_string_view<i8, CharTraitsI8>,
    __args_4: optional<i32>,
    __args_5: *mut FuzzTestFuzzerImplInput,
) {
    (*__args).get::<unsafe fn(
        *mut FuzzTestFuzzerImpl,
        basic_string_view<i8, CharTraitsI8>,
        usize,
        *const FuzzTestFuzzerImplInput,
    ), _>(__args_2)((*__args).adjust(__args_2), __args_3, rt::same_bytes(__args_4), __args_5);
}

impl __invoke_void_return_wrapper<i32> {
    #[inline]
    pub unsafe fn __call_i32_run_wasm_i32_shr_u_on_different_registers_closure(
        __args: *mut RunWasmI32ShrUOnDifferentRegistersClosure,
        __args_2: i32,
        __args_3: i32,
        __args_4: *mut bool,
    ) -> i32 {
        __invoke_9::<RunWasmI32ShrUOnDifferentRegistersClosure, i32, i32, *mut bool, u32>(
            __args, __args_2, __args_3, __args_4,
        ) as i32
    }
}

impl __invoke_void_return_wrapper<isize> {
    #[inline]
    pub unsafe fn __call_isize_run_wasm_i64_shr_u_on_different_registers_closure(
        __args: *mut RunWasmI64ShrUOnDifferentRegistersClosure,
        __args_2: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize {
        __invoke_9::<RunWasmI64ShrUOnDifferentRegistersClosure, isize, isize, *mut bool, usize>(
            __args, __args_2, __args_3, __args_4,
        ) as isize
    }
}

impl __invoke_void_return_wrapper<*mut rt::c_void> {
    #[inline]
    pub unsafe fn __call_usize(
        __args: *mut TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure,
        __args_2: usize,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }
}

#[inline]
pub unsafe fn __invoke_r_i32(
    __args: *mut RunWasmI32ShrUOnDifferentRegistersClosure,
    __args_2: i32,
    __args_3: i32,
    __args_4: *mut bool,
) -> i32 {
    __invoke_void_return_wrapper::<i32>::__call_i32_run_wasm_i32_shr_u_on_different_registers_closure(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_r_isize(
    __args: *mut RunWasmI64ShrUOnDifferentRegistersClosure,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize {
    __invoke_void_return_wrapper::<isize>::__call_isize_run_wasm_i64_shr_u_on_different_registers_closure(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_r_void(
    __args: *mut TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure,
    __args_2: usize,
) -> *mut rt::c_void {
    __invoke_void_return_wrapper::<*mut rt::c_void>::__call_usize(__args, __args_2)
}

pub const IS_SAME_V: bool = false;

pub static IS_SAME_V_C0_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub const IS_SAME_V_OP_MASK_T: bool = true;

pub static IS_SAME_V_A11F8_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_B11F8_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_A11F8_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C0_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11F8_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11F8_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_B0_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_C1_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C0_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11F8_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11F8_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_B0100_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_B0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C0_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11F8_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11F8_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_D0100_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_B0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C0_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11F8_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11F8_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_A0_D0100_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C0_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11F8_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11F8_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_A0_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V_OP_MASK_T);

pub static IS_SAME_V_C0_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A11_F8_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B11_F8_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A1_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_C1_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_B0100_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_D0100_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);

pub static IS_SAME_V_A0_VOID_STATIC: rt::Const<bool> = rt::Const::new(IS_SAME_V);
