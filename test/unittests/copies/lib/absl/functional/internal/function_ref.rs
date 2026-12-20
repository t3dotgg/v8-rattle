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
use crate::lib::absl::functional::any_invocable::AnyInvocable_2;
use crate::lib::absl::functional::internal::function_ref;
use crate::lib::absl::functional::internal::function_ref::{
    VoidPtr, invoke_object_2, invoke_object_fuzz_test, invoke_object_ref, invoke_object_ref_2,
    invoke_object_string_view, invoke_object_usize, invoke_object_void_ptr_ref,
};
use crate::lib::absl::strings::cord::Cord;
use crate::lib::absl::strings::str_format::FormatRawSink;
use crate::lib::absl::types::span::Span;
use crate::lib::functional::__bind_front_t;
use crate::lib::json::value::Value;
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::TupleMemberPtr;
use crate::lib::vector::{
    VectorIdentityMapOnClientThread, VectorInfiniteLooperThread, VectorTrustedToSharedTrustedPointerOnClient, vector,
};
use crate::src::heap::local_heap::{ExecuteMainThreadWhileParkedClosure, ExecuteWhileParkedClosure};
use crate::src::heap::parked_scope::ParkedJoinAllClosure;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::ValueType;
use crate::test_::unittests::api::isolate_unittest::IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure;
use crate::test_::unittests::copies::lib::functional::{
    invoke_execute_main_thread_while_parked_closure, invoke_execute_while_parked_closure, invoke_fn_any_invocable,
    invoke_fn_ref, invoke_for_each_input_closure, invoke_invoke_mock_closure, invoke_list_registered_tests_closure,
    invoke_member_bind_front_t, invoke_run_command_closure,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImplConstructorOfClosure;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode, AggregatePrinterPrintCorpusValueClosureU8,
    AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl,
};
use crate::test_::unittests::heap::concurrent_allocation_unittest::{
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure,
    ConcurrentBlackAllocationThreadRunClosure,
};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::VerifyMarkingClosure;
use crate::test_::unittests::heap::heap_allocator_unittest::HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure;
use crate::test_::unittests::heap::heap_unittest::TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure;
use crate::test_::unittests::heap::local_handles_unittest::LocalHandlesThreadRunClosure;
use crate::test_::unittests::heap::persistent_handles_unittest::PersistentHandlesThreadRunClosure;
use crate::test_::unittests::heap::shared_heap_unittest::{
    ConcurrentThreadRunClosure, SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure,
    SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure,
    SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure, StateWithHandle, StateWithRawPointer,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::strings::shared_strings_unittest::{
    IsolateParkOnDisposeWrapperClosure, SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashI32, HashU16, HashU8};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::fuzzing_bit_gen::{
    FuzzingBitGenInvokeMockClosure, FuzzingBitGenInvokeMockClosure_2,
};
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::{ListRegisteredTestsClosure, RunSpecifiedFuzzTestClosure};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionSpec, AggregateOfImplFieldType, AggregateOfImplFn,
    AggregateOfImplI32, AggregateOfImplI32Vector, AggregateOfImplModule, AggregateOfImplModuleGraphSpec,
    AggregateOfImplRecursionGroup, AggregateOfImplStringStringBasicString,
    AggregateOfImplStringStringSequenceContainerOfImpl, AggregateOfImplStringValue, AggregateOfImplValType,
    AggregateOfImplWasmOpcode, AggregateOfImplYes, AggregateOfImpl_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImplBool, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplFieldType, SequenceContainerOfImplI32,
    SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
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
    AggregatePrinterPrintCorpusValueClosure, AggregatePrinterPrintCorpusValueClosureConstructorOfClosure,
    AggregatePrinterPrintCorpusValueClosureFloat32, AggregatePrinterPrintCorpusValueClosureFuzzExtMulPairwiseTree,
    AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplArray,
    AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplTuple,
    AggregatePrinterPrintCorpusValueClosureI32InRangeImplI32, AggregatePrinterPrintCorpusValueClosureSimd128,
    AggregatePrinterPrintCorpusValueClosureSimd128Array, AggregatePrinterPrintCorpusValueClosureSimd128DomainArray,
    AggregatePrinterPrintCorpusValueClosureSimd128DomainDomain, AggregatePrinterPrintCorpusValueClosureU16,
    AggregatePrinterPrintCorpusValueClosureU8Domain, AggregatePrinterPrintCorpusValueClosureU8SequenceContainerOfImpl,
    AggregatePrinterPrintCorpusValueClosureWasmOpcode, AggregatePrinterPrintCorpusValueClosure_2,
};
use crate::third_party::re2::src::re2::dfa::{DFAState, StateHash};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterHash;
use crate::third_party::re2::src::re2::regexp::Regexp;

pub unsafe fn invoke_object_plain_execute_while_parked_closure_2(p0: usize) {
    invoke_object_ref::<ExecuteWhileParkedClosure<PersistentHandlesThreadRunClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure(p0: usize) {
    function_ref::invoke_object_execute_while_parked_closure::<
        ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_7(p0: usize) {
    function_ref::invoke_object_execute_while_parked_closure::<ParkedJoinAllClosure<VectorInfiniteLooperThread>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_5(p0: usize) {
    invoke_object_ref::<ExecuteWhileParkedClosure<LocalHandlesThreadRunClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_4(p0: usize) {
    function_ref::invoke_object_execute_while_parked_closure::<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_6(p0: usize) {
    invoke_object_execute_while_parked_closure(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_3(p0: usize) {
    invoke_object_ref::<ExecuteWhileParkedClosure<ConcurrentBlackAllocationThreadRunClosure>>(rt::same_bytes(p0))
}

///
/// invoke_object and invoke_function provide static "Invoke" functions that can be
/// used as Invokers for objects or functions respectively.
///
/// static_cast<R> handles the case the return type is void.
pub unsafe fn invoke_object_execute_while_parked_closure(ptr: VoidPtr) {
    invoke_execute_while_parked_closure(
        ptr.obj
            as *mut ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>,
    );
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_11(p0: usize) {
    function_ref::invoke_object_execute_main_thread_while_parked_closure::<
        SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_2(p0: usize) {
    invoke_object_ref::<ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithRawPointer>>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_8(p0: usize) {
    function_ref::invoke_object_execute_main_thread_while_parked_closure::<
        SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure(p0: usize) {
    invoke_object_ref::<
        ExecuteMainThreadWhileParkedClosure<
            ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure,
        >,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_10(p0: usize) {
    invoke_object_ref::<ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_12(p0: usize) {
    invoke_object_ref::<
        ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_15(p0: usize) {
    invoke_object_ref::<ExecuteMainThreadWhileParkedClosure<IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_16(p0: usize) {
    invoke_object_ref::<ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_5(p0: usize) {
    function_ref::invoke_object_execute_main_thread_while_parked_closure::<
        SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_7(p0: usize) {
    invoke_object_ref::<ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithHandle>>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_17(p0: usize) {
    function_ref::invoke_object_execute_main_thread_while_parked_closure::<
        SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_13(p0: usize) {
    invoke_object_ref::<
        ExecuteMainThreadWhileParkedClosure<
            SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
        >,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_9(p0: usize) {
    function_ref::invoke_object_execute_main_thread_while_parked_closure::<
        SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_14(p0: usize) {
    invoke_object_execute_main_thread_while_parked_closure(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_4(p0: usize) {
    invoke_object_ref::<
        ExecuteMainThreadWhileParkedClosure<HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_3(p0: usize) {
    function_ref::invoke_object_execute_main_thread_while_parked_closure::<
        SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_6(p0: usize) {
    invoke_object_ref::<ExecuteMainThreadWhileParkedClosure<IsolateParkOnDisposeWrapperClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_execute_main_thread_while_parked_closure(ptr: VoidPtr) {
    invoke_execute_main_thread_while_parked_closure(ptr.obj as *mut ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure>);
}

pub unsafe fn invoke_object_plain_verify_marking_closure(p0: usize) {
    invoke_object_ref_2::<VerifyMarkingClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_invoke_mock_closure_fast_type_id_type(
    p0: usize,
    p1: usize,
    p2: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) {
    invoke_object_invoke_mock_closure(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn invoke_object_invoke_mock_closure(
    ptr: VoidPtr,
    args: FastTypeIdType,
    args_2: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) {
    invoke_invoke_mock_closure(ptr.obj as *mut FuzzingBitGenInvokeMockClosure, args, args_2);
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
    p1: string_view,
    p2: usize,
    p3: *mut FuzzTestFuzzerImplInput,
) {
    invoke_object_2::<
        string_view,
        optional<i32>,
        *mut FuzzTestFuzzerImplInput,
        TryReadCorpusFromFilesClosure,
        FuzzTestFuzzerImplInput,
    >(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn invoke_object_plain_populate_from_seeds_closure(
    p0: usize,
    p1: string_view,
    p2: usize,
    p3: *mut FuzzTestFuzzerImplInput,
) {
    invoke_object_2::<
        string_view,
        optional<i32>,
        *mut FuzzTestFuzzerImplInput,
        PopulateFromSeedsClosure,
        FuzzTestFuzzerImplInput,
    >(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn invoke_object_plain_print_report_closure(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    invoke_object_2::<FormatRawSink, usize, string_view, RuntimePrintReportClosure, string_view>(
        rt::same_bytes(p0),
        p1,
        p2,
        p3,
    )
}

pub unsafe fn invoke_object_plain_print_report_closure_2(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    invoke_object_2::<FormatRawSink, usize, string_view, RuntimePrintReportClosure_2, string_view>(
        rt::same_bytes(p0),
        p1,
        p2,
        p3,
    )
}

pub unsafe fn invoke_object_plain_read_reproducer_to_minimize_closure(
    p0: usize,
    p1: string_view,
    p2: usize,
    p3: *mut FuzzTestFuzzerImplInput,
) {
    invoke_object_2::<
        string_view,
        optional<i32>,
        *mut FuzzTestFuzzerImplInput,
        ReadReproducerToMinimizeClosure,
        FuzzTestFuzzerImplInput,
    >(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn invoke_object_plain_for_each_input_closure(
    p0: *mut Status,
    p1: usize,
    p2: string_view,
    p3: usize,
    p4: *mut string,
) {
    invoke_object_for_each_input_closure(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3), p4)
}

pub unsafe fn invoke_object_for_each_input_closure(
    ret: *mut Status,
    ptr: VoidPtr,
    args: string_view,
    args_2: optional<i32>,
    args_3: *mut string,
) {
    invoke_for_each_input_closure(ret, ptr.obj as *mut ForEachInputClosure, args, args_2, args_3);
}

pub unsafe fn invoke_object_plain_minimize_corpus_if_in_minimization_mode_closure(
    p0: usize,
    p1: string_view,
    p2: usize,
    p3: *mut FuzzTestFuzzerImplInput,
) {
    invoke_object_2::<
        string_view,
        optional<i32>,
        *mut FuzzTestFuzzerImplInput,
        MinimizeCorpusIfInMinimizationModeClosure,
        FuzzTestFuzzerImplInput,
    >(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn invoke_object_plain_set_message_closure(p0: usize, p1: string_view, p2: *const Cord) {
    invoke_object_void_ptr_ref::<string_view, *const Cord, SetMessageClosure>(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn invoke_object_plain_run_command_closure_void(p0: usize, p1: string_view) {
    invoke_object_string_view::<RunCommandClosure_2>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_run_command_closure_void_2(p0: usize, p1: string_view) {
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
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosureI32InRangeImplI32,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_32(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<FormatRawSink, usize, string_view, AggregatePrinterPrintCorpusValueClosureU8, string_view>(
        rt::same_bytes(p0),
        p1,
        p2,
        p3,
    )
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_6(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_27(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplArray,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_20(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<FormatRawSink, usize, string_view, AggregatePrinterPrintCorpusValueClosureSimd128, string_view>(
        rt::same_bytes(p0),
        p1,
        p2,
        p3,
    )
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_4(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2, ElementOfImpl<ValueType>>,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_17(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosure<AggregateOfImplI32Vector, SequenceContainerOfImplI32, InRangeImpl<i32>>,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure(p0: usize, p1: FormatRawSink, p2: usize, p3: string_view) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplTuple,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_10(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplRecursionGroup, SequenceContainerOfImplRecursionGroup>,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_2(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModule, SequenceContainerOfImplModule>,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_15(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFieldType, SequenceContainerOfImplFieldType>,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_16(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosure<AggregateOfImplStringValue, ArbitraryImplString, Domain<Value>>,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_8(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModuleGraphSpec, AggregateOfImplDriverActionSpec>,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_31(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplStringStringBasicString, ArbitraryImplString>,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_11(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosure<AggregateOfImplWasmOpcode, ElementOfImplWasmOpcode, Domain<Float32>>,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_25(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<FormatRawSink, usize, string_view, AggregatePrinterPrintCorpusValueClosureFloat32, string_view>(
        rt::same_bytes(p0),
        p1,
        p2,
        p3,
    )
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_12(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosureSimd128DomainArray,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_22(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<FormatRawSink, usize, string_view, AggregatePrinterPrintCorpusValueClosureU16, string_view>(
        rt::same_bytes(p0),
        p1,
        p2,
        p3,
    )
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_13(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosure<
            AggregateOfImplConstructorOfClosure,
            OneOfImplConstructorOfClosure,
            ArbitraryImplBool,
        >,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_24(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_28(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosure<
            AggregateOfImplValType,
            SequenceContainerOfImplConstructorOfClosureValType,
            SequenceContainerOfImplConstructorOfClosureValType,
        >,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_14(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosureU8SequenceContainerOfImpl,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_7(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosureConstructorOfClosure,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_19(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFn, MapImplValue>,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_21(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosureSimd128DomainDomain,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_3(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplYes, AggregateOfImplConstructorOfClosure>,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_26(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<FormatRawSink, usize, string_view, AggregatePrinterPrintCorpusValueClosureSimd128Array, string_view>(
        rt::same_bytes(p0),
        p1,
        p2,
        p3,
    )
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_5(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplI32, InRangeImpl<i32>>,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_18(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<FormatRawSink, usize, string_view, AggregatePrinterPrintCorpusValueClosureU8Domain, string_view>(
        rt::same_bytes(p0),
        p1,
        p2,
        p3,
    )
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_29(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<FormatRawSink, usize, string_view, AggregatePrinterPrintCorpusValueClosureWasmOpcode, string_view>(
        rt::same_bytes(p0),
        p1,
        p2,
        p3,
    )
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_9(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosure<
            AggregateOfImplStringStringSequenceContainerOfImpl,
            SequenceContainerOfImplI8InRangeImpl,
            SequenceContainerOfImplI8InRangeImpl,
        >,
        string_view,
    >(rt::same_bytes(p0), p1, p2, p3)
}

pub unsafe fn invoke_object_plain_print_corpus_value_closure_23(
    p0: usize,
    p1: FormatRawSink,
    p2: usize,
    p3: string_view,
) {
    invoke_object_2::<
        FormatRawSink,
        usize,
        string_view,
        AggregatePrinterPrintCorpusValueClosureFuzzExtMulPairwiseTree,
        string_view,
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
    invoke_object_usize::<Hash<DictionaryEntry<string>>, DictionaryEntry<string>, true, 0, *const DictionaryEntry<string>>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_i32(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashI32,
        DictionaryEntry<vector<i32, allocator<i32>>>,
        true,
        0,
        *const DictionaryEntry<vector<i32, allocator<i32>>>,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_u8_vector(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashU8,
        DictionaryEntry<vector<u8, allocator<u8>>>,
        true,
        0,
        *const DictionaryEntry<vector<u8, allocator<u8>>>,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_u16_vector(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashU16,
        DictionaryEntry<vector<u16, allocator<u16>>>,
        true,
        0,
        *const DictionaryEntry<vector<u16, allocator<u16>>>,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_u8_hash(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<u8>, i8, true, 0, i8>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_u8_hash_2(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<u8>, u8, true, 0, u8>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_u32(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<u32>, i32, true, 0, i32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_u16_hash(p0: usize, p1: usize) -> usize {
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

pub unsafe fn invoke_object_plain_fn(p0: usize, p1: string_view, p2: Span<string>) {
    invoke_object_fn(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn invoke_object_fn(ptr: VoidPtr, args: string_view, args_2: Span<string>) {
    invoke_fn_any_invocable(ptr.obj as *const AnyInvocable_2, args, args_2);
}

pub unsafe fn invoke_object_plain_member(p0: usize, p1: string_view, p2: usize, p3: *mut FuzzTestFuzzerImplInput) {
    invoke_object_member(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
}

pub unsafe fn invoke_object_member(
    ptr: VoidPtr,
    args: string_view,
    args_2: optional<i32>,
    args_3: *mut FuzzTestFuzzerImplInput,
) {
    invoke_member_bind_front_t(
        ptr.obj as *mut __bind_front_t<*mut FuzzTestFuzzerImpl, TupleMemberPtr<*mut FuzzTestFuzzerImpl>>,
        args,
        args_2,
        args_3,
    );
}

pub unsafe fn invoke_function(mut ptr: VoidPtr, args: Float32, args_2: Float32) -> Float32 {
    let f: Option<unsafe fn(u32, u32) -> Float32> =
        rt::bit_cast(rt::plain_callback::<_, Option<unsafe fn()>>(*ptr.fun()));
    invoke_fn_ref(f, args, args_2)
}

pub unsafe fn invoke_function_plain(p0: usize, p1: u32, p2: u32) -> Float32 {
    invoke_function(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}
