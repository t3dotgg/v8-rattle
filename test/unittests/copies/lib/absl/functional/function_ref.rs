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
// -----------------------------------------------------------------------------
// File: function_ref.h
// -----------------------------------------------------------------------------
//
// This header file defines the `absl::FunctionRef` type for holding a
// non-owning reference to an object of any invocable type. This function
// reference is typically most useful as a type-erased argument type for
// accepting function types that neither take ownership nor copy the type; using
// the reference type in this case avoids a copy and an allocation. Best
// practices of other non-owning reference-like objects (such as
// `absl::string_view`) apply here.
//
//  An `absl::FunctionRef` is similar in usage to a `std::function` but has the
//  following differences:
//
//  * It doesn't own the underlying object.
//  * It doesn't have a null or empty state.
//  * It never performs deep copies or allocations.
//  * It's much faster and cheaper to construct.
//  * It's trivially copyable and destructable.
//
// Generally, `absl::FunctionRef` should not be used as a return value, data
// member, or to initialize a `std::function`. Such usages will often lead to
// problematic lifetime issues. Once you convert something to an
// `absl::FunctionRef` you cannot make a deep copy later.
//
// This class is suitable for use wherever a "const std::function<>&"
// would be used without making a copy. ForEach functions and other versions of
// the visitor pattern are a good example of when this class should be used.
//
// This class is trivial to copy and should be passed by value.
//
// From third_party/abseil-cpp/absl/functional/function_ref.h

use crate::lib::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::any_invocable::AnyInvocable_2;
use crate::lib::absl::functional::function_ref::{FunctionRef_2, FunctionRef_5};
use crate::lib::absl::functional::internal::function_ref::VoidPtr;
use crate::lib::absl::strings::cord::Cord;
use crate::lib::absl::strings::str_format::FormatRawSink;
use crate::lib::absl::types::span::Span;
use crate::lib::functional::__bind_front_t;
use crate::lib::json::value::Value;
use crate::lib::optional::optional;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::TupleMemberPtr;
use crate::lib::utility::in_place_t;
use crate::lib::vector::{
    VectorIdentityMapOnClientThread, VectorInfiniteLooperThread, VectorTrustedToSharedTrustedPointerOnClient,
};
use crate::src::heap::local_heap::{ExecuteMainThreadWhileParkedClosure, ExecuteWhileParkedClosure};
use crate::src::heap::parked_scope::ParkedJoinAllClosure;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::ValueType;
use crate::test_::unittests::api::isolate_unittest::IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure;
use crate::test_::unittests::copies::lib::absl::functional::internal::function_ref::{
    invoke_function_plain, invoke_object_plain_execute_main_thread_while_parked_closure,
    invoke_object_plain_execute_main_thread_while_parked_closure_10,
    invoke_object_plain_execute_main_thread_while_parked_closure_11,
    invoke_object_plain_execute_main_thread_while_parked_closure_12,
    invoke_object_plain_execute_main_thread_while_parked_closure_13,
    invoke_object_plain_execute_main_thread_while_parked_closure_14,
    invoke_object_plain_execute_main_thread_while_parked_closure_15,
    invoke_object_plain_execute_main_thread_while_parked_closure_16,
    invoke_object_plain_execute_main_thread_while_parked_closure_17,
    invoke_object_plain_execute_main_thread_while_parked_closure_2,
    invoke_object_plain_execute_main_thread_while_parked_closure_3,
    invoke_object_plain_execute_main_thread_while_parked_closure_4,
    invoke_object_plain_execute_main_thread_while_parked_closure_5,
    invoke_object_plain_execute_main_thread_while_parked_closure_6,
    invoke_object_plain_execute_main_thread_while_parked_closure_7,
    invoke_object_plain_execute_main_thread_while_parked_closure_8,
    invoke_object_plain_execute_main_thread_while_parked_closure_9, invoke_object_plain_execute_while_parked_closure,
    invoke_object_plain_execute_while_parked_closure_2, invoke_object_plain_execute_while_parked_closure_3,
    invoke_object_plain_execute_while_parked_closure_4, invoke_object_plain_execute_while_parked_closure_5,
    invoke_object_plain_execute_while_parked_closure_6, invoke_object_plain_execute_while_parked_closure_7,
    invoke_object_plain_fast_type_id_type, invoke_object_plain_fn, invoke_object_plain_for_each_input_closure,
    invoke_object_plain_hash_eq_hash, invoke_object_plain_hash_eq_hash_2, invoke_object_plain_i32,
    invoke_object_plain_invoke_mock_closure_fast_type_id_type, invoke_object_plain_invoke_mock_closure_void,
    invoke_object_plain_list_registered_tests_closure, invoke_object_plain_member,
    invoke_object_plain_minimize_corpus_if_in_minimization_mode_closure,
    invoke_object_plain_populate_from_seeds_closure, invoke_object_plain_prefilter_hash,
    invoke_object_plain_print_corpus_value_closure, invoke_object_plain_print_corpus_value_closure_10,
    invoke_object_plain_print_corpus_value_closure_11, invoke_object_plain_print_corpus_value_closure_12,
    invoke_object_plain_print_corpus_value_closure_13, invoke_object_plain_print_corpus_value_closure_14,
    invoke_object_plain_print_corpus_value_closure_15, invoke_object_plain_print_corpus_value_closure_16,
    invoke_object_plain_print_corpus_value_closure_17, invoke_object_plain_print_corpus_value_closure_18,
    invoke_object_plain_print_corpus_value_closure_19, invoke_object_plain_print_corpus_value_closure_2,
    invoke_object_plain_print_corpus_value_closure_20, invoke_object_plain_print_corpus_value_closure_21,
    invoke_object_plain_print_corpus_value_closure_22, invoke_object_plain_print_corpus_value_closure_23,
    invoke_object_plain_print_corpus_value_closure_24, invoke_object_plain_print_corpus_value_closure_25,
    invoke_object_plain_print_corpus_value_closure_26, invoke_object_plain_print_corpus_value_closure_27,
    invoke_object_plain_print_corpus_value_closure_28, invoke_object_plain_print_corpus_value_closure_29,
    invoke_object_plain_print_corpus_value_closure_3, invoke_object_plain_print_corpus_value_closure_30,
    invoke_object_plain_print_corpus_value_closure_31, invoke_object_plain_print_corpus_value_closure_32,
    invoke_object_plain_print_corpus_value_closure_4, invoke_object_plain_print_corpus_value_closure_5,
    invoke_object_plain_print_corpus_value_closure_6, invoke_object_plain_print_corpus_value_closure_7,
    invoke_object_plain_print_corpus_value_closure_8, invoke_object_plain_print_corpus_value_closure_9,
    invoke_object_plain_print_report_closure, invoke_object_plain_print_report_closure_2,
    invoke_object_plain_read_reproducer_to_minimize_closure,
    invoke_object_plain_register_fuzz_tests_as_google_tests_closure, invoke_object_plain_run_command_closure_bool,
    invoke_object_plain_run_command_closure_void, invoke_object_plain_run_command_closure_void_2,
    invoke_object_plain_run_specified_fuzz_test_closure, invoke_object_plain_set_message_closure,
    invoke_object_plain_snapshot_scope_id, invoke_object_plain_state_hash, invoke_object_plain_string,
    invoke_object_plain_try_read_corpus_from_files_closure, invoke_object_plain_u16_hash,
    invoke_object_plain_u16_vector, invoke_object_plain_u32, invoke_object_plain_u8_hash,
    invoke_object_plain_u8_hash_2, invoke_object_plain_u8_vector, invoke_object_plain_verify_marking_closure,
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
use crate::test_::unittests::strings::shared_strings_unittest::{
    IsolateParkOnDisposeWrapperClosure, SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey, HashKeyDFAState, HashKeyFastTypeIdType, HashKeyI32U32, HashKeyI32Vector, HashKeyI8, HashKeyRegexp,
    HashKeySnapshotScopeId, HashKeyStringDictionaryEntry, HashKeyU16, HashKeyU16Vector, HashKeyU8, HashKeyU8Vector,
};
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

impl FunctionRef_2 {
    /// Internal constructor to supersede the copying constructor
    #[inline]
    pub unsafe fn new_in_place_t_for_each_input_closure(p1: in_place_t, f: *mut ForEachInputClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_for_each_input_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    /// Call the underlying object.
    #[inline]
    pub unsafe fn call_string_view_string(
        ret: *mut Status,
        this: Self,
        args: string_view,
        args_2: optional<i32>,
        args_3: *mut string,
    ) {
        rt::known(this.invoker)(ret, rt::same_bytes(this.ptr), args, rt::same_bytes(args_2), args_3);
    }
}

impl function_ref::FunctionRef<unsafe fn(usize) -> bool> {
    #[inline]
    pub unsafe fn new_in_place_t_run_command_closure(p1: in_place_t, f: *mut RunCommandClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_run_command_closure_bool) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl function_ref::FunctionRef<unsafe fn(usize, usize) -> usize> {
    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_12(p1: in_place_t, f: *mut HashKeyDFAState) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_13(p1: in_place_t, f: *mut HashKeyRegexp) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_fast_type_id_type(p1: in_place_t, f: *mut HashKeyFastTypeIdType) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_fast_type_id_type) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_string_2(p1: in_place_t, f: *mut HashKeyStringDictionaryEntry) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_string) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_i32_vector(p1: in_place_t, f: *mut HashKeyI32Vector) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_i32) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_u8_vector(p1: in_place_t, f: *mut HashKeyU8Vector) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_u8_vector) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_u16_vector(p1: in_place_t, f: *mut HashKeyU16Vector) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_u16_vector) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_u8_hash(p1: in_place_t, f: *mut HashKeyI8) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_u8_hash) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_u8_hash_2(p1: in_place_t, f: *mut HashKeyU8) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_u8_hash_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_u32(p1: in_place_t, f: *mut HashKeyI32U32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_u32) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_u16_hash(p1: in_place_t, f: *mut HashKeyU16) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_u16_hash) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_snapshot_scope_id(p1: in_place_t, f: *mut HashKeySnapshotScopeId) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_snapshot_scope_id) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_state_hash(
        p1: in_place_t,
        f: *mut HashKey<StateHash, *mut DFAState, false, 8>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_state_hash) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_prefilter_hash(
        p1: in_place_t,
        f: *mut HashKey<PrefilterHash, *mut Prefilter, false, 8>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_prefilter_hash) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl function_ref::FunctionRef<unsafe fn(usize)> {
    #[inline]
    pub unsafe fn new_in_place_t_execute_while_parked_closure_2(
        p1: in_place_t,
        f: *mut ExecuteWhileParkedClosure<PersistentHandlesThreadRunClosure>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_execute_while_parked_closure_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_while_parked_closure_17(
        p1: in_place_t,
        f: *mut ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_execute_while_parked_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_while_parked_closure_16(
        p1: in_place_t,
        f: *mut ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_execute_while_parked_closure_4) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_while_parked_closure_15(
        p1: in_place_t,
        f: *mut ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorInfiniteLooperThread>>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_execute_while_parked_closure_7) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_while_parked_closure_11(
        p1: in_place_t,
        f: *mut ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_execute_while_parked_closure_6) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_while_parked_closure_8(
        p1: in_place_t,
        f: *mut ExecuteWhileParkedClosure<ConcurrentBlackAllocationThreadRunClosure>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_execute_while_parked_closure_3) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_while_parked_closure_4(
        p1: in_place_t,
        f: *mut ExecuteWhileParkedClosure<LocalHandlesThreadRunClosure>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_execute_while_parked_closure_5) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_24(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_10),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_12(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithRawPointer>>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_14(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_3),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_9(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_12),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_5(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_15),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_13(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<
            HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_4),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_16(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_17),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_20(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_11),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_6(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<IsolateParkOnDisposeWrapperClosure>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_6),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_10(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithHandle>>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_7),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_15(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_8),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_23(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<
            SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_13),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_21(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<
            ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_18(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_5),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_26(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_16),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_19(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_9),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_25(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<
            ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_14),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_verify_marking_closure(p1: in_place_t, f: *mut VerifyMarkingClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_verify_marking_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl FunctionRef_5 {
    #[inline]
    pub unsafe fn new_in_place_t_invoke_mock_closure_ref(
        p1: in_place_t,
        f: *mut FuzzingBitGenInvokeMockClosure_2,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_invoke_mock_closure_fast_type_id_type) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn call_fast_type_id_type(
        self,
        args: FastTypeIdType,
        args_2: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) {
        rt::known(self.invoker)(rt::same_bytes(self.ptr), rt::same_bytes(args), args_2);
    }
}

impl function_ref::FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)> {
    #[inline]
    pub unsafe fn new_in_place_t_print_report_closure(p1: in_place_t, f: *mut RuntimePrintReportClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_report_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_report_closure_2(p1: in_place_t, f: *mut RuntimePrintReportClosure_2) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_report_closure_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_6(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2, ElementOfImpl<ValueType>>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_4) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_8(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureSimd128DomainDomain,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_21) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_15(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureI32InRangeImplI32,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_30) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_4(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureSimd128,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_20) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_7(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure<
            AggregateOfImplI32Vector,
            SequenceContainerOfImplI32,
            InRangeImpl<i32>,
        >,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_17) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_19(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureFuzzExtMulPairwiseTree,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_23) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_28(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplYes, AggregateOfImplConstructorOfClosure>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_3) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_5(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureSimd128DomainArray,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_12) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_29(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFieldType, SequenceContainerOfImplFieldType>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_15) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_20(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureWasmOpcode,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_29) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_24(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_6) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_10(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureU8SequenceContainerOfImpl,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_14) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_21(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureU8Domain,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_18) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_30(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplModuleGraphSpec,
            AggregateOfImplDriverActionSpec,
        >,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_8) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_22(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureU16,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_22) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_14(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImplStringValue, ArbitraryImplString, Domain<Value>>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_16) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_18(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplModule, SequenceContainerOfImplModule>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_32(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplRecursionGroup,
            SequenceContainerOfImplRecursionGroup,
        >,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_10) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_17(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureFloat32,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_25) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_23(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureSimd128Array,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_26) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_25(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_24) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_13(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplFn, MapImplValue>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_19) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplI32, InRangeImpl<i32>>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_5) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_12(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplTuple,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_11(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureU8,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_32) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_9(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure<
            AggregateOfImplStringStringSequenceContainerOfImpl,
            SequenceContainerOfImplI8InRangeImpl,
            SequenceContainerOfImplI8InRangeImpl,
        >,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_9) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_26(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure<
            AggregateOfImplValType,
            SequenceContainerOfImplConstructorOfClosureValType,
            SequenceContainerOfImplConstructorOfClosureValType,
        >,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_28) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_2(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplArray,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_27) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_3(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplStringStringBasicString, ArbitraryImplString>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_31) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_31(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureConstructorOfClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_7) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_27(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure<
            AggregateOfImplConstructorOfClosure,
            OneOfImplConstructorOfClosure,
            ArbitraryImplBool,
        >,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_13) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_16(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure<
            AggregateOfImplWasmOpcode,
            ElementOfImplWasmOpcode,
            Domain<Float32>,
        >,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_11) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn call_format_raw_sink(self, args: FormatRawSink, args_2: usize, args_3: string_view) {
        rt::known(self.invoker)(rt::same_bytes(self.ptr), args, args_2, args_3);
    }
}

impl function_ref::FunctionRef<unsafe fn(usize, *mut FuzzTest)> {
    #[inline]
    pub unsafe fn new_in_place_t_list_registered_tests_closure(
        p1: in_place_t,
        f: *mut ListRegisteredTestsClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_list_registered_tests_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_run_specified_fuzz_test_closure(
        p1: in_place_t,
        f: *mut RunSpecifiedFuzzTestClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_run_specified_fuzz_test_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_register_fuzz_tests_as_google_tests_closure(
        p1: in_place_t,
        f: *mut RegisterFuzzTestsAsGoogleTestsClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_register_fuzz_tests_as_google_tests_closure),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl function_ref::FunctionRef<unsafe fn(usize, string_view)> {
    #[inline]
    pub unsafe fn new_in_place_t_run_command_closure_2(p1: in_place_t, f: *mut RunCommandClosure_2) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_run_command_closure_void) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_run_command_closure_3(p1: in_place_t, f: *mut RunCommandClosure_3) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_run_command_closure_void_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl function_ref::FunctionRef<unsafe fn(usize, string_view, Span<string>)> {
    #[inline]
    pub unsafe fn new_in_place_t_fn(p1: in_place_t, f: *const AnyInvocable_2) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_fn) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl function_ref::FunctionRef<unsafe fn(usize, string_view, *const Cord)> {
    #[inline]
    pub unsafe fn new_in_place_t_set_message_closure(p1: in_place_t, f: *mut SetMessageClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_set_message_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl function_ref::FunctionRef<unsafe fn(usize, string_view, usize, *mut FuzzTestFuzzerImplInput)> {
    #[inline]
    pub unsafe fn new_in_place_t_try_read_corpus_from_files_closure(
        p1: in_place_t,
        f: *mut TryReadCorpusFromFilesClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_try_read_corpus_from_files_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_populate_from_seeds_closure(p1: in_place_t, f: *mut PopulateFromSeedsClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_populate_from_seeds_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_read_reproducer_to_minimize_closure(
        p1: in_place_t,
        f: *mut ReadReproducerToMinimizeClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_read_reproducer_to_minimize_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_minimize_corpus_if_in_minimization_mode_closure(
        p1: in_place_t,
        f: *mut MinimizeCorpusIfInMinimizationModeClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_minimize_corpus_if_in_minimization_mode_closure),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_member(
        p1: in_place_t,
        f: *mut __bind_front_t<*mut FuzzTestFuzzerImpl, TupleMemberPtr<*mut FuzzTestFuzzerImpl>>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_member) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn call_string_view_fuzz_test_fuzzer_impl_input(
        self,
        args: string_view,
        args_2: optional<i32>,
        args_3: *mut FuzzTestFuzzerImplInput,
    ) {
        rt::known(self.invoker)(rt::same_bytes(self.ptr), args, rt::same_bytes(args_2), args_3);
    }
}

impl function_ref::FunctionRef<unsafe fn(usize, *mut rt::c_void, usize)> {
    #[inline]
    pub unsafe fn new_in_place_t_invoke_mock_closure(p1: in_place_t, f: *mut FuzzingBitGenInvokeMockClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_invoke_mock_closure_void) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl function_ref::FunctionRef<unsafe fn(usize, u32, u32) -> Float32> {
    /// Overload for function pointers. This eliminates a level of indirection that
    /// would happen if the above overload was used (it lets us store the pointer
    /// instead of a pointer to a pointer).
    ///
    /// This overload is also used for references to functions, since references to
    /// functions can decay to function pointers implicitly.
    #[inline]
    pub unsafe fn from_fn(f: Option<unsafe fn(u32, u32) -> Float32>) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_function_plain) };
        *this.ptr.fun() = rt::c_callback(rt::bit_cast::<_, Option<unsafe fn()>>(f));
        this
    }

    #[inline]
    pub unsafe fn call_float32(self, args: Float32, args_2: Float32) -> Float32 {
        rt::known(self.invoker)(rt::same_bytes(self.ptr), rt::same_bytes(args), rt::same_bytes(args_2))
    }
}

/// Allow const qualified function signatures. Since FunctionRef requires
/// constness anyway we can just make this a no-op.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionRef {
    pub base: function_ref::FunctionRef<unsafe fn(usize, string_view, Span<string>)>,
}

impl FunctionRef {
    #[inline]
    pub unsafe fn new(f: *const AnyInvocable_2) -> Self {
        Self {
            base: function_ref::FunctionRef::<unsafe fn(usize, string_view, Span<string>)>::new_in_place_t_fn(
                rt::zeroed!(in_place_t),
                f,
            ),
        }
    }
}
