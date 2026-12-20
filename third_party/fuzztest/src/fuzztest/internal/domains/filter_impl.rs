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
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::src::copies::base::flags::Flags;
use crate::test_::unittests::copies::lib::__functional::function::{__Cr_function_fn_1504a, __Cr_function_fn_34486};
use crate::test_::unittests::copies::lib::__optional::optional::optional_CopyableAny;
use crate::test_::unittests::copies::lib::__vector::vector::vector_FuzzBinopOp;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate_655355_655355;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::StrFormat_usize_usize;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase_CopyableAny;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::StatusOr_CopyableAny;
use crate::third_party::abseil_cpp::absl::status::status::{InvalidArgumentError, OkStatus, Status};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    Domain_Flags, Domain_vector_FuzzBinopOp, GenericPrinter,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_8136, DomainBase_FilterImpl_Flags_f0f9,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext_Domain_Flags, InitTraversalContext_Domain_vector_FuzzBinopOp,
    InitTraversalContext_FilterImpl_Flags, InitTraversalContext_FilterImpl_vector_FuzzBinopOp,
    TraversalContext_FilterImpl_Flags, TraversalContext_FilterImpl_vector_FuzzBinopOp,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::Prefix;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterImpl_vector_FuzzBinopOp {
    pub base: DomainBase_8136,
    pub predicate_: __Cr_function_fn_1504a,
    pub inner_: Domain_vector_FuzzBinopOp,
    pub num_values_: usize,
    pub num_skips_: usize,
}

impl rt::Destroy for FilterImpl_vector_FuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilterImpl_vector_FuzzBinopOp) { FilterImpl_vector_FuzzBinopOp::dtor(this) }
}

impl FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn internal_ctor_FilterImpl_vector_FuzzBinopOp_ref_69d08(this: *mut Self, p1: *const Self) {
        DomainBase_8136::ctor(this as *mut DomainBase_8136, p1 as *const DomainBase_8136);
        (*this).predicate_ = __Cr_function_fn_1504a::__Cr_new_function_fn_ref_f3864(&raw const (*p1).predicate_);
        Domain_vector_FuzzBinopOp::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).num_values_ = (*p1).num_values_;
        (*this).num_skips_ = (*p1).num_skips_;
    }

    #[inline]
    pub unsafe fn internal_ctor_FilterImpl_vector_FuzzBinopOp_ref_e573e(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_8136) = DomainBase_8136::new_DomainBase_8136_ref(p1 as *mut DomainBase_8136);
        (*this).predicate_ = __Cr_function_fn_1504a::__Cr_new_function_fn_ref_a5da0(&raw mut (*p1).predicate_);
        Domain_vector_FuzzBinopOp::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).num_values_ = (*p1).num_values_;
        (*this).num_skips_ = (*p1).num_skips_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Domain_vector_FuzzBinopOp::dtor(&raw mut (*this).inner_);
        __Cr_function_fn_1504a::dtor(&raw mut (*this).predicate_);
        DomainBase_8136::dtor(this as *mut DomainBase_8136);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterImpl_Flags {
    pub base: DomainBase_FilterImpl_Flags_f0f9,
    pub predicate_: __Cr_function_fn_34486,
    pub inner_: Domain_Flags,
    pub num_values_: usize,
    pub num_skips_: usize,
}

impl rt::Destroy for FilterImpl_Flags {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilterImpl_Flags) { FilterImpl_Flags::dtor(this) }
}

impl FilterImpl_Flags {
    #[inline]
    pub unsafe fn internal_ctor_FilterImpl_Flags_ref_46337(this: *mut Self, p1: *const Self) {
        DomainBase_FilterImpl_Flags_f0f9::ctor(
            this as *mut DomainBase_FilterImpl_Flags_f0f9,
            p1 as *const DomainBase_FilterImpl_Flags_f0f9,
        );
        (*this).predicate_ = __Cr_function_fn_34486::__Cr_new_function_fn_ref_0f89a(&raw const (*p1).predicate_);
        Domain_Flags::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).num_values_ = (*p1).num_values_;
        (*this).num_skips_ = (*p1).num_skips_;
    }

    #[inline]
    pub unsafe fn internal_ctor_FilterImpl_Flags_ref_afa03(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_FilterImpl_Flags_f0f9) =
            DomainBase_FilterImpl_Flags_f0f9::new_DomainBase_FilterImpl_Flags_f0f9_ref(
                p1 as *mut DomainBase_FilterImpl_Flags_f0f9,
            );
        (*this).predicate_ = __Cr_function_fn_34486::__Cr_new_function_fn_ref_57cb4(&raw mut (*p1).predicate_);
        Domain_Flags::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).num_values_ = (*p1).num_values_;
        (*this).num_skips_ = (*p1).num_skips_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Domain_Flags::dtor(&raw mut (*this).inner_);
        __Cr_function_fn_34486::dtor(&raw mut (*this).predicate_);
        DomainBase_FilterImpl_Flags_f0f9::dtor(this as *mut DomainBase_FilterImpl_Flags_f0f9);
    }
}

impl FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn ctor_function_fn(
        this: *mut Self,
        predicate: *mut __Cr_function_fn_1504a,
        inner: *mut Domain_vector_FuzzBinopOp,
    ) {
        *(this as *mut DomainBase_8136) = DomainBase_8136::new();
        (*this).predicate_ = __Cr_function_fn_1504a::__Cr_new_function_fn_ref_a5da0(predicate);
        Domain_vector_FuzzBinopOp::ctor(&raw mut (*this).inner_, inner);
        (*this).num_values_ = 0;
        (*this).num_skips_ = 0;
    }
}

impl FilterImpl_Flags {
    #[inline]
    pub unsafe fn ctor_function_fn(this: *mut Self, predicate: *mut __Cr_function_fn_34486, inner: *mut Domain_Flags) {
        *(this as *mut DomainBase_FilterImpl_Flags_f0f9) = DomainBase_FilterImpl_Flags_f0f9::new();
        (*this).predicate_ = __Cr_function_fn_34486::__Cr_new_function_fn_ref_57cb4(predicate);
        Domain_Flags::ctor(&raw mut (*this).inner_, inner);
        (*this).num_values_ = 0;
        (*this).num_skips_ = 0;
    }
}

impl FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn Init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_CopyableAny);
            DomainBase_8136::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_8136, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_CopyableAny::to_bool(&raw const seed) {
                *ret = CopyableAny::internal_new_CopyableAny_ref_11b81(optional_CopyableAny::__Cr_op_deref_b3eec(
                    &raw mut seed,
                ));
                return;
            }
        }
        loop {
            Domain_vector_FuzzBinopOp::Init(ret, &raw mut (*this).inner_, prng);
            let _v = rt::guard(ret);
            if Self::RunFilter(this, ret) {
                _v.forget();
                return;
            }
        }
    }
}

impl FilterImpl_Flags {
    #[inline]
    pub unsafe fn Init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_CopyableAny);
            DomainBase_FilterImpl_Flags_f0f9::MaybeGetRandomSeed(
                &raw mut seed,
                this as *mut DomainBase_FilterImpl_Flags_f0f9,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_CopyableAny::to_bool(&raw const seed) {
                *ret = CopyableAny::internal_new_CopyableAny_ref_11b81(optional_CopyableAny::__Cr_op_deref_b3eec(
                    &raw mut seed,
                ));
                return;
            }
        }
        loop {
            Domain_Flags::Init(ret, &raw mut (*this).inner_, prng);
            let _v = rt::guard(ret);
            if Self::RunFilter(this, ret) {
                _v.forget();
                return;
            }
        }
    }
}

impl FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_FilterImpl_vector_FuzzBinopOp,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_FilterImpl_vector_FuzzBinopOp::status(
                &raw mut status_value,
                ctx as *const TraversalContext_FilterImpl_vector_FuzzBinopOp,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_CopyableAny::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        {
            let mut seed = rt::room!(optional_CopyableAny);
            DomainBase_8136::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_8136, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_CopyableAny::to_bool(&raw const seed) {
                StatusOr_CopyableAny::ctor_CopyableAny_0(ret, optional_CopyableAny::__Cr_op_deref_0538f(&raw mut seed));
                return;
            }
        }
        loop {
            let mut value_or_63 = rt::room!(StatusOr_CopyableAny);
            Domain_vector_FuzzBinopOp::InitWithTraversalCtx(
                &raw mut value_or_63,
                &raw mut (*this).inner_,
                prng,
                &mut rt::scoped(InitTraversalContext_Domain_vector_FuzzBinopOp::new_FilterImpl_vector_FuzzBinopOp(ctx))
                    .0,
            );
            let _value_or_63 = rt::guard(&raw mut value_or_63);
            if !StatusOr_CopyableAny::ok(&raw const value_or_63) {
                {
                    rt::temp!(t_1, Status);
                    StatusOr_CopyableAny::status(t_1.p(), &raw mut value_or_63);
                    StatusOr_CopyableAny::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            let mut v = CopyableAny::internal_new_CopyableAny_ref_1c830(OperatorBase_CopyableAny::value(
                &raw mut value_or_63 as *mut OperatorBase_CopyableAny,
            ));
            let _v = rt::guard(&raw mut v);
            if Self::RunFilter(this, &raw const v) {
                StatusOr_CopyableAny::ctor_CopyableAny_0(ret, &raw mut v);
                return;
            }
        }
    }
}

impl FilterImpl_Flags {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_CopyableAny,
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
                StatusOr_CopyableAny::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        {
            let mut seed = rt::room!(optional_CopyableAny);
            DomainBase_FilterImpl_Flags_f0f9::MaybeGetRandomSeed(
                &raw mut seed,
                this as *mut DomainBase_FilterImpl_Flags_f0f9,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_CopyableAny::to_bool(&raw const seed) {
                StatusOr_CopyableAny::ctor_CopyableAny_0(ret, optional_CopyableAny::__Cr_op_deref_0538f(&raw mut seed));
                return;
            }
        }
        loop {
            let mut value_or_63 = rt::room!(StatusOr_CopyableAny);
            Domain_Flags::InitWithTraversalCtx(
                &raw mut value_or_63,
                &raw mut (*this).inner_,
                prng,
                &mut rt::scoped(InitTraversalContext_Domain_Flags::new_FilterImpl_Flags(ctx)).0,
            );
            let _value_or_63 = rt::guard(&raw mut value_or_63);
            if !StatusOr_CopyableAny::ok(&raw const value_or_63) {
                {
                    rt::temp!(t_1, Status);
                    StatusOr_CopyableAny::status(t_1.p(), &raw mut value_or_63);
                    StatusOr_CopyableAny::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            let mut v = CopyableAny::internal_new_CopyableAny_ref_1c830(OperatorBase_CopyableAny::value(
                &raw mut value_or_63 as *mut OperatorBase_CopyableAny,
            ));
            let _v = rt::guard(&raw mut v);
            if Self::RunFilter(this, &raw const v) {
                StatusOr_CopyableAny::ctor_CopyableAny_0(ret, &raw mut v);
                return;
            }
        }
    }
}

impl FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let mut original_val = CopyableAny::internal_new_CopyableAny_ref_11b81(val);
        let _original_val = rt::guard(&raw mut original_val);
        loop {
            Domain_vector_FuzzBinopOp::Mutate(&raw mut (*this).inner_, val, prng, metadata, only_shrink);
            if Self::RunFilter(this, val) {
                return;
            }
            CopyableAny::internal_op_assign_CopyableAny_ref_e5c9b(val, &raw const original_val);
        }
    }
}

impl FilterImpl_Flags {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let mut original_val = CopyableAny::internal_new_CopyableAny_ref_11b81(val);
        let _original_val = rt::guard(&raw mut original_val);
        loop {
            Domain_Flags::Mutate(&raw mut (*this).inner_, val, prng, metadata, only_shrink);
            if Self::RunFilter(this, val) {
                return;
            }
            CopyableAny::internal_op_assign_CopyableAny_ref_e5c9b(val, &raw const original_val);
        }
    }
}

impl FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_FuzzBinopOp, this: *const Self, v: *const CopyableAny) {
        Domain_vector_FuzzBinopOp::GetValue(ret, &raw const (*this).inner_, v);
    }
}

impl FilterImpl_Flags {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const CopyableAny) -> Flags {
        Domain_Flags::GetValue(&raw const (*this).inner_, v)
    }
}

impl FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_CopyableAny, this: *const Self, v: *const vector_FuzzBinopOp) {
        if !__Cr_function_fn_1504a::call(&raw const (*this).predicate_, v) {
            *ret = optional_CopyableAny::new_nullopt_t(nullopt);
            return;
        }
        Domain_vector_FuzzBinopOp::FromValue(ret, &raw const (*this).inner_, v);
    }
}

impl FilterImpl_Flags {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_CopyableAny, this: *const Self, v: *const Flags) {
        if !__Cr_function_fn_34486::call(&raw const (*this).predicate_, v) {
            *ret = optional_CopyableAny::new_nullopt_t(nullopt);
            return;
        }
        Domain_Flags::FromValue(ret, &raw const (*this).inner_, v);
    }
}

impl FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        Domain_vector_FuzzBinopOp::GetPrinter(&raw const (*this).inner_)
    }
}

impl FilterImpl_Flags {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        Domain_Flags::GetPrinter(&raw const (*this).inner_)
    }
}

impl FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_CopyableAny, this: *const Self, obj: *const IRObject) {
        Domain_vector_FuzzBinopOp::ParseCorpus(ret, &raw const (*this).inner_, obj);
    }
}

impl FilterImpl_Flags {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_CopyableAny, this: *const Self, obj: *const IRObject) {
        Domain_Flags::ParseCorpus(ret, &raw const (*this).inner_, obj);
    }
}

impl FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const CopyableAny) {
        Domain_vector_FuzzBinopOp::SerializeCorpus(ret, &raw const (*this).inner_, v);
    }
}

impl FilterImpl_Flags {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const CopyableAny) {
        Domain_Flags::SerializeCorpus(ret, &raw const (*this).inner_, v);
    }
}

impl FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        {
            let mut inner_validate_status = rt::room!(Status);
            Domain_vector_FuzzBinopOp::ValidateCorpusValue(
                &raw mut inner_validate_status,
                &raw const (*this).inner_,
                corpus_value,
            );
            let _inner_validate_status = rt::guard(&raw mut inner_validate_status);
            if !Status::ok(&raw const inner_validate_status) {
                Prefix(
                    ret,
                    &raw const inner_validate_status,
                    string_view {
                        __data_: c"Invalid corpus value for the inner domain in Filter()".as_ptr(),
                        __size_: 53,
                    },
                );
                return;
            }
        }
        if {
            rt::temp!(t_1, vector_FuzzBinopOp);
            Self::GetValue(t_1.p(), this, corpus_value);
            __Cr_function_fn_1504a::call(&raw const (*this).predicate_, t_1.live())
        } {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Value does not match Filter() predicate.".as_ptr(), __size_: 40 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                104,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".as_ptr(),
            ),
        );
    }
}

impl FilterImpl_Flags {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        {
            let mut inner_validate_status = rt::room!(Status);
            Domain_Flags::ValidateCorpusValue(&raw mut inner_validate_status, &raw const (*this).inner_, corpus_value);
            let _inner_validate_status = rt::guard(&raw mut inner_validate_status);
            if !Status::ok(&raw const inner_validate_status) {
                Prefix(
                    ret,
                    &raw const inner_validate_status,
                    string_view {
                        __data_: c"Invalid corpus value for the inner domain in Filter()".as_ptr(),
                        __size_: 53,
                    },
                );
                return;
            }
        }
        if __Cr_function_fn_34486::call(&raw const (*this).predicate_, &Self::GetValue(this, corpus_value)) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Value does not match Filter() predicate.".as_ptr(), __size_: 40 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                104,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".as_ptr(),
            ),
        );
    }
}

impl FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn RunFilter(this: *mut Self, v: *const CopyableAny) -> bool {
        (*this).num_values_ = (*this).num_values_.wrapping_add(1);
        let res: bool = {
            rt::temp!(t_1, vector_FuzzBinopOp);
            Self::GetValue(t_1.p(), this, v);
            __Cr_function_fn_1504a::call(&raw const (*this).predicate_, t_1.live())
        };
        if !res {
            (*this).num_skips_ = (*this).num_skips_.wrapping_add(1);
            {
                rt::temp!(t_2, LogMessageFatal);
                let mut t_4 = rt::room!(FormatSpecTemplate_655355_655355);
                rt::temp!(t_3, string);
                if !((*this).num_skips_ <= 100 || (*this).num_skips_ as f64 <= 0.9 * (*this).num_values_ as f64) {
                    ctor_i8_ptr_i32_i8_ptr(t_2.p(), c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".as_ptr(), 116, c"num_skips_ <= 100 || static_cast<double>(num_skips_) <= .9 * static_cast<double>(num_values_)".as_ptr());
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(LogMessage::op_shl_40(LogMessage::InternalStream(t_2.live() as *mut LogMessage), c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40]), {
                        StrFormat_usize_usize(t_3.p(), {
                            t_4 = FormatSpecTemplate_655355_655355::new(c"\n\n[!] Ineffective use of Filter() detected!\n\nFilter predicate failed on more than 90%% of the samples.\n%d out of %d have failed.\n\nPlease use Filter() only to skip unlikely values. To filter out a significant\nchunk of the input domain, consider defining a custom domain by construction.\nSee more details in the User Guide.\n".as_ptr());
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

impl FilterImpl_Flags {
    #[inline]
    pub unsafe fn RunFilter(this: *mut Self, v: *const CopyableAny) -> bool {
        (*this).num_values_ = (*this).num_values_.wrapping_add(1);
        let res = __Cr_function_fn_34486::call(&raw const (*this).predicate_, &Self::GetValue(this, v));
        if !res {
            (*this).num_skips_ = (*this).num_skips_.wrapping_add(1);
            {
                rt::temp!(t_1, LogMessageFatal);
                let mut t_3 = rt::room!(FormatSpecTemplate_655355_655355);
                rt::temp!(t_2, string);
                if !((*this).num_skips_ <= 100 || (*this).num_skips_ as f64 <= 0.9 * (*this).num_values_ as f64) {
                    ctor_i8_ptr_i32_i8_ptr(t_1.p(), c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".as_ptr(), 116, c"num_skips_ <= 100 || static_cast<double>(num_skips_) <= .9 * static_cast<double>(num_values_)".as_ptr());
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(LogMessage::op_shl_40(LogMessage::InternalStream(t_1.live() as *mut LogMessage), c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40]), {
                        StrFormat_usize_usize(t_2.p(), {
                            t_3 = FormatSpecTemplate_655355_655355::new(c"\n\n[!] Ineffective use of Filter() detected!\n\nFilter predicate failed on more than 90%% of the samples.\n%d out of %d have failed.\n\nPlease use Filter() only to skip unlikely values. To filter out a significant\nchunk of the input domain, consider defining a custom domain by construction.\nSee more details in the User Guide.\n".as_ptr());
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
