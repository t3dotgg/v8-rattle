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

use crate::lib::__functional::bind_front::__bind_front_t;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::{
    FunctionRef, absl_FunctionRef_fn_1218e, absl_FunctionRef_fn_280ac, absl_FunctionRef_fn_690f6,
    absl_FunctionRef_fn_99a9d, absl_FunctionRef_fn_deeb6, absl_FunctionRef_fn_e1379, absl_FunctionRef_fn_efbbf,
    absl_FunctionRef_fn_f1771, absl_FunctionRef_fn_f86fb,
};
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{CoreImpl_0_void_ce91, Impl};
use crate::lib::third_party::abseil_cpp::absl::functional::internal::function_ref::VoidPtr;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::functional::internal::function_ref::{
    InvokeFunction_fn_Float32_Float32_Float32_plain, InvokeObject_18d0_plain, InvokeObject_295a_plain,
    InvokeObject_2ddf_plain, InvokeObject_45d4_plain, InvokeObject_57df_plain, InvokeObject_5ec2_plain,
    InvokeObject_6ca5_plain, InvokeObject_85a9_plain, InvokeObject_988f_plain, InvokeObject_9fb6_plain,
    InvokeObject_Lambda_ref_8908_plain, InvokeObject_Lambda_ref_bool_plain, InvokeObject_Lambda_ref_void_003a_plain,
    InvokeObject_Lambda_ref_void_02d8_plain, InvokeObject_Lambda_ref_void_0500_plain,
    InvokeObject_Lambda_ref_void_117f_plain, InvokeObject_Lambda_ref_void_11f6_plain,
    InvokeObject_Lambda_ref_void_1256_plain, InvokeObject_Lambda_ref_void_1583_plain,
    InvokeObject_Lambda_ref_void_1d12_plain, InvokeObject_Lambda_ref_void_1d96_plain,
    InvokeObject_Lambda_ref_void_2648_plain, InvokeObject_Lambda_ref_void_2d56_plain,
    InvokeObject_Lambda_ref_void_3699_plain, InvokeObject_Lambda_ref_void_585d_plain,
    InvokeObject_Lambda_ref_void_610f_plain, InvokeObject_Lambda_ref_void_620e_plain,
    InvokeObject_Lambda_ref_void_62f3_plain, InvokeObject_Lambda_ref_void_6cb4_plain,
    InvokeObject_Lambda_ref_void_7060_plain, InvokeObject_Lambda_ref_void_747d_plain,
    InvokeObject_Lambda_ref_void_84d5_plain, InvokeObject_Lambda_ref_void_8712_plain,
    InvokeObject_Lambda_ref_void_9f0f_plain, InvokeObject_Lambda_ref_void_9f6c_plain,
    InvokeObject_Lambda_ref_void_a083_plain, InvokeObject_Lambda_ref_void_a610_plain,
    InvokeObject_Lambda_ref_void_a96d_plain, InvokeObject_Lambda_ref_void_ae62_plain,
    InvokeObject_Lambda_ref_void_ae6c_plain, InvokeObject_Lambda_ref_void_b83d_plain,
    InvokeObject_Lambda_ref_void_b9c0_plain, InvokeObject_Lambda_ref_void_c602_plain,
    InvokeObject_Lambda_ref_void_c9c7_plain, InvokeObject_Lambda_ref_void_de0b_plain,
    InvokeObject_Lambda_ref_void_df94_plain, InvokeObject_Lambda_ref_void_dfaa_plain,
    InvokeObject_Lambda_ref_void_e0a8_plain, InvokeObject_Lambda_ref_void_f63a_plain,
    InvokeObject_Lambda_ref_void_f793_plain, InvokeObject_Lambda_ref_void_fa6a_plain,
    InvokeObject_Lambda_ref_void_fe10_plain, InvokeObject_Lambda_ref_void_void_ptr_usize_plain,
    InvokeObject_a908_plain, InvokeObject_ada5_plain, InvokeObject_b30a_plain, InvokeObject_b572_plain,
    InvokeObject_be81_plain, InvokeObject_e66b_plain,
    functional_internal_InvokeObject_Lambda_ref_void_FuzzTest_ref_plain_VoidPtr_FuzzTest_ref_73_023a1,
    functional_internal_InvokeObject_Lambda_ref_void_FuzzTest_ref_plain_VoidPtr_FuzzTest_ref_73_200d9,
    functional_internal_InvokeObject_Lambda_ref_void_FuzzTest_ref_plain_VoidPtr_FuzzTest_ref_73_69348,
    functional_internal_InvokeObject_Lambda_ref_void_string_view_plain_VoidPtr_string_view_73_3d231,
    functional_internal_InvokeObject_Lambda_ref_void_string_view_plain_VoidPtr_string_view_73_e25f5,
};
use crate::test_::unittests::copies::lib::tuple::__tuple_impl_4bba;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey_20ff, HashKey_7208, HashKey_864a, HashKey_Hash_Regexp_ptr_1_0, HashKey_Hash_State_ptr_1_0,
    HashKey_Hash_u16_u16_1_0, HashKey_Hash_u32_i32_1_0, HashKey_Hash_u8_i8_1_0, HashKey_Hash_u8_u8_1_0,
    HashKey_PrefilterHash_Prefilter_ptr_0_8, HashKey_StateHash_State_ptr_0_8, HashKey_d8e6, HashKey_e643, HashKey_ef0b,
};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::fuzzing_bit_gen::{
    FuzzingBitGen_InvokeMock_Lambda_154, FuzzingBitGen_InvokeMock_Lambda_call_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::{ListRegisteredTests_Lambda, RunSpecifiedFuzzTest_Lambda};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_0512, AggregateOfImpl_ArrayType_1_e6c3, AggregateOfImpl_FieldType_1_661c,
    AggregateOfImpl_ModuleGraphSpec_b23a, AggregateOfImpl_Module_1_7774, AggregateOfImpl_StructType_1_323a,
    AggregateOfImpl_c116, AggregateOfImpl_tuple_string_0_4be0, AggregateOfImpl_tuple_string_0_cf4a,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl_string;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    SequenceContainerOfImpl_6df2, SequenceContainerOfImpl_vector_FieldType_ad7d,
    SequenceContainerOfImpl_vector_Module_Domain_Module,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::MapImpl_fn_Domain_Value;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::RegisterFuzzTestsAsGoogleTests_Lambda;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTest, FuzzTestFuzzerImpl, FuzzTestFuzzerImpl_ForEachInput_Lambda, FuzzTestFuzzerImpl_Input,
    FuzzTestFuzzerImpl_MinimizeCorpusIfInMinimizationMode_Lambda, FuzzTestFuzzerImpl_PopulateFromSeeds_Lambda,
    FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda, FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda,
    Runtime_PrintReport_Lambda_327, Runtime_PrintReport_Lambda_345,
};
use crate::third_party::fuzztest::src::fuzztest::internal::status::SetMessage_Lambda;
use crate::third_party::fuzztest::src::fuzztest::internal::subprocess::{
    RunCommand_Lambda_351, RunCommand_Lambda_352, RunCommand_Lambda_353,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinter_0c9f_PrintCorpusValue_Lambda, AggregatePrinter_0f92_PrintCorpusValue_Lambda,
    AggregatePrinter_14a4_PrintCorpusValue_Lambda, AggregatePrinter_166f_PrintCorpusValue_Lambda,
    AggregatePrinter_22ca_PrintCorpusValue_Lambda, AggregatePrinter_2943_PrintCorpusValue_Lambda,
    AggregatePrinter_2f23_PrintCorpusValue_Lambda, AggregatePrinter_2f53_PrintCorpusValue_Lambda,
    AggregatePrinter_3236_PrintCorpusValue_Lambda, AggregatePrinter_4064_PrintCorpusValue_Lambda,
    AggregatePrinter_4957_PrintCorpusValue_Lambda, AggregatePrinter_4fe4_PrintCorpusValue_Lambda,
    AggregatePrinter_59c2_PrintCorpusValue_Lambda, AggregatePrinter_5e45_PrintCorpusValue_Lambda,
    AggregatePrinter_6002_PrintCorpusValue_Lambda, AggregatePrinter_69c2_PrintCorpusValue_Lambda,
    AggregatePrinter_70d8_PrintCorpusValue_Lambda, AggregatePrinter_8164_PrintCorpusValue_Lambda,
    AggregatePrinter_9136_PrintCorpusValue_Lambda, AggregatePrinter_9d32_PrintCorpusValue_Lambda,
    AggregatePrinter_a05a_PrintCorpusValue_Lambda, AggregatePrinter_d1b5_PrintCorpusValue_Lambda,
    AggregatePrinter_d3af_PrintCorpusValue_Lambda, AggregatePrinter_da80_PrintCorpusValue_Lambda,
    AggregatePrinter_fd57_PrintCorpusValue_Lambda, internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1,
};

impl absl_FunctionRef_fn_e1379 {
    /// Internal constructor to supersede the copying constructor
    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_935fc(
        p1: in_place_t,
        f: *mut FuzzTestFuzzerImpl_ForEachInput_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_8908_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    /// Constructs a FunctionRef from any invocable type.
    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_8aabb(f: *mut FuzzTestFuzzerImpl_ForEachInput_Lambda) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_935fc(in_place, f)
    }

    /// Call the underlying object.
    #[inline]
    pub unsafe fn call_string_view_optional_i32_string_const(
        ret: *mut Status,
        this: Self,
        args: basic_string_view<i8, char_traits_i8>,
        args_2: __Cr_optional_15d95<i32>,
        args_3: *mut string,
    ) {
        rt::known(this.invoker_)(ret, rt::same_bytes(this.ptr_), args, rt::same_bytes(args_2), args_3);
    }
}

impl FunctionRef<unsafe fn(usize) -> bool> {
    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_f7677(
        p1: in_place_t,
        f: *mut RunCommand_Lambda_353,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_bool_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_1d076(f: *mut RunCommand_Lambda_353) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_f7677(in_place, f)
    }
}

impl absl_FunctionRef_fn_280ac {
    #[inline]
    pub unsafe fn new_HashKey_Hash_State_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_State_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_295a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Regexp_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Regexp_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2ddf_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_893b(p1: in_place_t, f: *mut HashKey_e643) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_6ca5_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b6db(p1: in_place_t, f: *mut HashKey_864a) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ada5_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_ddbe(p1: in_place_t, f: *mut HashKey_20ff) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9fb6_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_3137(p1: in_place_t, f: *mut HashKey_d8e6) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_988f_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_5020(p1: in_place_t, f: *mut HashKey_7208) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_45d4_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_u8_i8_1_0(p1: in_place_t, f: *mut HashKey_Hash_u8_i8_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a908_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_u8_u8_1_0(p1: in_place_t, f: *mut HashKey_Hash_u8_u8_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b30a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_u32_i32_1_0(p1: in_place_t, f: *mut HashKey_Hash_u32_i32_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_85a9_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_u16_u16_1_0(p1: in_place_t, f: *mut HashKey_Hash_u16_u16_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_18d0_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_5769(p1: in_place_t, f: *mut HashKey_ef0b) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_be81_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_StateHash_State_ptr_0_8(p1: in_place_t, f: *mut HashKey_StateHash_State_ptr_0_8) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_57df_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_22e8(p1: in_place_t, f: *mut HashKey_PrefilterHash_Prefilter_ptr_0_8) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_e66b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_State_ptr_1_0_void(f: *mut HashKey_Hash_State_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_State_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Regexp_ptr_1_0_void(f: *mut HashKey_Hash_Regexp_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Regexp_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_f771(f: *mut HashKey_e643) -> Self { Self::new_893b(in_place, f) }

    #[inline]
    pub unsafe fn new_dd69(f: *mut HashKey_864a) -> Self { Self::new_b6db(in_place, f) }

    #[inline]
    pub unsafe fn new_c985(f: *mut HashKey_20ff) -> Self { Self::new_ddbe(in_place, f) }

    #[inline]
    pub unsafe fn new_e0ae(f: *mut HashKey_d8e6) -> Self { Self::new_3137(in_place, f) }

    #[inline]
    pub unsafe fn new_9679(f: *mut HashKey_7208) -> Self { Self::new_5020(in_place, f) }

    #[inline]
    pub unsafe fn new_HashKey_Hash_u8_i8_1_0_void(f: *mut HashKey_Hash_u8_i8_1_0) -> Self {
        Self::new_HashKey_Hash_u8_i8_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_u8_u8_1_0_void(f: *mut HashKey_Hash_u8_u8_1_0) -> Self {
        Self::new_HashKey_Hash_u8_u8_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_u32_i32_1_0_void(f: *mut HashKey_Hash_u32_i32_1_0) -> Self {
        Self::new_HashKey_Hash_u32_i32_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_u16_u16_1_0_void(f: *mut HashKey_Hash_u16_u16_1_0) -> Self {
        Self::new_HashKey_Hash_u16_u16_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_f616(f: *mut HashKey_ef0b) -> Self { Self::new_5769(in_place, f) }

    #[inline]
    pub unsafe fn new_8029(f: *mut HashKey_StateHash_State_ptr_0_8) -> Self {
        Self::new_HashKey_StateHash_State_ptr_0_8(in_place, f)
    }

    #[inline]
    pub unsafe fn new_aa64(f: *mut HashKey_PrefilterHash_Prefilter_ptr_0_8) -> Self { Self::new_22e8(in_place, f) }
}

impl absl_FunctionRef_fn_f86fb {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a5670(
        p1: in_place_t,
        f: *mut FuzzingBitGen_InvokeMock_Lambda_call_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_8712_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_64c5d(
        f: *mut FuzzingBitGen_InvokeMock_Lambda_call_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a5670(in_place, f)
    }

    #[inline]
    pub unsafe fn call_FastTypeIdType(
        self,
        args: FastTypeIdType,
        args_2: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) {
        rt::known(self.invoker_)(rt::same_bytes(self.ptr_), rt::same_bytes(args), args_2);
    }
}

impl FunctionRef<unsafe fn(usize, FormatRawSink, usize, basic_string_view<i8, char_traits_i8>)> {
    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_70a36(
        p1: in_place_t,
        f: *mut Runtime_PrintReport_Lambda_327,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_62f3_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_03af3(
        p1: in_place_t,
        f: *mut Runtime_PrintReport_Lambda_345,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_9f0f_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_6c49e(
        p1: in_place_t,
        f: *mut AggregatePrinter_8164_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_02d8_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_e4427(
        p1: in_place_t,
        f: *mut AggregatePrinter_da80_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_6cb4_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_6d7b2(
        p1: in_place_t,
        f: *mut AggregatePrinter_4957_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_f63a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_5c923(
        p1: in_place_t,
        f: *mut AggregatePrinter_22ca_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_1583_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_69029(
        p1: in_place_t,
        f: *mut AggregatePrinter_70d8_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_747d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_352e9(
        p1: in_place_t,
        f: *mut AggregatePrinter_4fe4_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_fa6a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_46e70(
        p1: in_place_t,
        f: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
            AggregateOfImpl_ArrayType_1_e6c3,
            AggregateOfImpl_FieldType_1_661c,
        >,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_2d56_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_0c8f1(
        p1: in_place_t,
        f: *mut AggregatePrinter_a05a_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_7060_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_1cb3f(
        p1: in_place_t,
        f: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
            AggregateOfImpl_StructType_1_323a,
            SequenceContainerOfImpl_vector_FieldType_ad7d,
        >,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_2648_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_5769f(
        p1: in_place_t,
        f: *mut AggregatePrinter_9136_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_003a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_4333c(
        p1: in_place_t,
        f: *mut AggregatePrinter_9d32_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_610f_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_f6647(
        p1: in_place_t,
        f: *mut AggregatePrinter_0f92_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_620e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_c8c03(
        p1: in_place_t,
        f: *mut AggregatePrinter_2f23_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_e0a8_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_22f2d(
        p1: in_place_t,
        f: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
            AggregateOfImpl_c116,
            AggregateOfImpl_ModuleGraphSpec_b23a,
        >,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_84d5_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_52667(
        p1: in_place_t,
        f: *mut AggregatePrinter_3236_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_c602_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_4d16f(
        p1: in_place_t,
        f: *mut AggregatePrinter_5e45_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_dfaa_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_14bfe(
        p1: in_place_t,
        f: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
            AggregateOfImpl_0512,
            SequenceContainerOfImpl_vector_Module_Domain_Module,
        >,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_ae6c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_abc4e(
        p1: in_place_t,
        f: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
            AggregateOfImpl_Module_1_7774,
            SequenceContainerOfImpl_6df2,
        >,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_585d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_9cde8(
        p1: in_place_t,
        f: *mut AggregatePrinter_59c2_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_117f_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_33ec5(
        p1: in_place_t,
        f: *mut AggregatePrinter_d1b5_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_11f6_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_58656(
        p1: in_place_t,
        f: *mut AggregatePrinter_4064_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_a083_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_f7176(
        p1: in_place_t,
        f: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
            AggregateOfImpl_tuple_string_0_4be0,
            MapImpl_fn_Domain_Value,
        >,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_0500_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_b61f1(
        p1: in_place_t,
        f: *mut AggregatePrinter_d3af_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_df94_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_c0931(
        p1: in_place_t,
        f: *mut AggregatePrinter_14a4_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_fe10_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_1f190(
        p1: in_place_t,
        f: *mut AggregatePrinter_fd57_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_1d12_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_0adca(
        p1: in_place_t,
        f: *mut AggregatePrinter_69c2_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_b83d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_76d7f(
        p1: in_place_t,
        f: *mut AggregatePrinter_6002_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_c9c7_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_0afc5(
        p1: in_place_t,
        f: *mut AggregatePrinter_166f_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_ae62_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_e8ead(
        p1: in_place_t,
        f: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
            AggregateOfImpl_tuple_string_0_cf4a,
            ArbitraryImpl_string,
        >,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_b9c0_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_0d4ef(
        p1: in_place_t,
        f: *mut AggregatePrinter_2f53_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_a96d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_405bf(
        p1: in_place_t,
        f: *mut AggregatePrinter_2943_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_f793_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_aba58(
        p1: in_place_t,
        f: *mut AggregatePrinter_0c9f_PrintCorpusValue_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_3699_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_1770d(f: *mut Runtime_PrintReport_Lambda_327) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_70a36(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_ef834(f: *mut Runtime_PrintReport_Lambda_345) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_03af3(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_99327(
        f: *mut AggregatePrinter_8164_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_6c49e(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_3b730(
        f: *mut AggregatePrinter_da80_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_e4427(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_b0509(
        f: *mut AggregatePrinter_4957_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_6d7b2(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_33488(
        f: *mut AggregatePrinter_22ca_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_5c923(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_e9af7(
        f: *mut AggregatePrinter_70d8_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_69029(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_cfe5f(
        f: *mut AggregatePrinter_4fe4_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_352e9(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_db03d(
        f: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
            AggregateOfImpl_ArrayType_1_e6c3,
            AggregateOfImpl_FieldType_1_661c,
        >,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_46e70(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_f19d3(
        f: *mut AggregatePrinter_a05a_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_0c8f1(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_c8590(
        f: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
            AggregateOfImpl_StructType_1_323a,
            SequenceContainerOfImpl_vector_FieldType_ad7d,
        >,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_1cb3f(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_1db6a(
        f: *mut AggregatePrinter_9136_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_5769f(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_1877d(
        f: *mut AggregatePrinter_9d32_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_4333c(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_90642(
        f: *mut AggregatePrinter_0f92_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_f6647(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_0ed15(
        f: *mut AggregatePrinter_2f23_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_c8c03(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_592f2(
        f: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
            AggregateOfImpl_c116,
            AggregateOfImpl_ModuleGraphSpec_b23a,
        >,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_22f2d(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_2408a(
        f: *mut AggregatePrinter_3236_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_52667(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_040e3(
        f: *mut AggregatePrinter_5e45_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_4d16f(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_bc599(
        f: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
            AggregateOfImpl_0512,
            SequenceContainerOfImpl_vector_Module_Domain_Module,
        >,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_14bfe(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_75141(
        f: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
            AggregateOfImpl_Module_1_7774,
            SequenceContainerOfImpl_6df2,
        >,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_abc4e(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_4c34b(
        f: *mut AggregatePrinter_59c2_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_9cde8(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_983c3(
        f: *mut AggregatePrinter_d1b5_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_33ec5(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_8ff5b(
        f: *mut AggregatePrinter_4064_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_58656(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_5ef59(
        f: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
            AggregateOfImpl_tuple_string_0_4be0,
            MapImpl_fn_Domain_Value,
        >,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_f7176(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_b69be(
        f: *mut AggregatePrinter_d3af_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_b61f1(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_a812a(
        f: *mut AggregatePrinter_14a4_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_c0931(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_17f35(
        f: *mut AggregatePrinter_fd57_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_1f190(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_e0b3b(
        f: *mut AggregatePrinter_69c2_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_0adca(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_1b2ca(
        f: *mut AggregatePrinter_6002_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_76d7f(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_16750(
        f: *mut AggregatePrinter_166f_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_0afc5(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_0d27e(
        f: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
            AggregateOfImpl_tuple_string_0_cf4a,
            ArbitraryImpl_string,
        >,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_e8ead(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_53acd(
        f: *mut AggregatePrinter_2f53_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_0d4ef(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_e3b11(
        f: *mut AggregatePrinter_2943_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_405bf(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_71184(
        f: *mut AggregatePrinter_0c9f_PrintCorpusValue_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_aba58(in_place, f)
    }

    #[inline]
    pub unsafe fn call_FormatRawSink(
        self,
        args: FormatRawSink,
        args_2: usize,
        args_3: basic_string_view<i8, char_traits_i8>,
    ) {
        rt::known(self.invoker_)(rt::same_bytes(self.ptr_), args, args_2, args_3);
    }
}

impl FunctionRef<unsafe fn(usize, *mut FuzzTest)> {
    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_94308(
        p1: in_place_t,
        f: *mut ListRegisteredTests_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(
                functional_internal_InvokeObject_Lambda_ref_void_FuzzTest_ref_plain_VoidPtr_FuzzTest_ref_73_200d9,
            ),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_5dd63(
        p1: in_place_t,
        f: *mut RunSpecifiedFuzzTest_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(
                functional_internal_InvokeObject_Lambda_ref_void_FuzzTest_ref_plain_VoidPtr_FuzzTest_ref_73_023a1,
            ),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_561b5(
        p1: in_place_t,
        f: *mut RegisterFuzzTestsAsGoogleTests_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(
                functional_internal_InvokeObject_Lambda_ref_void_FuzzTest_ref_plain_VoidPtr_FuzzTest_ref_73_69348,
            ),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_5a65b(f: *mut ListRegisteredTests_Lambda) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_94308(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_fd621(f: *mut RunSpecifiedFuzzTest_Lambda) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_5dd63(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_ff247(f: *mut RegisterFuzzTestsAsGoogleTests_Lambda) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_561b5(in_place, f)
    }
}

impl absl_FunctionRef_fn_f1771 {
    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_8100b(
        p1: in_place_t,
        f: *mut RunCommand_Lambda_351,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(
                functional_internal_InvokeObject_Lambda_ref_void_string_view_plain_VoidPtr_string_view_73_e25f5,
            ),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_fb0c4(
        p1: in_place_t,
        f: *mut RunCommand_Lambda_352,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(
                functional_internal_InvokeObject_Lambda_ref_void_string_view_plain_VoidPtr_string_view_73_3d231,
            ),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_243d6(f: *mut RunCommand_Lambda_351) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_8100b(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_55f48(f: *mut RunCommand_Lambda_352) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_fb0c4(in_place, f)
    }
}

impl absl_FunctionRef_fn_690f6 {
    #[inline]
    pub unsafe fn new_AnyInvocable_fn_ref(p1: in_place_t, f: *const AnyInvocable<Impl<CoreImpl_0_void_ce91>>) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b572_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }
}

impl absl_FunctionRef_fn_99a9d {
    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_5ec63(p1: in_place_t, f: *mut SetMessage_Lambda) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_9f6c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_80b72(f: *mut SetMessage_Lambda) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_5ec63(in_place, f)
    }
}

impl absl_FunctionRef_fn_1218e {
    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_01ea2(
        p1: in_place_t,
        f: *mut FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_de0b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_34542(
        p1: in_place_t,
        f: *mut FuzzTestFuzzerImpl_PopulateFromSeeds_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_1256_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_515a9(
        p1: in_place_t,
        f: *mut FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_a610_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_f7d74(
        p1: in_place_t,
        f: *mut FuzzTestFuzzerImpl_MinimizeCorpusIfInMinimizationMode_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_1d96_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9781(p1: in_place_t, f: *mut __bind_front_t<*mut FuzzTestFuzzerImpl, __tuple_impl_4bba>) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_5ec2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_8be88(
        f: *mut FuzzTestFuzzerImpl_TryReadCorpusFromFiles_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_01ea2(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_c8c81(
        f: *mut FuzzTestFuzzerImpl_PopulateFromSeeds_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_34542(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_fc783(
        f: *mut FuzzTestFuzzerImpl_ReadReproducerToMinimize_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_515a9(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_973d1(
        f: *mut FuzzTestFuzzerImpl_MinimizeCorpusIfInMinimizationMode_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_f7d74(in_place, f)
    }

    #[inline]
    pub unsafe fn new_50a3(f: *mut __bind_front_t<*mut FuzzTestFuzzerImpl, __tuple_impl_4bba>) -> Self {
        Self::new_9781(in_place, f)
    }

    #[inline]
    pub unsafe fn call_string_view_optional_i32_Input_const(
        self,
        args: basic_string_view<i8, char_traits_i8>,
        args_2: __Cr_optional_15d95<i32>,
        args_3: *mut FuzzTestFuzzerImpl_Input,
    ) {
        rt::known(self.invoker_)(rt::same_bytes(self.ptr_), args, rt::same_bytes(args_2), args_3);
    }
}

impl absl_FunctionRef_fn_deeb6 {
    #[inline]
    pub unsafe fn absl_new_Lambda_in_place_t_Lambda_ref_99_8093a(
        p1: in_place_t,
        f: *mut FuzzingBitGen_InvokeMock_Lambda_154,
    ) -> Self {
        let mut this =
            Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_void_ptr_usize_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_111_fe698(f: *mut FuzzingBitGen_InvokeMock_Lambda_154) -> Self {
        Self::absl_new_Lambda_in_place_t_Lambda_ref_99_8093a(in_place, f)
    }
}

impl absl_FunctionRef_fn_efbbf {
    /// Overload for function pointers. This eliminates a level of indirection that
    /// would happen if the above overload was used (it lets us store the pointer
    /// instead of a pointer to a pointer).
    ///
    /// This overload is also used for references to functions, since references to
    /// functions can decay to function pointers implicitly.
    #[inline]
    pub unsafe fn new_fn_void_0(f: Option<unsafe fn(u32, u32) -> Float32>) -> Self {
        let mut this =
            Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeFunction_fn_Float32_Float32_Float32_plain) };
        *this.ptr_.fun() = rt::c_callback(rt::bit_cast::<_, Option<unsafe fn()>>(f));
        this
    }

    #[inline]
    pub unsafe fn call_Float32(self, args: Float32, args_2: Float32) -> Float32 {
        rt::known(self.invoker_)(rt::same_bytes(self.ptr_), rt::same_bytes(args), rt::same_bytes(args_2))
    }
}

/// Allow const qualified function signatures. Since FunctionRef requires
/// constness anyway we can just make this a no-op.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionRef_fn {
    pub base: absl_FunctionRef_fn_690f6,
}

impl FunctionRef_fn {
    #[inline]
    pub unsafe fn new_AnyInvocable_fn_void(f: *const AnyInvocable<Impl<CoreImpl_0_void_ce91>>) -> Self {
        Self { base: absl_FunctionRef_fn_690f6::new_AnyInvocable_fn_ref(rt::zeroed!(in_place_t), f) }
    }
}
