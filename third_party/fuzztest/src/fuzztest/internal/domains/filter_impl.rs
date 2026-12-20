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
// From third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h

use crate::imports::{ctor_i8_ptr_i32_i8_ptr, op_shl};
use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_CopyableAny_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_FuzzBinopOp;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::str_format_internal_FormatSpecTemplate_9b98b;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::src::base::flags::Flags;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::StrFormat_usize_usize;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{InvalidArgumentError, OkStatus, Status};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, GenericPrinter};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBase_8136, DomainBase_FilterImpl_Flags_f0f9,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext, InitTraversalContext_Domain_Flags, InitTraversalContext_FilterImpl_Flags, TraversalContext,
    TraversalContext_FilterImpl_Flags,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::Prefix;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterImpl<T> {
    pub base: DomainBase<FilterImpl<T>, T, CopyableAny>,
    pub predicate_: __Cr_function_8eaa9<*const T>,
    pub inner_: Domain<T>,
    pub num_values_: usize,
    pub num_skips_: usize,
}

impl rt::Destroy for FilterImpl<vector_FuzzBinopOp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilterImpl<vector_FuzzBinopOp>) {
        FilterImpl::<vector_FuzzBinopOp>::internal_dtor_d392f(this)
    }
}

impl FilterImpl<vector_FuzzBinopOp> {
    #[inline]
    pub unsafe fn internal_ctor_FilterImpl_vector_FuzzBinopOp_ref_69d08(this: *mut Self, p1: *const Self) {
        DomainBase_8136::ctor_DomainBase_8136_ref(this as *mut DomainBase_8136, p1 as *const DomainBase_8136);
        (*this).predicate_ = <__Cr_function_8eaa9<*const vector_FuzzBinopOp>>::__Cr_new_function_fn_ref_f3864(
            &raw const (*p1).predicate_,
        );
        Domain::<vector_FuzzBinopOp>::ctor::<
            unsafe fn(*mut vector_FuzzBinopOp, *mut TypedDomainConcept<vector_FuzzBinopOp>, BitGenRef),
            unsafe fn(*mut vector_FuzzBinopOp, *const TypedDomainConcept<vector_FuzzBinopOp>, *const CopyableAny),
        >(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).num_values_ = (*p1).num_values_;
        (*this).num_skips_ = (*p1).num_skips_;
    }

    #[inline]
    pub unsafe fn internal_ctor_FilterImpl_vector_FuzzBinopOp_ref_e573e(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_8136) = DomainBase_8136::domain_implementor_new_T_e3747(p1 as *mut DomainBase_8136);
        (*this).predicate_ =
            <__Cr_function_8eaa9<*const vector_FuzzBinopOp>>::__Cr_new_function_fn_ref_a5da0(&raw mut (*p1).predicate_);
        Domain::<vector_FuzzBinopOp>::ctor::<
            unsafe fn(*mut vector_FuzzBinopOp, *mut TypedDomainConcept<vector_FuzzBinopOp>, BitGenRef),
            unsafe fn(*mut vector_FuzzBinopOp, *const TypedDomainConcept<vector_FuzzBinopOp>, *const CopyableAny),
        >(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).num_values_ = (*p1).num_values_;
        (*this).num_skips_ = (*p1).num_skips_;
    }

    #[inline]
    pub unsafe fn internal_dtor_d392f(this: *mut Self) {
        Domain::<vector_FuzzBinopOp>::dtor::<
            unsafe fn(*mut vector_FuzzBinopOp, *mut TypedDomainConcept<vector_FuzzBinopOp>, BitGenRef),
            unsafe fn(*mut vector_FuzzBinopOp, *const TypedDomainConcept<vector_FuzzBinopOp>, *const CopyableAny),
        >(&raw mut (*this).inner_);
        <__Cr_function_8eaa9<*const vector_FuzzBinopOp>>::__Cr_dtor_bdc4f(&raw mut (*this).predicate_);
        DomainBase_8136::domain_implementor_dtor_60518(this as *mut DomainBase_8136);
    }

    #[inline]
    pub unsafe fn ctor_function_fn_Domain_vector_FuzzBinopOp(
        this: *mut Self,
        predicate: *mut __Cr_function_8eaa9<*const vector_FuzzBinopOp>,
        inner: *mut Domain<vector_FuzzBinopOp>,
    ) {
        *(this as *mut DomainBase_8136) = DomainBase_8136::domain_implementor_new_a3ba3();
        (*this).predicate_ =
            <__Cr_function_8eaa9<*const vector_FuzzBinopOp>>::__Cr_new_function_fn_ref_a5da0(predicate);
        Domain::<vector_FuzzBinopOp>::ctor::<
            unsafe fn(*mut vector_FuzzBinopOp, *mut TypedDomainConcept<vector_FuzzBinopOp>, BitGenRef),
            unsafe fn(*mut vector_FuzzBinopOp, *const TypedDomainConcept<vector_FuzzBinopOp>, *const CopyableAny),
        >(&raw mut (*this).inner_, inner);
        (*this).num_values_ = 0;
        (*this).num_skips_ = 0;
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_a1167(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            DomainBase_8136::domain_implementor_MaybeGetRandomSeed_BitGenRef_b05ab(
                &raw mut seed,
                this as *mut DomainBase_8136,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                *ret = CopyableAny::internal_new_CopyableAny_ref_11b81(__Cr_optional_695cf::<
                    CopyableAny,
                    __optional_move_base_CopyableAny_0,
                >::__Cr_op_deref_6c06b(
                    &raw mut seed
                ));
                return;
            }
        }
        loop {
            Domain::<vector_FuzzBinopOp>::fuzztest_Init_BitGenRef_aaa2f(ret, &raw mut (*this).inner_, prng);
            let _v = rt::guard(ret);
            if Self::internal_RunFilter_CopyableAny_ref_4a5fc(this, ret) {
                core::mem::forget(_v);
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx_InitTraversalContext_FilterImpl_vector_FuzzBinopOp(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<FilterImpl<vector_FuzzBinopOp>>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<FilterImpl<vector_FuzzBinopOp>>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<FilterImpl<vector_FuzzBinopOp>>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<CopyableAny>>::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            DomainBase_8136::domain_implementor_MaybeGetRandomSeed_BitGenRef_b05ab(
                &raw mut seed,
                this as *mut DomainBase_8136,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                <StatusOr<CopyableAny>>::ctor_CopyableAny_0(
                    ret,
                    __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        loop {
            let mut value_or_63 = rt::room!(StatusOr<CopyableAny>);
            Domain::<vector_FuzzBinopOp>::InitWithTraversalCtx(
                &raw mut value_or_63,
                &raw mut (*this).inner_,
                prng,
                &mut rt::scoped(InitTraversalContext::<Domain<vector_FuzzBinopOp>>::new::<
                    FilterImpl<vector_FuzzBinopOp>,
                >(ctx))
                .0,
            );
            let _value_or_63 = rt::guard(&raw mut value_or_63);
            if !<StatusOr<CopyableAny>>::absl_ok_const_2a577(&raw const value_or_63) {
                {
                    rt::temp!(t_1, Status);
                    <StatusOr<CopyableAny>>::absl_status_97f4b(t_1.p(), &raw mut value_or_63);
                    <StatusOr<CopyableAny>>::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            let mut v = CopyableAny::internal_new_CopyableAny_ref_1c830(
                OperatorBase::<CopyableAny>::internal_statusor_value_171c7(
                    &raw mut value_or_63 as *mut OperatorBase<CopyableAny>,
                ),
            );
            let _v = rt::guard(&raw mut v);
            if Self::internal_RunFilter_CopyableAny_ref_4a5fc(this, &raw const v) {
                <StatusOr<CopyableAny>>::ctor_CopyableAny_0(ret, &raw mut v);
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn internal_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__2e382(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let mut original_val = CopyableAny::internal_new_CopyableAny_ref_11b81(val);
        let _original_val = rt::guard(&raw mut original_val);
        loop {
            Domain::<vector_FuzzBinopOp>::fuzztest_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__87397(
                &raw mut (*this).inner_,
                val,
                prng,
                metadata,
                only_shrink,
            );
            if Self::internal_RunFilter_CopyableAny_ref_4a5fc(this, val) {
                return;
            }
            CopyableAny::internal_op_assign_CopyableAny_ref_e5c9b(val, &raw const original_val);
        }
    }

    #[inline]
    pub unsafe fn internal_GetValue_CopyableAny_ref_const_66665(
        ret: *mut vector_FuzzBinopOp,
        this: *const Self,
        v: *const CopyableAny,
    ) {
        Domain::<vector_FuzzBinopOp>::fuzztest_GetValue_CopyableAny_ref_const_9e2d5(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn internal_ValidateCorpusValue_CopyableAny_ref_const_de232(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        {
            let mut inner_validate_status = rt::room!(Status);
            Domain::<vector_FuzzBinopOp>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e42c3(
                &raw mut inner_validate_status,
                &raw const (*this).inner_,
                corpus_value,
            );
            let _inner_validate_status = rt::guard(&raw mut inner_validate_status);
            if !Status::ok(&raw const inner_validate_status) {
                Prefix(
                    ret,
                    &raw const inner_validate_status,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid corpus value for the inner domain in Filter()".as_ptr(),
                        __size_: 53,
                        _of: std::marker::PhantomData,
                    },
                );
                return;
            }
        }
        if {
            rt::temp!(t_1, vector_FuzzBinopOp);
            Self::internal_GetValue_CopyableAny_ref_const_66665(t_1.p(), this, corpus_value);
            <__Cr_function_8eaa9<*const vector_FuzzBinopOp>>::__Cr_call_T_const_a7ced(
                &raw const (*this).predicate_,
                t_1.live(),
            )
        } {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Value does not match Filter() predicate.".as_ptr(),
                __size_: 40,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                104,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".as_ptr(),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFilter_CopyableAny_ref_4a5fc(this: *mut Self, v: *const CopyableAny) -> bool {
        (*this).num_values_ = (*this).num_values_.wrapping_add(1);
        let res: bool = {
            rt::temp!(t_1, vector_FuzzBinopOp);
            Self::internal_GetValue_CopyableAny_ref_const_66665(t_1.p(), this, v);
            <__Cr_function_8eaa9<*const vector_FuzzBinopOp>>::__Cr_call_T_const_a7ced(
                &raw const (*this).predicate_,
                t_1.live(),
            )
        };
        if !res {
            (*this).num_skips_ = (*this).num_skips_.wrapping_add(1);
            {
                rt::temp!(t_2, LogMessageFatal);
                let mut t_4 = rt::room!(str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>);
                rt::temp!(t_3, basic_string<i8>);
                if !((*this).num_skips_ <= 100 || (*this).num_skips_ as f64 <= 0.9 * (*this).num_values_ as f64) {
                    ctor_i8_ptr_i32_i8_ptr(t_2.p(), c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".as_ptr(), 116, c"num_skips_ <= 100 || static_cast<double>(num_skips_) <= .9 * static_cast<double>(num_values_)".as_ptr());
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(LogMessage::op_shl_i8_array_ref::<40>(LogMessage::InternalStream(t_2.live() as *mut LogMessage), c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40]), {
                        StrFormat_usize_usize(t_3.p(), {
                            t_4 = str_format_internal_FormatSpecTemplate_9b98b::<655355, 655355>::new(c"\n\n[!] Ineffective use of Filter() detected!\n\nFilter predicate failed on more than 90%% of the samples.\n%d out of %d have failed.\n\nPlease use Filter() only to skip unlikely values. To filter out a significant\nchunk of the input domain, consider defining a custom domain by construction.\nSee more details in the User Guide.\n".as_ptr());
                            &raw const t_4
                        }, &raw const (*this).num_skips_, &raw const (*this).num_values_);
                        t_3.live()
                    }));
                }
            }
        }
        res
    }
}

impl rt::Destroy for FilterImpl<Flags<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilterImpl<Flags<i32>>) { FilterImpl::<Flags<i32>>::internal_dtor_5a6b1(this) }
}

impl FilterImpl<Flags<i32>> {
    #[inline]
    pub unsafe fn internal_ctor_FilterImpl_Flags_ref_46337(this: *mut Self, p1: *const Self) {
        DomainBase_FilterImpl_Flags_f0f9::ctor_DomainBase_FilterImpl_Flags_f0f9_ref(
            this as *mut DomainBase_FilterImpl_Flags_f0f9,
            p1 as *const DomainBase_FilterImpl_Flags_f0f9,
        );
        (*this).predicate_ =
            <__Cr_function_8eaa9<*const Flags<i32>>>::__Cr_new_function_fn_ref_0f89a(&raw const (*p1).predicate_);
        Domain::<Flags<i32>>::ctor::<
            unsafe fn(*mut TypedDomainConcept<Flags<i32>>, BitGenRef) -> Flags<i32>,
            unsafe fn(*const TypedDomainConcept<Flags<i32>>, *const CopyableAny) -> Flags<i32>,
        >(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).num_values_ = (*p1).num_values_;
        (*this).num_skips_ = (*p1).num_skips_;
    }

    #[inline]
    pub unsafe fn internal_ctor_FilterImpl_Flags_ref_afa03(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_FilterImpl_Flags_f0f9) =
            DomainBase_FilterImpl_Flags_f0f9::domain_implementor_new_T_f0445(
                p1 as *mut DomainBase_FilterImpl_Flags_f0f9,
            );
        (*this).predicate_ =
            <__Cr_function_8eaa9<*const Flags<i32>>>::__Cr_new_function_fn_ref_57cb4(&raw mut (*p1).predicate_);
        Domain::<Flags<i32>>::ctor::<
            unsafe fn(*mut TypedDomainConcept<Flags<i32>>, BitGenRef) -> Flags<i32>,
            unsafe fn(*const TypedDomainConcept<Flags<i32>>, *const CopyableAny) -> Flags<i32>,
        >(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).num_values_ = (*p1).num_values_;
        (*this).num_skips_ = (*p1).num_skips_;
    }

    #[inline]
    pub unsafe fn internal_dtor_5a6b1(this: *mut Self) {
        Domain::<Flags<i32>>::dtor::<
            unsafe fn(*mut TypedDomainConcept<Flags<i32>>, BitGenRef) -> Flags<i32>,
            unsafe fn(*const TypedDomainConcept<Flags<i32>>, *const CopyableAny) -> Flags<i32>,
        >(&raw mut (*this).inner_);
        <__Cr_function_8eaa9<*const Flags<i32>>>::__Cr_dtor_b3c01(&raw mut (*this).predicate_);
        DomainBase_FilterImpl_Flags_f0f9::domain_implementor_dtor_2c58e(this as *mut DomainBase_FilterImpl_Flags_f0f9);
    }

    #[inline]
    pub unsafe fn ctor_function_fn_Domain_Flags(
        this: *mut Self,
        predicate: *mut __Cr_function_8eaa9<*const Flags<i32>>,
        inner: *mut Domain<Flags<i32>>,
    ) {
        *(this as *mut DomainBase_FilterImpl_Flags_f0f9) =
            DomainBase_FilterImpl_Flags_f0f9::domain_implementor_new_98ddd();
        (*this).predicate_ = <__Cr_function_8eaa9<*const Flags<i32>>>::__Cr_new_function_fn_ref_57cb4(predicate);
        Domain::<Flags<i32>>::ctor::<
            unsafe fn(*mut TypedDomainConcept<Flags<i32>>, BitGenRef) -> Flags<i32>,
            unsafe fn(*const TypedDomainConcept<Flags<i32>>, *const CopyableAny) -> Flags<i32>,
        >(&raw mut (*this).inner_, inner);
        (*this).num_values_ = 0;
        (*this).num_skips_ = 0;
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_f295d(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            DomainBase_FilterImpl_Flags_f0f9::domain_implementor_MaybeGetRandomSeed_BitGenRef_8d6a3(
                &raw mut seed,
                this as *mut DomainBase_FilterImpl_Flags_f0f9,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                *ret = CopyableAny::internal_new_CopyableAny_ref_11b81(__Cr_optional_695cf::<
                    CopyableAny,
                    __optional_move_base_CopyableAny_0,
                >::__Cr_op_deref_6c06b(
                    &raw mut seed
                ));
                return;
            }
        }
        loop {
            Domain::<Flags<i32>>::fuzztest_Init_BitGenRef_aaa2f(ret, &raw mut (*this).inner_, prng);
            let _v = rt::guard(ret);
            if Self::internal_RunFilter_CopyableAny_ref_df75f(this, ret) {
                core::mem::forget(_v);
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_FilterImpl_Flags,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_FilterImpl_Flags::status(
                &raw mut status_value,
                ctx as *const TraversalContext_FilterImpl_Flags,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<CopyableAny>>::absl_ctor_Status_ref_374_736bf(ret, &raw const status_value);
                return;
            }
        }
        {
            let mut seed = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            DomainBase_FilterImpl_Flags_f0f9::domain_implementor_MaybeGetRandomSeed_BitGenRef_8d6a3(
                &raw mut seed,
                this as *mut DomainBase_FilterImpl_Flags_f0f9,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                <StatusOr<CopyableAny>>::ctor_CopyableAny_0(
                    ret,
                    __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        loop {
            let mut value_or_63 = rt::room!(StatusOr<CopyableAny>);
            Domain::<Flags<i32>>::InitWithTraversalCtx(
                &raw mut value_or_63,
                &raw mut (*this).inner_,
                prng,
                &mut rt::scoped(InitTraversalContext_Domain_Flags::new::<FilterImpl<Flags<i32>>>(ctx)).0,
            );
            let _value_or_63 = rt::guard(&raw mut value_or_63);
            if !<StatusOr<CopyableAny>>::absl_ok_const_2a577(&raw const value_or_63) {
                {
                    rt::temp!(t_1, Status);
                    <StatusOr<CopyableAny>>::absl_status_97f4b(t_1.p(), &raw mut value_or_63);
                    <StatusOr<CopyableAny>>::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            let mut v = CopyableAny::internal_new_CopyableAny_ref_1c830(
                OperatorBase::<CopyableAny>::internal_statusor_value_171c7(
                    &raw mut value_or_63 as *mut OperatorBase<CopyableAny>,
                ),
            );
            let _v = rt::guard(&raw mut v);
            if Self::internal_RunFilter_CopyableAny_ref_df75f(this, &raw const v) {
                <StatusOr<CopyableAny>>::ctor_CopyableAny_0(ret, &raw mut v);
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn internal_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__1d91b(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let mut original_val = CopyableAny::internal_new_CopyableAny_ref_11b81(val);
        let _original_val = rt::guard(&raw mut original_val);
        loop {
            Domain::<Flags<i32>>::fuzztest_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__87397(
                &raw mut (*this).inner_,
                val,
                prng,
                metadata,
                only_shrink,
            );
            if Self::internal_RunFilter_CopyableAny_ref_df75f(this, val) {
                return;
            }
            CopyableAny::internal_op_assign_CopyableAny_ref_e5c9b(val, &raw const original_val);
        }
    }

    #[inline]
    pub unsafe fn internal_GetValue_CopyableAny_ref_const_98e20(
        this: *const Self,
        v: *const CopyableAny,
    ) -> Flags<i32> {
        Domain::<Flags<i32>>::fuzztest_GetValue_CopyableAny_ref_const_ab205(&raw const (*this).inner_, v)
    }

    #[inline]
    pub unsafe fn internal_ValidateCorpusValue_CopyableAny_ref_const_5a7cf(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const CopyableAny,
    ) {
        {
            let mut inner_validate_status = rt::room!(Status);
            Domain::<Flags<i32>>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e42c3(
                &raw mut inner_validate_status,
                &raw const (*this).inner_,
                corpus_value,
            );
            let _inner_validate_status = rt::guard(&raw mut inner_validate_status);
            if !Status::ok(&raw const inner_validate_status) {
                Prefix(
                    ret,
                    &raw const inner_validate_status,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid corpus value for the inner domain in Filter()".as_ptr(),
                        __size_: 53,
                        _of: std::marker::PhantomData,
                    },
                );
                return;
            }
        }
        if <__Cr_function_8eaa9<*const Flags<i32>>>::__Cr_call_T_const_a7ced(
            &raw const (*this).predicate_,
            &Self::internal_GetValue_CopyableAny_ref_const_98e20(this, corpus_value),
        ) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Value does not match Filter() predicate.".as_ptr(),
                __size_: 40,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                104,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".as_ptr(),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_RunFilter_CopyableAny_ref_df75f(this: *mut Self, v: *const CopyableAny) -> bool {
        (*this).num_values_ = (*this).num_values_.wrapping_add(1);
        let res = <__Cr_function_8eaa9<*const Flags<i32>>>::__Cr_call_T_const_a7ced(
            &raw const (*this).predicate_,
            &Self::internal_GetValue_CopyableAny_ref_const_98e20(this, v),
        );
        if !res {
            (*this).num_skips_ = (*this).num_skips_.wrapping_add(1);
            {
                rt::temp!(t_1, LogMessageFatal);
                let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>);
                rt::temp!(t_2, basic_string<i8>);
                if !((*this).num_skips_ <= 100 || (*this).num_skips_ as f64 <= 0.9 * (*this).num_values_ as f64) {
                    ctor_i8_ptr_i32_i8_ptr(t_1.p(), c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".as_ptr(), 116, c"num_skips_ <= 100 || static_cast<double>(num_skips_) <= .9 * static_cast<double>(num_values_)".as_ptr());
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(LogMessage::op_shl_i8_array_ref::<40>(LogMessage::InternalStream(t_1.live() as *mut LogMessage), c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40]), {
                        StrFormat_usize_usize(t_2.p(), {
                            t_3 = str_format_internal_FormatSpecTemplate_9b98b::<655355, 655355>::new(c"\n\n[!] Ineffective use of Filter() detected!\n\nFilter predicate failed on more than 90%% of the samples.\n%d out of %d have failed.\n\nPlease use Filter() only to skip unlikely values. To filter out a significant\nchunk of the input domain, consider defining a custom domain by construction.\nSee more details in the User Guide.\n".as_ptr());
                            &raw const t_3
                        }, &raw const (*this).num_skips_, &raw const (*this).num_values_);
                        t_2.live()
                    }));
                }
            }
        }
        res
    }
}

impl<T: Copy> FilterImpl<T> {
    #[inline]
    pub unsafe fn FromValue<U: Copy, V: Copy>(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        v: *const T,
    ) {
        if !<__Cr_function_8eaa9<*const T>>::__Cr_call_T_const_a7ced(&raw const (*this).predicate_, v) {
            *ret = __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_new_nullopt_t_77985(
                nullopt,
            );
            return;
        }
        Domain::<T>::FromValue::<U, V>(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter { Domain::<T>::GetPrinter(&raw const (*this).inner_) }

    #[inline]
    pub unsafe fn ParseCorpus(
        ret: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        Domain::<T>::fuzztest_ParseCorpus_IRObject_ref_const_dac29(ret, &raw const (*this).inner_, obj);
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const CopyableAny) {
        Domain::<T>::fuzztest_SerializeCorpus_CopyableAny_ref_const_ae011(ret, &raw const (*this).inner_, v);
    }
}
