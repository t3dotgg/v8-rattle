// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::imports::{Json_ctor_Value_ref_e9d08, ctor_i8_ptr_i32_i8_ptr};
use crate::lib::__algorithm::find::{__Cr_find_T_T_T_232_6855b, __Cr_find_T_T_T_232_cd1c3, find_bool_ref};
use crate::lib::__bit_reference::{op_eq, op_sub};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_sub_T_T_218_d2053};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    __Cr_vector_Value_e452e, vector_BigO, vector_FuzzExtMulPairwiseTree, vector_JsType, vector_Nullability,
    vector_SharedFlag, vector_ValueType, vector_i32, vector_i8, vector_u16, vector_vector_u16, vector_vector_u8,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::json::value::Value;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::Uniform_usize_BitGenRef_ref;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_const_i8_ptr_i8;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::__algorithm::find::find___wrap_iter_const_i32_ptr_i32;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
use crate::third_party::abseil_cpp::absl::status::status::{InvalidArgumentError, OkStatus, Status};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_0517, DomainBase_13ac, DomainBase_25d2, DomainBase_317a, DomainBase_345e, DomainBase_34b5,
    DomainBase_51e0, DomainBase_529d, DomainBase_603d, DomainBase_6bb3, DomainBase_86e0, DomainBase_89a5,
    DomainBase_8c46, DomainBase_9756, DomainBase_ElementOfImpl_i8_7875, DomainBase_a74b, DomainBase_d061,
    DomainBase_ed6c, DomainBase_f526, DomainBase_f5fa,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType, ElementOfImpl_SharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    IntegralPrinter, StringPrinter, internal_AutodetectTypePrinter_658_46841, internal_AutodetectTypePrinter_658_ad147,
};

impl rt::Destroy for ElementOfImpl<Value, __Cr_vector_Value_e452e> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<Value, __Cr_vector_Value_e452e>) {
        ElementOfImpl::<Value, __Cr_vector_Value_e452e>::internal_dtor_33eda(this)
    }
}

impl ElementOfImpl<Value, __Cr_vector_Value_e452e> {
    #[inline]
    pub unsafe fn new_ElementOfImpl_Value_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_d061::domain_implementor_new_T_b91c1(p1 as *mut DomainBase_d061),
            values_: __Cr_vector_Value_e452e::__Cr_new_T_8c437(&raw mut (*p1).values_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_Value_ref(this: *mut Self, p1: *const Self) {
        DomainBase_d061::ctor_DomainBase_d061_ref(this as *mut DomainBase_d061, p1 as *const DomainBase_d061);
        __Cr_vector_Value_e452e::ctor_vector_Value_ref(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn internal_dtor_33eda(this: *mut Self) {
        __Cr_vector_Value_e452e::__Cr_dtor_7b13c(&raw mut (*this).values_);
        DomainBase_d061::domain_implementor_dtor_7f76b(this as *mut DomainBase_d061);
    }

    #[inline]
    pub unsafe fn ctor_vector_Value(this: *mut Self, values: *mut __Cr_vector_Value_e452e) {
        *(this as *mut DomainBase_d061) = DomainBase_d061::domain_implementor_new_7259a();
        (*this).values_ = __Cr_vector_Value_e452e::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if __Cr_vector_Value_e452e::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_e3ccf(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_d061::domain_implementor_MaybeGetRandomSeed_BitGenRef_7e7ab(this as *mut DomainBase_d061, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, __Cr_vector_Value_e452e::size(&raw const (*this).values_))
    }

    #[inline]
    pub unsafe fn internal_GetValue_ElementOfImplCorpusType_const_8e0af(
        ret: *mut Value,
        this: *const Self,
        value: ElementOfImplCorpusType,
    ) {
        Json_ctor_Value_ref_e9d08(ret, __Cr_vector_Value_e452e::op_index_const(&raw const (*this).values_, value));
    }
}

impl rt::Destroy for ElementOfImpl<bool, vector_bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<bool, vector_bool>) {
        ElementOfImpl::<bool, vector_bool>::internal_dtor_d78d7(this)
    }
}

impl ElementOfImpl<bool, vector_bool> {
    #[inline]
    pub unsafe fn new_ElementOfImpl_bool_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_a74b::domain_implementor_new_T_7ef37(p1 as *mut DomainBase_a74b),
            values_: vector_bool::new_vector_bool_ref(&raw mut (*p1).values_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_bool_ref(this: *mut Self, p1: *const Self) {
        DomainBase_a74b::ctor_DomainBase_a74b_ref(this as *mut DomainBase_a74b, p1 as *const DomainBase_a74b);
        vector_bool::ctor_vector_bool_ref(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn internal_dtor_d78d7(this: *mut Self) {
        vector_bool::dtor(&raw mut (*this).values_);
        DomainBase_a74b::domain_implementor_dtor_cacaf(this as *mut DomainBase_a74b);
    }

    #[inline]
    pub unsafe fn ctor_vector_bool(this: *mut Self, values: *mut vector_bool) {
        *(this as *mut DomainBase_a74b) = DomainBase_a74b::domain_implementor_new_3fe2c();
        (*this).values_ = vector_bool::new_vector_bool_ref(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_bool::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_3c5f2(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_a74b::domain_implementor_MaybeGetRandomSeed_BitGenRef_5f5f3(this as *mut DomainBase_a74b, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_bool::size(&raw const (*this).values_))
    }

    #[inline]
    pub unsafe fn internal_Mutate_ElementOfImplCorpusType_ref_BitGenRef_MutationM_2bff6(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_bool::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_bool::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_bool::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_bool::size(&raw const (*this).values_));
        }
        *val = index;
    }

    #[inline]
    pub unsafe fn internal_GetValue_ElementOfImplCorpusType_const_9a0a5(
        this: *const Self,
        value: ElementOfImplCorpusType,
    ) -> bool {
        vector_bool::op_index_const(&raw const (*this).values_, value)
    }

    #[inline]
    pub unsafe fn FromValue_bool_ref(this: *const Self, v: bool) -> __Cr_optional_15d95<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_bool_ref::<vector_bool>(
            vector_bool::begin_const(&raw const (*this).values_),
            vector_bool::end_const(&raw const (*this).values_),
            v,
        );
        if op_eq::<vector_bool>(it, vector_bool::end_const(&raw const (*this).values_)) {
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
        } else {
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(op_sub::<vector_bool>(
                it,
                vector_bool::begin_const(&raw const (*this).values_),
            ) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_43ff6(
        ret: *mut Status,
        this: *const Self,
        corpus_value: ElementOfImplCorpusType,
    ) {
        if corpus_value < vector_bool::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid ElementOf() value".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl rt::Destroy for ElementOfImpl<i8, vector_i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<i8, vector_i8>) {
        ElementOfImpl::<i8, vector_i8>::internal_dtor_96ed9(this)
    }
}

impl ElementOfImpl<i8, vector_i8> {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_ElementOfImpl_i8_7875::domain_implementor_new_T_0aead(
                p1 as *mut DomainBase_ElementOfImpl_i8_7875,
            ),
            values_: vector_i8::__Cr_new_T_8c437(&raw mut (*p1).values_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_i8_ref(this: *mut Self, p1: *const Self) {
        DomainBase_ElementOfImpl_i8_7875::domain_implementor_ctor_T_2fe49(
            this as *mut DomainBase_ElementOfImpl_i8_7875,
            p1 as *const DomainBase_ElementOfImpl_i8_7875,
        );
        vector_i8::__Cr_ctor_T_b7b0f(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn internal_dtor_96ed9(this: *mut Self) {
        vector_i8::__Cr_dtor_6810b(&raw mut (*this).values_);
        DomainBase_ElementOfImpl_i8_7875::domain_implementor_dtor_82bd1(this as *mut DomainBase_ElementOfImpl_i8_7875);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_i8) {
        *(this as *mut DomainBase_ElementOfImpl_i8_7875) =
            DomainBase_ElementOfImpl_i8_7875::domain_implementor_new_09dbc();
        (*this).values_ = vector_i8::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_i8::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_76fee(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_ElementOfImpl_i8_7875::domain_implementor_MaybeGetRandomSeed_BitGenRef_aecb7(
            this as *mut DomainBase_ElementOfImpl_i8_7875,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_i8::size(&raw const (*this).values_))
    }

    #[inline]
    pub unsafe fn FromValue_i8_ref(this: *const Self, v: i8) -> __Cr_optional_15d95<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find___wrap_iter_const_i8_ptr_i8(
            vector_i8::begin_const(&raw const (*this).values_),
            vector_i8::end_const(&raw const (*this).values_),
            v,
        );
        if __Cr_op_eq_T_T_1f82b::<i8>(it, vector_i8::end_const(&raw const (*this).values_)) {
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
        } else {
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(__Cr_op_sub_T_T_218_d2053::<i8>(
                it,
                vector_i8::begin_const(&raw const (*this).values_),
            ) as ElementOfImplCorpusType)
        }
    }
}

impl rt::Destroy for ElementOfImpl<i32, vector_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<i32, vector_i32>) {
        ElementOfImpl::<i32, vector_i32>::internal_dtor_1602c(this)
    }
}

impl ElementOfImpl<i32, vector_i32> {
    #[inline]
    pub unsafe fn new_ElementOfImpl_i32_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_529d::domain_implementor_new_T_4401b(p1 as *mut DomainBase_529d),
            values_: vector_i32::__Cr_new_T_8c437(&raw mut (*p1).values_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_i32_ref(this: *mut Self, p1: *const Self) {
        DomainBase_529d::domain_implementor_ctor_T_90171(this as *mut DomainBase_529d, p1 as *const DomainBase_529d);
        vector_i32::__Cr_ctor_T_b7b0f(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn internal_dtor_1602c(this: *mut Self) {
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).values_);
        DomainBase_529d::domain_implementor_dtor_d1367(this as *mut DomainBase_529d);
    }

    #[inline]
    pub unsafe fn ctor_vector_i32(this: *mut Self, values: *mut vector_i32) {
        *(this as *mut DomainBase_529d) = DomainBase_529d::domain_implementor_new_ff489();
        (*this).values_ = vector_i32::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_i32::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_9e4e4(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_529d::domain_implementor_MaybeGetRandomSeed_BitGenRef_1e476(this as *mut DomainBase_529d, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_i32::size(&raw const (*this).values_))
    }

    #[inline]
    pub unsafe fn FromValue_i32_ref(this: *const Self, v: i32) -> __Cr_optional_15d95<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find___wrap_iter_const_i32_ptr_i32(
            vector_i32::begin_const(&raw const (*this).values_),
            vector_i32::end_const(&raw const (*this).values_),
            v,
        );
        if __Cr_op_eq_T_T_1f82b::<i32>(it, vector_i32::end_const(&raw const (*this).values_)) {
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
        } else {
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(__Cr_op_sub_T_T_218_d2053::<i32>(
                it,
                vector_i32::begin_const(&raw const (*this).values_),
            ) as ElementOfImplCorpusType)
        }
    }
}

impl rt::Destroy for ElementOfImpl<vector_JsType, vector_vector_u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<vector_JsType, vector_vector_u8>) {
        ElementOfImpl::<vector_JsType, vector_vector_u8>::internal_dtor_9ff57(this)
    }
}

impl ElementOfImpl<vector_JsType, vector_vector_u8> {
    #[inline]
    pub unsafe fn new_ElementOfImpl_vector_u8_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_f526::domain_implementor_new_T_23971(p1 as *mut DomainBase_f526),
            values_: vector_vector_u8::__Cr_new_T_8c437(&raw mut (*p1).values_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_vector_u8_ref(this: *mut Self, p1: *const Self) {
        DomainBase_f526::ctor_DomainBase_f526_ref(this as *mut DomainBase_f526, p1 as *const DomainBase_f526);
        vector_vector_u8::__Cr_ctor_T_1e377(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn internal_dtor_9ff57(this: *mut Self) {
        vector_vector_u8::__Cr_dtor_ac359(&raw mut (*this).values_);
        DomainBase_f526::domain_implementor_dtor_d82a6(this as *mut DomainBase_f526);
    }

    #[inline]
    pub unsafe fn ctor_vector_vector_u8(this: *mut Self, values: *mut vector_vector_u8) {
        *(this as *mut DomainBase_f526) = DomainBase_f526::domain_implementor_new_baf8d();
        (*this).values_ = vector_vector_u8::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_vector_u8::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_d2264(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_f526::domain_implementor_MaybeGetRandomSeed_BitGenRef_ae414(this as *mut DomainBase_f526, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_vector_u8::size(&raw const (*this).values_))
    }

    #[inline]
    pub unsafe fn internal_GetPrinter_const_b2067(this: *const Self) -> StringPrinter {
        internal_AutodetectTypePrinter_658_ad147()
    }
}

impl rt::Destroy for ElementOfImpl<vector_u16, vector_vector_u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<vector_u16, vector_vector_u16>) {
        ElementOfImpl::<vector_u16, vector_vector_u16>::internal_dtor_b1154(this)
    }
}

impl ElementOfImpl<vector_u16, vector_vector_u16> {
    #[inline]
    pub unsafe fn new_ElementOfImpl_vector_u16_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_0517::domain_implementor_new_T_09bd3(p1 as *mut DomainBase_0517),
            values_: vector_vector_u16::__Cr_new_T_8c437(&raw mut (*p1).values_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_vector_u16_ref(this: *mut Self, p1: *const Self) {
        DomainBase_0517::ctor_DomainBase_0517_ref(this as *mut DomainBase_0517, p1 as *const DomainBase_0517);
        vector_vector_u16::__Cr_ctor_T_1e377(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn internal_dtor_b1154(this: *mut Self) {
        vector_vector_u16::__Cr_dtor_ac359(&raw mut (*this).values_);
        DomainBase_0517::domain_implementor_dtor_d6842(this as *mut DomainBase_0517);
    }

    #[inline]
    pub unsafe fn ctor_vector_vector_u16(this: *mut Self, values: *mut vector_vector_u16) {
        *(this as *mut DomainBase_0517) = DomainBase_0517::domain_implementor_new_999de();
        (*this).values_ = vector_vector_u16::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_vector_u16::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_59f67(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_0517::domain_implementor_MaybeGetRandomSeed_BitGenRef_74d46(this as *mut DomainBase_0517, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_vector_u16::size(&raw const (*this).values_))
    }
}

impl rt::Destroy for ElementOfImpl<u32, vector_BigO> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<u32, vector_BigO>) {
        ElementOfImpl::<u32, vector_BigO>::internal_dtor_4334d(this)
    }
}

impl ElementOfImpl<u32, vector_BigO> {
    #[inline]
    pub unsafe fn new_ElementOfImpl_u32_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_603d::domain_implementor_new_T_496c3(p1 as *mut DomainBase_603d),
            values_: vector_BigO::__Cr_new_T_8c437(&raw mut (*p1).values_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_u32_ref(this: *mut Self, p1: *const Self) {
        DomainBase_603d::domain_implementor_ctor_T_f5769(this as *mut DomainBase_603d, p1 as *const DomainBase_603d);
        vector_BigO::__Cr_ctor_T_b7b0f(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn internal_dtor_4334d(this: *mut Self) {
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).values_);
        DomainBase_603d::domain_implementor_dtor_de75d(this as *mut DomainBase_603d);
    }

    #[inline]
    pub unsafe fn ctor_vector_u32(this: *mut Self, values: *mut vector_BigO) {
        *(this as *mut DomainBase_603d) = DomainBase_603d::domain_implementor_new_cd066();
        (*this).values_ = vector_BigO::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_BigO::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_ac8be(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_603d::domain_implementor_MaybeGetRandomSeed_BitGenRef_d718b(this as *mut DomainBase_603d, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_BigO::size(&raw const (*this).values_))
    }

    #[inline]
    pub unsafe fn FromValue_u32_ref(this: *const Self, v: u32) -> __Cr_optional_15d95<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = __Cr_find_T_T_T_232_6855b(
            vector_BigO::begin_const(&raw const (*this).values_),
            vector_BigO::end_const(&raw const (*this).values_),
            v,
        );
        if __Cr_op_eq_T_T_1f82b::<u32>(it, vector_BigO::end_const(&raw const (*this).values_)) {
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
        } else {
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(__Cr_op_sub_T_T_218_d2053::<u32>(
                it,
                vector_BigO::begin_const(&raw const (*this).values_),
            ) as ElementOfImplCorpusType)
        }
    }
}

impl rt::Destroy for ElementOfImpl<DefaultExportKind, vector_JsType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<DefaultExportKind, vector_JsType>) {
        ElementOfImpl::<DefaultExportKind, vector_JsType>::internal_dtor_787ef(this)
    }
}

impl ElementOfImpl<DefaultExportKind, vector_JsType> {
    #[inline]
    pub unsafe fn new_ElementOfImpl_DefaultExportKind_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_51e0::new_DomainBase_51e0_ref(p1 as *mut DomainBase_51e0),
            values_: vector_JsType::__Cr_new_T_8c437(&raw mut (*p1).values_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_DefaultExportKind_ref(this: *mut Self, p1: *const Self) {
        DomainBase_51e0::ctor_DomainBase_51e0_ref(this as *mut DomainBase_51e0, p1 as *const DomainBase_51e0);
        vector_JsType::__Cr_ctor_T_b7b0f(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn internal_dtor_787ef(this: *mut Self) {
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).values_);
        DomainBase_51e0::domain_implementor_dtor_d62df(this as *mut DomainBase_51e0);
    }

    #[inline]
    pub unsafe fn ctor_vector_DefaultExportKind(this: *mut Self, values: *mut vector_JsType) {
        *(this as *mut DomainBase_51e0) = DomainBase_51e0::domain_implementor_new_aeea7();
        (*this).values_ = vector_JsType::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_JsType::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_d6311(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_51e0::domain_implementor_MaybeGetRandomSeed_BitGenRef_95289(this as *mut DomainBase_51e0, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_JsType::size(&raw const (*this).values_))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_DriverActionKind {
    pub base: DomainBase_317a,
    pub values_: vector_JsType,
}

impl rt::Destroy for ElementOfImpl_DriverActionKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_DriverActionKind) { ElementOfImpl_DriverActionKind::dtor(this) }
}

impl ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_317a::new_DomainBase_317a_ref(p1 as *mut DomainBase_317a),
            values_: vector_JsType::__Cr_new_T_8c437(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_DriverActionKind_ref(this: *mut Self, p1: *const Self) {
        DomainBase_317a::ctor_DomainBase_317a_ref(this as *mut DomainBase_317a, p1 as *const DomainBase_317a);
        vector_JsType::__Cr_ctor_T_b7b0f(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).values_);
        DomainBase_317a::domain_implementor_dtor_4c77d(this as *mut DomainBase_317a);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_JsType) {
        *(this as *mut DomainBase_317a) = DomainBase_317a::domain_implementor_new_bb474();
        (*this).values_ = vector_JsType::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_JsType::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_317a::domain_implementor_MaybeGetRandomSeed_BitGenRef_f843e(this as *mut DomainBase_317a, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_JsType::size(&raw const (*this).values_))
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_JsType::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_JsType::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_JsType::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_JsType::size(&raw const (*this).values_));
        }
        *val = index;
    }

    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> DriverActionKind {
        *vector_JsType::op_index_const(&raw const (*this).values_, value)
    }

    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: DriverActionKind) -> __Cr_optional_15d95<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = __Cr_find_T_T_T_232_cd1c3::<DriverActionKind>(
            vector_JsType::begin_const(&raw const (*this).values_),
            vector_JsType::end_const(&raw const (*this).values_),
            v,
        );
        if __Cr_op_eq_T_T_1f82b::<DriverActionKind>(it, vector_JsType::end_const(&raw const (*this).values_)) {
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
        } else {
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(__Cr_op_sub_T_T_218_d2053::<DriverActionKind>(
                it,
                vector_JsType::begin_const(&raw const (*this).values_),
            ) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { internal_AutodetectTypePrinter_658_46841() }

    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> __Cr_optional_15d95<usize> {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::no_adl_FromCorpus_T_186_4cc5f(ret, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_JsType::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid ElementOf() value".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_EdgeKind {
    pub base: DomainBase_25d2,
    pub values_: vector_JsType,
}

impl rt::Destroy for ElementOfImpl_EdgeKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_EdgeKind) { ElementOfImpl_EdgeKind::dtor(this) }
}

impl ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_25d2::new_DomainBase_25d2_ref(p1 as *mut DomainBase_25d2),
            values_: vector_JsType::__Cr_new_T_8c437(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_EdgeKind_ref(this: *mut Self, p1: *const Self) {
        DomainBase_25d2::ctor_DomainBase_25d2_ref(this as *mut DomainBase_25d2, p1 as *const DomainBase_25d2);
        vector_JsType::__Cr_ctor_T_b7b0f(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).values_);
        DomainBase_25d2::domain_implementor_dtor_146d8(this as *mut DomainBase_25d2);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_JsType) {
        *(this as *mut DomainBase_25d2) = DomainBase_25d2::domain_implementor_new_2c34c();
        (*this).values_ = vector_JsType::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_JsType::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_25d2::domain_implementor_MaybeGetRandomSeed_BitGenRef_c2366(this as *mut DomainBase_25d2, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_JsType::size(&raw const (*this).values_))
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_JsType::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_JsType::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_JsType::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_JsType::size(&raw const (*this).values_));
        }
        *val = index;
    }

    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> EdgeKind {
        *vector_JsType::op_index_const(&raw const (*this).values_, value)
    }

    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: EdgeKind) -> __Cr_optional_15d95<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = __Cr_find_T_T_T_232_cd1c3::<EdgeKind>(
            vector_JsType::begin_const(&raw const (*this).values_),
            vector_JsType::end_const(&raw const (*this).values_),
            v,
        );
        if __Cr_op_eq_T_T_1f82b::<EdgeKind>(it, vector_JsType::end_const(&raw const (*this).values_)) {
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
        } else {
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(__Cr_op_sub_T_T_218_d2053::<EdgeKind>(
                it,
                vector_JsType::begin_const(&raw const (*this).values_),
            ) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { internal_AutodetectTypePrinter_658_46841() }

    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> __Cr_optional_15d95<usize> {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::no_adl_FromCorpus_T_186_4cc5f(ret, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_JsType::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid ElementOf() value".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_OpKind {
    pub base: DomainBase_345e,
    pub values_: vector_JsType,
}

impl rt::Destroy for ElementOfImpl_OpKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_OpKind) { ElementOfImpl_OpKind::dtor(this) }
}

impl ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_345e::new_DomainBase_345e_ref(p1 as *mut DomainBase_345e),
            values_: vector_JsType::__Cr_new_T_8c437(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_OpKind_ref(this: *mut Self, p1: *const Self) {
        DomainBase_345e::ctor_DomainBase_345e_ref(this as *mut DomainBase_345e, p1 as *const DomainBase_345e);
        vector_JsType::__Cr_ctor_T_b7b0f(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).values_);
        DomainBase_345e::domain_implementor_dtor_f6141(this as *mut DomainBase_345e);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_JsType) {
        *(this as *mut DomainBase_345e) = DomainBase_345e::domain_implementor_new_026b3();
        (*this).values_ = vector_JsType::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_JsType::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_345e::domain_implementor_MaybeGetRandomSeed_BitGenRef_3db56(this as *mut DomainBase_345e, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_JsType::size(&raw const (*this).values_))
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_JsType::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_JsType::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_JsType::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_JsType::size(&raw const (*this).values_));
        }
        *val = index;
    }

    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> OpKind {
        *vector_JsType::op_index_const(&raw const (*this).values_, value)
    }

    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: OpKind) -> __Cr_optional_15d95<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = __Cr_find_T_T_T_232_cd1c3::<OpKind>(
            vector_JsType::begin_const(&raw const (*this).values_),
            vector_JsType::end_const(&raw const (*this).values_),
            v,
        );
        if __Cr_op_eq_T_T_1f82b::<OpKind>(it, vector_JsType::end_const(&raw const (*this).values_)) {
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
        } else {
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(__Cr_op_sub_T_T_218_d2053::<OpKind>(
                it,
                vector_JsType::begin_const(&raw const (*this).values_),
            ) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { internal_AutodetectTypePrinter_658_46841() }

    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> __Cr_optional_15d95<usize> {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::no_adl_FromCorpus_T_186_4cc5f(ret, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_JsType::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid ElementOf() value".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_SyntheticModuleKind {
    pub base: DomainBase_9756,
    pub values_: vector_JsType,
}

impl rt::Destroy for ElementOfImpl_SyntheticModuleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_SyntheticModuleKind) { ElementOfImpl_SyntheticModuleKind::dtor(this) }
}

impl ElementOfImpl_SyntheticModuleKind {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_9756::new_DomainBase_9756_ref(p1 as *mut DomainBase_9756),
            values_: vector_JsType::__Cr_new_T_8c437(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_SyntheticModuleKind_ref(this: *mut Self, p1: *const Self) {
        DomainBase_9756::ctor_DomainBase_9756_ref(this as *mut DomainBase_9756, p1 as *const DomainBase_9756);
        vector_JsType::__Cr_ctor_T_b7b0f(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).values_);
        DomainBase_9756::domain_implementor_dtor_8e74f(this as *mut DomainBase_9756);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_JsType) {
        *(this as *mut DomainBase_9756) = DomainBase_9756::domain_implementor_new_f5f9a();
        (*this).values_ = vector_JsType::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_JsType::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_9756::domain_implementor_MaybeGetRandomSeed_BitGenRef_c6f88(this as *mut DomainBase_9756, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_JsType::size(&raw const (*this).values_))
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_JsType::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_JsType::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_JsType::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_JsType::size(&raw const (*this).values_));
        }
        *val = index;
    }

    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> SyntheticModuleKind {
        *vector_JsType::op_index_const(&raw const (*this).values_, value)
    }

    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: SyntheticModuleKind) -> __Cr_optional_15d95<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = __Cr_find_T_T_T_232_cd1c3::<SyntheticModuleKind>(
            vector_JsType::begin_const(&raw const (*this).values_),
            vector_JsType::end_const(&raw const (*this).values_),
            v,
        );
        if __Cr_op_eq_T_T_1f82b::<SyntheticModuleKind>(it, vector_JsType::end_const(&raw const (*this).values_)) {
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
        } else {
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(__Cr_op_sub_T_T_218_d2053::<SyntheticModuleKind>(
                it,
                vector_JsType::begin_const(&raw const (*this).values_),
            ) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { internal_AutodetectTypePrinter_658_46841() }

    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> __Cr_optional_15d95<usize> {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::no_adl_FromCorpus_T_186_4cc5f(ret, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_JsType::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid ElementOf() value".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_ThenSettleKind {
    pub base: DomainBase_6bb3,
    pub values_: vector_JsType,
}

impl rt::Destroy for ElementOfImpl_ThenSettleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_ThenSettleKind) { ElementOfImpl_ThenSettleKind::dtor(this) }
}

impl ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_6bb3::new_DomainBase_6bb3_ref(p1 as *mut DomainBase_6bb3),
            values_: vector_JsType::__Cr_new_T_8c437(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_ThenSettleKind_ref(this: *mut Self, p1: *const Self) {
        DomainBase_6bb3::ctor_DomainBase_6bb3_ref(this as *mut DomainBase_6bb3, p1 as *const DomainBase_6bb3);
        vector_JsType::__Cr_ctor_T_b7b0f(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).values_);
        DomainBase_6bb3::domain_implementor_dtor_ae5d3(this as *mut DomainBase_6bb3);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_JsType) {
        *(this as *mut DomainBase_6bb3) = DomainBase_6bb3::domain_implementor_new_98c6e();
        (*this).values_ = vector_JsType::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_JsType::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_6bb3::domain_implementor_MaybeGetRandomSeed_BitGenRef_e85ee(this as *mut DomainBase_6bb3, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_JsType::size(&raw const (*this).values_))
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_JsType::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_JsType::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_JsType::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_JsType::size(&raw const (*this).values_));
        }
        *val = index;
    }

    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> ThenSettleKind {
        *vector_JsType::op_index_const(&raw const (*this).values_, value)
    }

    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: ThenSettleKind) -> __Cr_optional_15d95<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = __Cr_find_T_T_T_232_cd1c3::<ThenSettleKind>(
            vector_JsType::begin_const(&raw const (*this).values_),
            vector_JsType::end_const(&raw const (*this).values_),
            v,
        );
        if __Cr_op_eq_T_T_1f82b::<ThenSettleKind>(it, vector_JsType::end_const(&raw const (*this).values_)) {
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
        } else {
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(__Cr_op_sub_T_T_218_d2053::<ThenSettleKind>(
                it,
                vector_JsType::begin_const(&raw const (*this).values_),
            ) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { internal_AutodetectTypePrinter_658_46841() }

    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> __Cr_optional_15d95<usize> {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::no_adl_FromCorpus_T_186_4cc5f(ret, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_JsType::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid ElementOf() value".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_WrapperKind {
    pub base: DomainBase_f5fa,
    pub values_: vector_JsType,
}

impl rt::Destroy for ElementOfImpl_WrapperKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_WrapperKind) { ElementOfImpl_WrapperKind::dtor(this) }
}

impl ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_f5fa::new_DomainBase_f5fa_ref(p1 as *mut DomainBase_f5fa),
            values_: vector_JsType::__Cr_new_T_8c437(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_WrapperKind_ref(this: *mut Self, p1: *const Self) {
        DomainBase_f5fa::ctor_DomainBase_f5fa_ref(this as *mut DomainBase_f5fa, p1 as *const DomainBase_f5fa);
        vector_JsType::__Cr_ctor_T_b7b0f(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).values_);
        DomainBase_f5fa::domain_implementor_dtor_45402(this as *mut DomainBase_f5fa);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_JsType) {
        *(this as *mut DomainBase_f5fa) = DomainBase_f5fa::domain_implementor_new_4148c();
        (*this).values_ = vector_JsType::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_JsType::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_f5fa::domain_implementor_MaybeGetRandomSeed_BitGenRef_bfaf1(this as *mut DomainBase_f5fa, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_JsType::size(&raw const (*this).values_))
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_JsType::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_JsType::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_JsType::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_JsType::size(&raw const (*this).values_));
        }
        *val = index;
    }

    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> WrapperKind {
        *vector_JsType::op_index_const(&raw const (*this).values_, value)
    }

    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: WrapperKind) -> __Cr_optional_15d95<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = __Cr_find_T_T_T_232_cd1c3::<WrapperKind>(
            vector_JsType::begin_const(&raw const (*this).values_),
            vector_JsType::end_const(&raw const (*this).values_),
            v,
        );
        if __Cr_op_eq_T_T_1f82b::<WrapperKind>(it, vector_JsType::end_const(&raw const (*this).values_)) {
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
        } else {
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(__Cr_op_sub_T_T_218_d2053::<WrapperKind>(
                it,
                vector_JsType::begin_const(&raw const (*this).values_),
            ) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { internal_AutodetectTypePrinter_658_46841() }

    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> __Cr_optional_15d95<usize> {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::no_adl_FromCorpus_T_186_4cc5f(ret, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_JsType::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid ElementOf() value".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl rt::Destroy for ElementOfImpl_SharedFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_SharedFlag) { ElementOfImpl_SharedFlag::internal_dtor_fa13c(this) }
}

impl ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn new_ElementOfImpl_SharedFlag_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_ed6c::new_DomainBase_ed6c_ref(p1 as *mut DomainBase_ed6c),
            values_: vector_SharedFlag::__Cr_new_T_8c437(&raw mut (*p1).values_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_SharedFlag_ref(this: *mut Self, p1: *const Self) {
        DomainBase_ed6c::ctor_DomainBase_ed6c_ref(this as *mut DomainBase_ed6c, p1 as *const DomainBase_ed6c);
        vector_SharedFlag::__Cr_ctor_T_b7b0f(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn internal_dtor_fa13c(this: *mut Self) {
        vector_SharedFlag::__Cr_dtor_6810b(&raw mut (*this).values_);
        DomainBase_ed6c::domain_implementor_dtor_c3342(this as *mut DomainBase_ed6c);
    }

    #[inline]
    pub unsafe fn ctor_vector_SharedFlag(this: *mut Self, values: *mut vector_SharedFlag) {
        *(this as *mut DomainBase_ed6c) = DomainBase_ed6c::domain_implementor_new_6d0d2();
        (*this).values_ = vector_SharedFlag::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_SharedFlag::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_206b1(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_ed6c::domain_implementor_MaybeGetRandomSeed_BitGenRef_07f53(this as *mut DomainBase_ed6c, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_SharedFlag::size(&raw const (*this).values_))
    }
}

impl rt::Destroy for ElementOfImpl<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>) {
        ElementOfImpl::<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>::internal_dtor_0e97a(this)
    }
}

impl ElementOfImpl<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree> {
    #[inline]
    pub unsafe fn new_ElementOfImpl_FuzzExtMulPairwiseTree_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_89a5::domain_implementor_new_T_b2be5(p1 as *mut DomainBase_89a5),
            values_: vector_FuzzExtMulPairwiseTree::__Cr_new_T_8c437(&raw mut (*p1).values_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_FuzzExtMulPairwiseTree_ref(this: *mut Self, p1: *const Self) {
        DomainBase_89a5::ctor_DomainBase_89a5_ref(this as *mut DomainBase_89a5, p1 as *const DomainBase_89a5);
        vector_FuzzExtMulPairwiseTree::__Cr_ctor_T_b7b0f(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn internal_dtor_0e97a(this: *mut Self) {
        vector_FuzzExtMulPairwiseTree::__Cr_dtor_6810b(&raw mut (*this).values_);
        DomainBase_89a5::domain_implementor_dtor_4d371(this as *mut DomainBase_89a5);
    }

    #[inline]
    pub unsafe fn ctor_vector_FuzzExtMulPairwiseTree(this: *mut Self, values: *mut vector_FuzzExtMulPairwiseTree) {
        *(this as *mut DomainBase_89a5) = DomainBase_89a5::domain_implementor_new_176c7();
        (*this).values_ = vector_FuzzExtMulPairwiseTree::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_FuzzExtMulPairwiseTree::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_8d201(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_89a5::domain_implementor_MaybeGetRandomSeed_BitGenRef_4e545(this as *mut DomainBase_89a5, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_FuzzExtMulPairwiseTree::size(&raw const (*this).values_))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_GenericKind {
    pub base: DomainBase_8c46,
    pub values_: vector_BigO,
}

impl rt::Destroy for ElementOfImpl_GenericKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_GenericKind) { ElementOfImpl_GenericKind::dtor(this) }
}

impl ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_8c46::new_DomainBase_8c46_ref(p1 as *mut DomainBase_8c46),
            values_: vector_BigO::__Cr_new_T_8c437(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_GenericKind_ref(this: *mut Self, p1: *const Self) {
        DomainBase_8c46::ctor_DomainBase_8c46_ref(this as *mut DomainBase_8c46, p1 as *const DomainBase_8c46);
        vector_BigO::__Cr_ctor_T_b7b0f(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).values_);
        DomainBase_8c46::domain_implementor_dtor_b0e5c(this as *mut DomainBase_8c46);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_BigO) {
        *(this as *mut DomainBase_8c46) = DomainBase_8c46::domain_implementor_new_eabc2();
        (*this).values_ = vector_BigO::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_BigO::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_8c46::domain_implementor_MaybeGetRandomSeed_BitGenRef_d0ca2(this as *mut DomainBase_8c46, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_BigO::size(&raw const (*this).values_))
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_BigO::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_BigO::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_BigO::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_BigO::size(&raw const (*this).values_));
        }
        *val = index;
    }

    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> GenericKind {
        *vector_BigO::op_index_const(&raw const (*this).values_, value)
    }

    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: GenericKind) -> __Cr_optional_15d95<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = __Cr_find_T_T_T_232_6855b(
            vector_BigO::begin_const(&raw const (*this).values_),
            vector_BigO::end_const(&raw const (*this).values_),
            v,
        );
        if __Cr_op_eq_T_T_1f82b::<GenericKind>(it, vector_BigO::end_const(&raw const (*this).values_)) {
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
        } else {
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(__Cr_op_sub_T_T_218_d2053::<GenericKind>(
                it,
                vector_BigO::begin_const(&raw const (*this).values_),
            ) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { internal_AutodetectTypePrinter_658_46841() }

    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> __Cr_optional_15d95<usize> {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::no_adl_FromCorpus_T_186_4cc5f(ret, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_BigO::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid ElementOf() value".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl rt::Destroy for ElementOfImpl<Nullability, vector_Nullability> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<Nullability, vector_Nullability>) {
        ElementOfImpl::<Nullability, vector_Nullability>::internal_dtor_fe97c(this)
    }
}

impl ElementOfImpl<Nullability, vector_Nullability> {
    #[inline]
    pub unsafe fn new_ElementOfImpl_Nullability_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_86e0::new_DomainBase_86e0_ref(p1 as *mut DomainBase_86e0),
            values_: vector_Nullability::__Cr_new_T_8c437(&raw mut (*p1).values_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_Nullability_ref(this: *mut Self, p1: *const Self) {
        DomainBase_86e0::ctor_DomainBase_86e0_ref(this as *mut DomainBase_86e0, p1 as *const DomainBase_86e0);
        vector_Nullability::__Cr_ctor_T_b7b0f(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn internal_dtor_fe97c(this: *mut Self) {
        vector_Nullability::__Cr_dtor_6810b(&raw mut (*this).values_);
        DomainBase_86e0::domain_implementor_dtor_8f91f(this as *mut DomainBase_86e0);
    }

    #[inline]
    pub unsafe fn ctor_vector_Nullability(this: *mut Self, values: *mut vector_Nullability) {
        *(this as *mut DomainBase_86e0) = DomainBase_86e0::domain_implementor_new_ddea2();
        (*this).values_ = vector_Nullability::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_Nullability::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_25e38(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_86e0::domain_implementor_MaybeGetRandomSeed_BitGenRef_a4a22(this as *mut DomainBase_86e0, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_Nullability::size(&raw const (*this).values_))
    }
}

impl rt::Destroy for ElementOfImpl<ValueType, vector_ValueType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl<ValueType, vector_ValueType>) {
        ElementOfImpl::<ValueType, vector_ValueType>::internal_dtor_43919(this)
    }
}

impl ElementOfImpl<ValueType, vector_ValueType> {
    #[inline]
    pub unsafe fn new_ElementOfImpl_ValueType_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_34b5::new_DomainBase_34b5_ref(p1 as *mut DomainBase_34b5),
            values_: vector_ValueType::__Cr_new_T_8c437(&raw mut (*p1).values_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_ValueType_ref(this: *mut Self, p1: *const Self) {
        DomainBase_34b5::ctor_DomainBase_34b5_ref(this as *mut DomainBase_34b5, p1 as *const DomainBase_34b5);
        vector_ValueType::__Cr_ctor_T_b7b0f(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn internal_dtor_43919(this: *mut Self) {
        vector_ValueType::__Cr_dtor_6810b(&raw mut (*this).values_);
        DomainBase_34b5::domain_implementor_dtor_c8697(this as *mut DomainBase_34b5);
    }

    #[inline]
    pub unsafe fn ctor_vector_ValueType(this: *mut Self, values: *mut vector_ValueType) {
        *(this as *mut DomainBase_34b5) = DomainBase_34b5::domain_implementor_new_b4339();
        (*this).values_ = vector_ValueType::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_ValueType::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_54d32(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_34b5::domain_implementor_MaybeGetRandomSeed_BitGenRef_23c05(this as *mut DomainBase_34b5, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_ValueType::size(&raw const (*this).values_))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_WasmOpcode {
    pub base: DomainBase_13ac,
    pub values_: vector_BigO,
}

impl rt::Destroy for ElementOfImpl_WasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_WasmOpcode) { ElementOfImpl_WasmOpcode::dtor(this) }
}

impl ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_13ac::new_DomainBase_13ac_ref(p1 as *mut DomainBase_13ac),
            values_: vector_BigO::__Cr_new_T_8c437(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_WasmOpcode_ref(this: *mut Self, p1: *const Self) {
        DomainBase_13ac::ctor_DomainBase_13ac_ref(this as *mut DomainBase_13ac, p1 as *const DomainBase_13ac);
        vector_BigO::__Cr_ctor_T_b7b0f(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).values_);
        DomainBase_13ac::domain_implementor_dtor_bb8d7(this as *mut DomainBase_13ac);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_BigO) {
        *(this as *mut DomainBase_13ac) = DomainBase_13ac::domain_implementor_new_c215e();
        (*this).values_ = vector_BigO::__Cr_new_T_8c437(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_BigO::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_13ac::domain_implementor_MaybeGetRandomSeed_BitGenRef_23464(this as *mut DomainBase_13ac, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_BigO::size(&raw const (*this).values_))
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_BigO::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_BigO::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_BigO::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_BigO::size(&raw const (*this).values_));
        }
        *val = index;
    }

    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> WasmOpcode {
        *vector_BigO::op_index_const(&raw const (*this).values_, value)
    }

    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: WasmOpcode) -> __Cr_optional_15d95<usize> {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = __Cr_find_T_T_T_232_6855b(
            vector_BigO::begin_const(&raw const (*this).values_),
            vector_BigO::end_const(&raw const (*this).values_),
            v,
        );
        if __Cr_op_eq_T_T_1f82b::<WasmOpcode>(it, vector_BigO::end_const(&raw const (*this).values_)) {
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
        } else {
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(__Cr_op_sub_T_T_218_d2053::<WasmOpcode>(
                it,
                vector_BigO::begin_const(&raw const (*this).values_),
            ) as ElementOfImplCorpusType)
        }
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { internal_AutodetectTypePrinter_658_46841() }

    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> __Cr_optional_15d95<usize> {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::no_adl_FromCorpus_T_186_4cc5f(ret, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_BigO::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid ElementOf() value".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}
