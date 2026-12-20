// Copyright 2019 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/functional/internal/function_ref.h

use crate::lib::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::absl::functional::any_invocable::AnyInvocable;
use crate::lib::absl::functional::internal::any_invocable::{CoreImplStringView, Impl_2};
use crate::lib::absl::functional::internal::function_ref::{
    VoidPtr, invoke_object_2, invoke_object_fuzz_test, invoke_object_string_view, invoke_object_usize,
    invoke_object_void_ptr_ref,
};
use crate::lib::absl::strings::cord::Cord;
use crate::lib::absl::strings::str_format::FormatRawSink;
use crate::lib::absl::types::span::Span;
use crate::lib::functional::{__bind_front_t, invoke_5};
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorI32Allocator, VectorU16Allocator, VectorWasmType};
use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::copies::lib::functional::{
    invoke_fn, invoke_for_each_input_closure, invoke_invoke_mock_closure, invoke_list_registered_tests_closure,
    invoke_member___bind_front_t_ref, invoke_run_command_closure,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashString};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::fuzzing_bit_gen::{
    FuzzingBitGenInvokeMockClosure, FuzzingBitGenInvokeMockClosure_2,
};
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::{ListRegisteredTestsClosure, RunSpecifiedFuzzTestClosure};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplFieldTypeAggregateOfImpl,
    AggregateOfImplFieldTypeVectorSequenceContainerOfImpl, AggregateOfImplFn, AggregateOfImplModule,
    AggregateOfImplModuleGraphSpec, AggregateOfImplRecursionGroup, AggregateOfImplSourceModuleSpec,
    AggregateOfImplStringArbitraryImplStringTuple,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImplString;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    SequenceContainerOfImplFieldType, SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::MapImplValue;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::RegisterFuzzTestsAsGoogleTestsClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    ForEachInputClosure, FuzzTest, FuzzTestFuzzerImpl, FuzzTestFuzzerImplInput,
    MinimizeCorpusIfInMinimizationModeClosure, PopulateFromSeedsClosure, ReadReproducerToMinimizeClosure,
    RuntimePrintReportClosure, RuntimePrintReportClosure_2, TryReadCorpusFromFilesClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::status::SetMessageClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::subprocess::{
    RunCommandClosure, RunCommandClosure_2, RunCommandClosure_3,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinterPrintCorpusValueClosureFieldType, AggregatePrinterPrintCorpusValueClosureFloat32,
    AggregatePrinterPrintCorpusValueClosureFunctionType, AggregatePrinterPrintCorpusValueClosureI32ArbitraryImpl,
    AggregatePrinterPrintCorpusValueClosureI32InRangeImplSimd128,
    AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode,
    AggregatePrinterPrintCorpusValueClosureI32SetTuple, AggregatePrinterPrintCorpusValueClosureI32VectorTuple,
    AggregatePrinterPrintCorpusValueClosureNo_3, AggregatePrinterPrintCorpusValueClosureRecursionGroup,
    AggregatePrinterPrintCorpusValueClosureSimd128Array,
    AggregatePrinterPrintCorpusValueClosureSimd128DomainFuzzBinopOp,
    AggregatePrinterPrintCorpusValueClosureSimd128DomainSimd128Array,
    AggregatePrinterPrintCorpusValueClosureSimd128DomainSimd128Domain,
    AggregatePrinterPrintCorpusValueClosureStringPair, AggregatePrinterPrintCorpusValueClosureStringTuple,
    AggregatePrinterPrintCorpusValueClosureU16, AggregatePrinterPrintCorpusValueClosureU8InRangeImpl,
    AggregatePrinterPrintCorpusValueClosureU8VectorDomain,
    AggregatePrinterPrintCorpusValueClosureU8VectorSequenceContainerOfImplBool,
    AggregatePrinterPrintCorpusValueClosureU8VectorSequenceContainerOfImplI32,
    AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplSimd128,
    AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplWasmOpcode,
    AggregatePrinterPrintCorpusValueClosureWasmOpcodeTuple, AggregatePrinterPrintCorpusValueClosureYes,
    AggregatePrinterPrintCorpusValueClosure_2,
};
use crate::third_party::re2::src::re2::dfa::{DFAState, StateHash};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterHash;
use crate::third_party::re2::src::re2::regexp::Regexp;

pub unsafe fn invoke_object_plain_invoke_mock_closure_fast_type_id_type(
    p0: usize,
    p1: usize,
    p2: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) {
    invoke_object_invoke_mock_closure(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

///
/// invoke_object and invoke_function provide static "Invoke" functions that can be
/// used as Invokers for objects or functions respectively.
///
/// static_cast<R> handles the case the return type is void.
pub unsafe fn invoke_object_invoke_mock_closure(
    ptr: VoidPtr,
    args: FastTypeIdType,
    args_3: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) {
    invoke_invoke_mock_closure(ptr.obj as *mut FuzzingBitGenInvokeMockClosure, args, args_3);
}

pub unsafe fn invoke_object_plain_invoke_mock_closure_void(p0: usize, p1: *mut rt::c_void, p2: usize) {
    invoke_object_void_ptr_ref::<*mut rt::c_void, usize, FuzzingBitGenInvokeMockClosure_2>(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn invoke_object_plain_list_registered_tests_closure(p0: usize, p1: *mut FuzzTest) {
    invoke_object_list_registered_tests_closure(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_list_registered_tests_closure(ptr: VoidPtr, args: *mut FuzzTest) {
    invoke_list_registered_tests_closure(ptr.obj as *mut ListRegisteredTestsClosure, args);
}

pub unsafe fn invoke_object_plain_run_specified_fuzz_test_closure(p0: usize, p1: *mut FuzzTest) {
    invoke_object_fuzz_test::<RunSpecifiedFuzzTestClosure>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_register_fuzz_tests_as_google_tests_closure(p0: usize, p1: *mut FuzzTest) {
    invoke_object_fuzz_test::<RegisterFuzzTestsAsGoogleTestsClosure>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_try_read_corpus_from_files_closure(
    p0: usize,
    p1: basic_string_view<i8, CharTraitsI8>,
    p2: usize,
    p3: *mut FuzzTestFuzzerImplInput,
) {
    invoke_object_2::<
        basic_string_view<i8, CharTraitsI8>,
        optional<i32>,
        *mut FuzzTestFuzzerImplInput,
        TryReadCorpusFromFilesClosure,
        FuzzTestFuzzerImplInput,
    >(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn invoke_object_plain_populate_from_seeds_closure(
    p0: usize,
    p1: basic_string_view<i8, CharTraitsI8>,
    p2: usize,
    p3: *mut FuzzTestFuzzerImplInput,
) {
    invoke_object_2::<
        basic_string_view<i8, CharTraitsI8>,
        optional<i32>,
        *mut FuzzTestFuzzerImplInput,
        PopulateFromSeedsClosure,
        FuzzTestFuzzerImplInput,
    >(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn invoke_object_plain_print_report_closure(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        RuntimePrintReportClosure,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_report_closure_2(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        RuntimePrintReportClosure_2,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_read_reproducer_to_minimize_closure(
    p0: usize,
    p1: basic_string_view<i8, CharTraitsI8>,
    p2: usize,
    p3: *mut FuzzTestFuzzerImplInput,
) {
    invoke_object_2::<
        basic_string_view<i8, CharTraitsI8>,
        optional<i32>,
        *mut FuzzTestFuzzerImplInput,
        ReadReproducerToMinimizeClosure,
        FuzzTestFuzzerImplInput,
    >(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn invoke_object_plain_for_each_input_closure(
    p0: *mut Status,
    p1: usize,
    p2: basic_string_view<i8, CharTraitsI8>,
    p3: usize,
    p4: *mut basic_string<i8>,
) {
    invoke_object_for_each_input_closure(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3), p4)
}

pub unsafe fn invoke_object_for_each_input_closure(
    ret: *mut Status,
    ptr: VoidPtr,
    args: basic_string_view<i8, CharTraitsI8>,
    args_3: optional<i32>,
    args_4: *mut basic_string<i8>,
) {
    invoke_for_each_input_closure(ret, ptr.obj as *mut ForEachInputClosure, args, args_3, args_4);
}

pub unsafe fn invoke_object_plain_minimize_corpus_if_in_minimization_mode_closure(
    p0: usize,
    p1: basic_string_view<i8, CharTraitsI8>,
    p2: usize,
    p3: *mut FuzzTestFuzzerImplInput,
) {
    invoke_object_2::<
        basic_string_view<i8, CharTraitsI8>,
        optional<i32>,
        *mut FuzzTestFuzzerImplInput,
        MinimizeCorpusIfInMinimizationModeClosure,
        FuzzTestFuzzerImplInput,
    >(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn invoke_object_plain_set_message_closure(
    p0: usize,
    p1: basic_string_view<i8, CharTraitsI8>,
    p2: *const Cord,
) {
    invoke_object_void_ptr_ref::<basic_string_view<i8, CharTraitsI8>, *const Cord, SetMessageClosure>(
        rt::same_bytes(p0),
        p1,
        p2,
    )
}

pub unsafe fn invoke_object_plain_run_command_closure_void(p0: usize, p1: basic_string_view<i8, CharTraitsI8>) {
    invoke_object_string_view::<RunCommandClosure_2>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_run_command_closure_void_2(p0: usize, p1: basic_string_view<i8, CharTraitsI8>) {
    invoke_object_string_view::<RunCommandClosure_3>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_run_command_closure_bool(p0: usize) -> bool {
    invoke_object_run_command_closure(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_run_command_closure(ptr: VoidPtr) -> bool {
    invoke_run_command_closure(ptr.obj as *mut RunCommandClosure)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_30(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureI32SetTuple,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_32(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureU8InRangeImpl,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_6(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplWasmOpcode,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_27(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureI32ArbitraryImpl,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_20(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureSimd128Array,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_4(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureYes,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_17(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureI32VectorTuple,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureU8VectorSequenceContainerOfImplBool,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_10(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplRecursionGroup, SequenceContainerOfImplRecursionGroup>,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_2(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModule, SequenceContainerOfImplModule>,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_15(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
            SequenceContainerOfImplFieldType,
        >,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_16(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureStringPair,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_8(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModuleGraphSpec, AggregateOfImplSourceModuleSpec>,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_31(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplStringArbitraryImplStringTuple, ArbitraryImplString>,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_11(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureWasmOpcodeTuple,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_25(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureFloat32,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_12(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureSimd128DomainSimd128Array,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_22(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureU16,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_13(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureFieldType,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_24(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplSimd128,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_28(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureFunctionType,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_14(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureU8VectorSequenceContainerOfImplI32,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_7(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureRecursionGroup,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_19(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFn, MapImplValue>,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_21(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureSimd128DomainSimd128Domain,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_3(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplFieldTypeAggregateOfImpl,
            AggregateOfImplConstructorOfClosure,
        >,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_26(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_5(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureNo_3,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_18(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureU8VectorDomain,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_29(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureSimd128DomainFuzzBinopOp,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_9(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureStringTuple,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_23(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: basic_string_view<i8, CharTraitsI8>,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        basic_string_view<i8, CharTraitsI8>,
        AggregatePrinterPrintCorpusValueClosureI32InRangeImplSimd128,
        basic_string_view<i8, CharTraitsI8>,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_hash_eq_hash(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut DFAState>, *mut DFAState, true, 0, *mut DFAState>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_2(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut Regexp>, *mut Regexp, true, 0, *mut Regexp>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_fast_type_id_type(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<FastTypeIdType>, FastTypeIdType, true, 0, FastTypeIdType>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_string(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashString,
        DictionaryEntry<basic_string<i8>>,
        true,
        0,
        *const DictionaryEntry<basic_string<i8>>,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_i32(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        Hash<DictionaryEntry<VectorI32Allocator>>,
        DictionaryEntry<VectorI32Allocator>,
        true,
        0,
        *const DictionaryEntry<VectorI32Allocator>,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_u8_vector_dictionary_entry_hash_hash_key_ref(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        Hash<DictionaryEntry<VectorWasmType>>,
        DictionaryEntry<VectorWasmType>,
        true,
        0,
        *const DictionaryEntry<VectorWasmType>,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_u16_vector_dictionary_entry_hash_hash_key_ref(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        Hash<DictionaryEntry<VectorU16Allocator>>,
        DictionaryEntry<VectorU16Allocator>,
        true,
        0,
        *const DictionaryEntry<VectorU16Allocator>,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_u8_hash_hash_key_ref(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<u8>, i8, true, 0, i8>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_u8_hash_hash_key_ref_2(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<u8>, u8, true, 0, u8>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_u32(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<u32>, i32, true, 0, i32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_u16_hash_hash_key_ref(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<u16>, u16, true, 0, u16>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_snapshot_scope_id(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<SnapshotScopeId>, SnapshotScopeId, true, 0, SnapshotScopeId>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_state_hash(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<StateHash, *mut DFAState, false, 8, *mut DFAState>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_prefilter_hash(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<PrefilterHash, *mut Prefilter, false, 8, *mut Prefilter>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_fn(p0: usize, p1: basic_string_view<i8, CharTraitsI8>, p2: Span<basic_string<i8>>) {
    invoke_object_fn(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn invoke_object_fn(
    ptr: VoidPtr,
    args: basic_string_view<i8, CharTraitsI8>,
    args_3: Span<basic_string<i8>>,
) {
    invoke_fn(ptr.obj as *const AnyInvocable<Impl_2<CoreImplStringView>>, args, args_3);
}

pub unsafe fn invoke_object_plain_member(
    p0: usize,
    p1: basic_string_view<i8, CharTraitsI8>,
    p2: usize,
    p3: *mut FuzzTestFuzzerImplInput,
) {
    invoke_object_member(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn invoke_object_member(
    ptr: VoidPtr,
    args: basic_string_view<i8, CharTraitsI8>,
    args_3: optional<i32>,
    args_4: *mut FuzzTestFuzzerImplInput,
) {
    invoke_member___bind_front_t_ref(ptr.obj as *mut __bind_front_t<*mut FuzzTestFuzzerImpl>, args, args_3, args_4);
}

pub unsafe fn invoke_function(mut ptr: VoidPtr, args: Float32, args_3: Float32) -> Float32 {
    let f: Option<unsafe fn(u32, u32) -> Float32> =
        rt::bit_cast(rt::plain_callback::<_, Option<unsafe fn()>>(*ptr.fun()));
    invoke_5::<
        Option<unsafe fn(u32, u32) -> Float32>,
        Float32,
        Float32,
        *mut Option<unsafe fn(u32, u32) -> Float32>,
        Float32,
    >(f, args, args_3)
}

pub unsafe fn invoke_function_plain(p0: usize, p1: u32, p2: u32) -> Float32 {
    invoke_function(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}
