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
use crate::lib::absl::functional::any_invocable::AnyInvocable;
use crate::lib::absl::functional::function_ref::{
    FunctionRef_12, FunctionRef_13, FunctionRef_15, FunctionRef_16, FunctionRef_17, FunctionRef_18, FunctionRef_2,
    FunctionRef_21, FunctionRef_4, FunctionRef_5,
};
use crate::lib::absl::functional::internal::any_invocable::{CoreImplStringView, Impl_2};
use crate::lib::absl::functional::internal::function_ref::VoidPtr;
use crate::lib::absl::strings::str_format::FormatRawSink;
use crate::lib::functional::__bind_front_t;
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::in_place_t;
use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::copies::lib::absl::functional::internal::function_ref::{
    invoke_function_plain, invoke_object_plain_fast_type_id_type, invoke_object_plain_fn,
    invoke_object_plain_for_each_input_closure, invoke_object_plain_hash_eq_hash, invoke_object_plain_hash_eq_hash_2,
    invoke_object_plain_i32, invoke_object_plain_invoke_mock_closure_fast_type_id_type,
    invoke_object_plain_invoke_mock_closure_void, invoke_object_plain_list_registered_tests_closure,
    invoke_object_plain_member, invoke_object_plain_minimize_corpus_if_in_minimization_mode_closure,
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
    invoke_object_plain_try_read_corpus_from_files_closure, invoke_object_plain_u16_hash_hash_key_ref,
    invoke_object_plain_u16_vector_dictionary_entry_hash_hash_key_ref, invoke_object_plain_u32,
    invoke_object_plain_u8_hash_hash_key_ref, invoke_object_plain_u8_hash_hash_key_ref_2,
    invoke_object_plain_u8_vector_dictionary_entry_hash_hash_key_ref,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKeyDFAStateHashEqHash, HashKeyDFAStateStateHash, HashKeyFastTypeIdType, HashKeyI32U32,
    HashKeyI32VectorDictionaryEntry, HashKeyI8, HashKeyPrefilter, HashKeyRegexp, HashKeySnapshotScopeId,
    HashKeyStringDictionaryEntry, HashKeyU16, HashKeyU16VectorDictionaryEntry, HashKeyU8,
    HashKeyU8VectorDictionaryEntry,
};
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
    pub unsafe fn call_string_view(
        ret: *mut Status,
        this: Self,
        args: basic_string_view<i8, CharTraitsI8>,
        args_2: optional<i32>,
        args_3: *mut basic_string<i8>,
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

impl FunctionRef_4 {
    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_12(p1: in_place_t, f: *mut HashKeyDFAStateHashEqHash) -> Self {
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
    pub unsafe fn new_in_place_t_i32_vector_dictionary_entry_hash_hash_key(
        p1: in_place_t,
        f: *mut HashKeyI32VectorDictionaryEntry,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_i32) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_u8_vector_dictionary_entry_hash_hash_key(
        p1: in_place_t,
        f: *mut HashKeyU8VectorDictionaryEntry,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_u8_vector_dictionary_entry_hash_hash_key_ref),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_u16_vector_dictionary_entry_hash_hash_key(
        p1: in_place_t,
        f: *mut HashKeyU16VectorDictionaryEntry,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_u16_vector_dictionary_entry_hash_hash_key_ref),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_u8_hash_hash_key(p1: in_place_t, f: *mut HashKeyI8) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_u8_hash_hash_key_ref) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_u8_hash_hash_key_2(p1: in_place_t, f: *mut HashKeyU8) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_u8_hash_hash_key_ref_2) };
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
    pub unsafe fn new_in_place_t_u16_hash_hash_key(p1: in_place_t, f: *mut HashKeyU16) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_u16_hash_hash_key_ref) };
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
    pub unsafe fn new_in_place_t_state_hash(p1: in_place_t, f: *mut HashKeyDFAStateStateHash) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_state_hash) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_prefilter_hash(p1: in_place_t, f: *mut HashKeyPrefilter) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_prefilter_hash) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl FunctionRef_12 {
    #[inline]
    pub unsafe fn new_in_place_t_invoke_mock_closure_ref(
        p1: in_place_t,
        f: *mut FuzzingBitGenInvokeMockClosure,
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

impl FunctionRef_13 {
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
        f: *mut AggregatePrinterPrintCorpusValueClosureYes,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_4) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_8(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureSimd128DomainSimd128Domain,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_21) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_15(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureI32SetTuple,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_30) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_4(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureSimd128Array,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_20) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_7(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureI32VectorTuple,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_17) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_19(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureI32InRangeImplSimd128,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_23) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_28(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplFieldTypeAggregateOfImpl,
            AggregateOfImplConstructorOfClosure,
        >,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_3) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_5(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureSimd128DomainSimd128Array,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_12) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_29(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
            SequenceContainerOfImplFieldType,
        >,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_15) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_20(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureSimd128DomainFuzzBinopOp,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_29) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_24(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplWasmOpcode,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_6) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_10(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureU8VectorSequenceContainerOfImplI32,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_14) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_21(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureU8VectorDomain,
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
            AggregateOfImplSourceModuleSpec,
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
        f: *mut AggregatePrinterPrintCorpusValueClosureStringPair,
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
        f: *mut AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_26) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_25(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplSimd128,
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
        f: *mut AggregatePrinterPrintCorpusValueClosureNo_3,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_5) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_12(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureU8VectorSequenceContainerOfImplBool,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_11(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureU8InRangeImpl,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_32) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_9(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureStringTuple,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_9) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_26(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureFunctionType,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_28) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_2(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureI32ArbitraryImpl,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_27) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_3(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosure_2<
            AggregateOfImplStringArbitraryImplStringTuple,
            ArbitraryImplString,
        >,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_31) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_31(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureRecursionGroup,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_7) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_27(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureFieldType,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_13) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_print_corpus_value_closure_16(
        p1: in_place_t,
        f: *mut AggregatePrinterPrintCorpusValueClosureWasmOpcodeTuple,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_print_corpus_value_closure_11) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn call_format_raw_sink(
        self,
        args: FormatRawSink,
        args_2: usize,
        args_3: basic_string_view<i8, CharTraitsI8>,
    ) {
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

impl FunctionRef_15 {
    #[inline]
    pub unsafe fn new_in_place_t_run_command_closure(p1: in_place_t, f: *mut RunCommandClosure_2) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_run_command_closure_void) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_run_command_closure_2(p1: in_place_t, f: *mut RunCommandClosure_3) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_run_command_closure_void_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl FunctionRef_16 {
    #[inline]
    pub unsafe fn new_in_place_t_fn(p1: in_place_t, f: *const AnyInvocable<Impl_2<CoreImplStringView>>) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_fn) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl FunctionRef_17 {
    #[inline]
    pub unsafe fn new_in_place_t_set_message_closure(p1: in_place_t, f: *mut SetMessageClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_set_message_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl FunctionRef_18 {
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
    pub unsafe fn new_in_place_t_member(p1: in_place_t, f: *mut __bind_front_t<*mut FuzzTestFuzzerImpl>) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_member) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn call_string_view(
        self,
        args: basic_string_view<i8, CharTraitsI8>,
        args_2: optional<i32>,
        args_3: *mut FuzzTestFuzzerImplInput,
    ) {
        rt::known(self.invoker)(rt::same_bytes(self.ptr), args, rt::same_bytes(args_2), args_3);
    }
}

impl FunctionRef_21 {
    #[inline]
    pub unsafe fn new_in_place_t_invoke_mock_closure(p1: in_place_t, f: *mut FuzzingBitGenInvokeMockClosure_2) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_invoke_mock_closure_void) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl FunctionRef_5 {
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
    pub base: FunctionRef_16,
}

impl FunctionRef {
    #[inline]
    pub unsafe fn new(f: *const AnyInvocable<Impl_2<CoreImplStringView>>) -> Self {
        Self { base: FunctionRef_16::new_in_place_t_fn(rt::zeroed!(in_place_t), f) }
    }
}
