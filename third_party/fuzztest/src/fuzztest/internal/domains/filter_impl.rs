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

use crate::imports::{construct_with_file_and_failure_msg, shl};
use crate::include::v8_maybe::Destroy;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate2;
use crate::lib::absl::strings::str_format::str_format_3;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::functional::{
    Assign, New, NewCopy, NewCopy_3, NewMove, NewMove_2, __policy_func, __policy_storage, function_3,
};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalCopyableAny};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::heap::memory_pool::ConstructMove;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, ok_status};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    FromValue, GetValue, InitWithTraversalCtxValue, Mutate, ValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::Init;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, GenericPrinter};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    Construct, DomainBase, DomainBaseFuzzBinopOpFilterImpl, ReportBadSeedAndExit,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel, GetPrinter, ParseCorpus_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext, TraversalContext,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterImpl<T> {
    pub base: DomainBase<FilterImpl<T>, T, CopyableAny>,
    pub predicate: function_3<*const T>,
    pub inner: Domain<T>,
    pub num_values: usize,
    pub num_skips: usize,
}

impl<T: Copy> FilterImpl<T> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>: NewCopy_3,
        Domain<T>: ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        *(this as *mut DomainBase<Self, T, CopyableAny>) =
            <DomainBase<FilterImpl<T>, T, CopyableAny>>::new_copy(other as *const DomainBase<Self, T, CopyableAny>);
        (*this).predicate = <function_3<*const T>>::new_copy(&raw const (*other).predicate);
        <Domain<T> as ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            &raw mut (*this).inner,
            &raw const (*other).inner,
        );
        (*this).num_values = (*other).num_values;
        (*this).num_skips = (*other).num_skips;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>: NewMove_2,
        Domain<T>: ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        *(this as *mut DomainBase<Self, T, CopyableAny>) =
            <DomainBase<FilterImpl<T>, T, CopyableAny>>::new_move(other as *mut DomainBase<Self, T, CopyableAny>);
        (*this).predicate = <function_3<*const T>>::new_move(&raw mut (*other).predicate);
        <Domain<T> as ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            &raw mut (*this).inner,
            &raw const (*other).inner,
        );
        (*this).num_values = (*other).num_values;
        (*this).num_skips = (*other).num_skips;
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, predicate: *mut function_3<*const T>, inner: *mut Domain<T>)
    where
        DomainModel<Self, T>: rt::Destroy + Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
        __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>: NewMove_2,
        Domain<T>: ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        *(this as *mut DomainBase<Self, T, CopyableAny>) = <DomainBase<FilterImpl<T>, T, CopyableAny>>::new();
        (*this).predicate = <function_3<*const T>>::new_move(predicate);
        <Domain<T> as ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            &raw mut (*this).inner,
            inner,
        );
        (*this).num_values = 0;
        (*this).num_skips = 0;
    }

    #[inline]
    pub unsafe fn init<U: Copy, V: Copy>(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef)
    where
        vector<T, allocator<T>>: rt::Destroy,
        Self: RunFilter + ValidateCorpusValue<CopyableAny, (), (), (), (), ()>,
        DomainBase<Self, T, CopyableAny>: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        {
            let mut seed = rt::room!(OptionalCopyableAny);
            <DomainBase<FilterImpl<T>, T, CopyableAny>>::maybe_get_random_seed::<U, V>(
                &raw mut seed,
                this as *mut DomainBase<Self, T, CopyableAny>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalCopyableAny::to_bool(&raw const seed) {
                *ret = CopyableAny::new_copy(OptionalCopyableAny::deref_mut(&raw mut seed));
                return;
            }
        }
        loop {
            Domain::<T>::init(ret, &raw mut (*this).inner, prng);
            let _v = rt::guard(ret);
            if <Self as RunFilter>::run_filter(this, ret) {
                core::mem::forget(_v);
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx<U: Copy, V: Copy>(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) where
        InitTraversalContext<Domain<T>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        Self: RunFilter + ValidateCorpusValue<CopyableAny, (), (), (), (), ()>,
        DomainBase<Self, T, CopyableAny>: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<FilterImpl<T>>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<CopyableAny>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        {
            let mut seed = rt::room!(OptionalCopyableAny);
            <DomainBase<FilterImpl<T>, T, CopyableAny>>::maybe_get_random_seed::<U, V>(
                &raw mut seed,
                this as *mut DomainBase<Self, T, CopyableAny>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalCopyableAny::to_bool(&raw const seed) {
                <StatusOr<CopyableAny>>::construct_from_u(ret, OptionalCopyableAny::deref_move(&raw mut seed));
                return;
            }
        }
        loop {
            let mut value_or = rt::room!(StatusOr<CopyableAny>);
            Domain::<T>::init_with_traversal_ctx(
                &raw mut value_or,
                &raw mut (*this).inner,
                prng,
                &mut rt::scoped(InitTraversalContext::<Domain<T>>::new::<FilterImpl<T>>(ctx)).0,
            );
            let _value_or = rt::guard(&raw mut value_or);
            if !<StatusOr<CopyableAny>>::ok(&raw const value_or) {
                {
                    rt::temp!(t, Status);
                    <StatusOr<CopyableAny>>::status_move(t.p(), &raw mut value_or);
                    <StatusOr<CopyableAny>>::construct_from_status(ret, t.live());
                }
                return;
            }
            rt::scoped!(
                CopyableAny,
                v = CopyableAny::new_move(OperatorBase::<CopyableAny>::value(
                    &raw mut value_or as *mut OperatorBase<CopyableAny>
                ))
            );
            if <Self as RunFilter>::run_filter(this, &raw const v) {
                <StatusOr<CopyableAny>>::construct_from_u(ret, &raw mut v);
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) where
        Self: RunFilter,
    {
        rt::scoped!(CopyableAny, original_val = CopyableAny::new_copy(val));
        loop {
            Domain::<T>::mutate(&raw mut (*this).inner, val, prng, metadata, only_shrink);
            if <Self as RunFilter>::run_filter(this, val) {
                return;
            }
            CopyableAny::assign(val, &raw const original_val);
        }
    }

    #[inline]
    pub unsafe fn from_value<U: Copy, V: Copy>(ret: *mut OptionalCopyableAny, this: *const Self, v: *const T) {
        if !<function_3<*const T>>::call(&raw const (*this).predicate, v) {
            *ret = OptionalCopyableAny::from_nullopt_t(NULLOPT);
            return;
        }
        Domain::<T>::from_value_2::<U, V>(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> GenericPrinter {
        Domain::<T>::get_printer(&raw const (*this).inner)
    }

    #[inline]
    pub unsafe fn parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) {
        Domain::<T>::parse_corpus_2(ret, &raw const (*this).inner, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const CopyableAny) {
        Domain::<T>::serialize_corpus_2(ret, &raw const (*this).inner, v);
    }
}

impl FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Domain::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::destroy(&raw mut (*this).inner);
        <function_3<*const vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>::destroy(&raw mut (*this).predicate);
        DomainBaseFuzzBinopOpFilterImpl::destroy_2(this as *mut DomainBaseFuzzBinopOpFilterImpl);
    }

    #[inline]
    pub unsafe fn get_value(
        ret: *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
        this: *const Self,
        v: *const CopyableAny,
    ) {
        Domain::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::get_value_copyable_any(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        {
            let mut inner_validate_status = rt::room!(Status);
            Domain::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::validate_corpus_value(
                &raw mut inner_validate_status,
                &raw const (*this).inner,
                corpus_value,
            );
            let _inner_validate_status = rt::guard(&raw mut inner_validate_status);
            if !Status::ok(&raw const inner_validate_status) {
                prefix(
                    ret,
                    &raw const inner_validate_status,
                    string_view::of(c"Invalid corpus value for the inner domain in Filter()"),
                );
                return;
            }
        }
        if {
            rt::temp!(t, vector<FuzzBinopOp, allocator<FuzzBinopOp>>);
            Self::get_value(t.p(), this, corpus_value);
            <function_3<*const vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>::call(
                &raw const (*this).predicate,
                t.live(),
            )
        } {
            ok_status(ret);
            return;
        }
        invalid_argument_error(
            ret,
            string_view::of(c"Value does not match Filter() predicate."),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                104,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".as_ptr(),
            ),
        );
    }

    #[inline]
    pub unsafe fn run_filter(this: *mut Self, v: *const CopyableAny) -> bool {
        (*this).num_values = (*this).num_values.wrapping_add(1);
        let res: bool = {
            rt::temp!(t, vector<FuzzBinopOp, allocator<FuzzBinopOp>>);
            Self::get_value(t.p(), this, v);
            <function_3<*const vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>::call(
                &raw const (*this).predicate,
                t.live(),
            )
        };
        if !res {
            (*this).num_skips = (*this).num_skips.wrapping_add(1);
            {
                rt::temp!(t, LogMessageFatal);
                let mut t_2 = rt::room!(FormatSpecTemplate2<655355, 655355>);
                rt::temp!(t_3, string);
                if !((*this).num_skips <= 100 || (*this).num_skips as f64 <= 0.9 * (*this).num_values as f64) {
                    construct_with_file_and_failure_msg(t.p(), c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".as_ptr(), 116, c"num_skips_ <= 100 || static_cast<double>(num_skips_) <= .9 * static_cast<double>(num_values_)".as_ptr());
                    rt::zeroed!(Voidify).and(shl(LogMessage::shl_i8::<40>(LogMessage::internal_stream(t.live() as *mut LogMessage), rt::literal(b"[Failed precondition] Incorrect usage: \0")), {
                        str_format_3::<655355, 655355, usize, usize>(t_3.p(), {
                            t_2 = FormatSpecTemplate2::<655355, 655355>::new(c"\n\n[!] Ineffective use of Filter() detected!\n\nFilter predicate failed on more than 90%% of the samples.\n%d out of %d have failed.\n\nPlease use Filter() only to skip unlikely values. To filter out a significant\nchunk of the input domain, consider defining a custom domain by construction.\nSee more details in the User Guide.\n".as_ptr());
                            &raw const t_2
                        }, &raw const (*this).num_skips, &raw const (*this).num_values);
                        t_3.live()
                    }));
                }
            }
        }
        res
    }
}

impl FilterImpl<Flags<i32, i32, i32>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Domain::<Flags<i32, i32, i32>>::destroy_2(&raw mut (*this).inner);
        <function_3<*const Flags<i32, i32, i32>>>::destroy(&raw mut (*this).predicate);
        <DomainBase<FilterImpl<Flags<i32, i32, i32>>, Flags<i32, i32, i32>, CopyableAny>>::destroy_2(
            this as *mut DomainBase<FilterImpl<Flags<i32, i32, i32>>, Flags<i32, i32, i32>, CopyableAny>,
        );
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, v: *const CopyableAny) -> Flags<i32, i32, i32> {
        Domain::<Flags<i32, i32, i32>>::get_value_copyable_any_2(&raw const (*this).inner, v)
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        {
            let mut inner_validate_status = rt::room!(Status);
            Domain::<Flags<i32, i32, i32>>::validate_corpus_value(
                &raw mut inner_validate_status,
                &raw const (*this).inner,
                corpus_value,
            );
            let _inner_validate_status = rt::guard(&raw mut inner_validate_status);
            if !Status::ok(&raw const inner_validate_status) {
                prefix(
                    ret,
                    &raw const inner_validate_status,
                    string_view::of(c"Invalid corpus value for the inner domain in Filter()"),
                );
                return;
            }
        }
        if <function_3<*const Flags<i32, i32, i32>>>::call(
            &raw const (*this).predicate,
            &Self::get_value(this, corpus_value),
        ) {
            ok_status(ret);
            return;
        }
        invalid_argument_error(
            ret,
            string_view::of(c"Value does not match Filter() predicate."),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                104,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".as_ptr(),
            ),
        );
    }

    #[inline]
    pub unsafe fn run_filter(this: *mut Self, v: *const CopyableAny) -> bool {
        (*this).num_values = (*this).num_values.wrapping_add(1);
        let res =
            <function_3<*const Flags<i32, i32, i32>>>::call(&raw const (*this).predicate, &Self::get_value(this, v));
        if !res {
            (*this).num_skips = (*this).num_skips.wrapping_add(1);
            {
                rt::temp!(t, LogMessageFatal);
                let mut t_3 = rt::room!(FormatSpecTemplate2<655355, 655355>);
                rt::temp!(t_2, string);
                if !((*this).num_skips <= 100 || (*this).num_skips as f64 <= 0.9 * (*this).num_values as f64) {
                    construct_with_file_and_failure_msg(t.p(), c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".as_ptr(), 116, c"num_skips_ <= 100 || static_cast<double>(num_skips_) <= .9 * static_cast<double>(num_values_)".as_ptr());
                    rt::zeroed!(Voidify).and(shl(LogMessage::shl_i8::<40>(LogMessage::internal_stream(t.live() as *mut LogMessage), rt::literal(b"[Failed precondition] Incorrect usage: \0")), {
                        str_format_3::<655355, 655355, usize, usize>(t_2.p(), {
                            t_3 = FormatSpecTemplate2::<655355, 655355>::new(c"\n\n[!] Ineffective use of Filter() detected!\n\nFilter predicate failed on more than 90%% of the samples.\n%d out of %d have failed.\n\nPlease use Filter() only to skip unlikely values. To filter out a significant\nchunk of the input domain, consider defining a custom domain by construction.\nSee more details in the User Guide.\n".as_ptr());
                            &raw const t_3
                        }, &raw const (*this).num_skips, &raw const (*this).num_values);
                        t_2.live()
                    }));
                }
            }
        }
        res
    }
}

rt::forward!(FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>> as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::destroy);

impl rt::Destroy for FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>) {
        FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::destroy(this)
    }
}

impl rt::Destroy for FilterImpl<Flags<i32, i32, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilterImpl<Flags<i32, i32, i32>>) { FilterImpl::<Flags<i32, i32, i32>>::destroy(this) }
}

pub trait RunFilter: Sized {
    unsafe fn run_filter(this: *mut Self, v: *const CopyableAny) -> bool;
}

impl<T: Copy, U: Copy, V: Copy> Init<CopyableAny, U, V> for FilterImpl<T>
where
    vector<T, allocator<T>>: rt::Destroy,
    Self: RunFilter + ValidateCorpusValue<CopyableAny, (), (), (), (), ()>,
    DomainBase<Self, T, CopyableAny>: ReportBadSeedAndExit<T>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        FilterImpl::<T>::init::<U, V>(ret, this, prng)
    }
}

impl<T: Copy, U: Copy, V: Copy> InitWithTraversalCtxValue<CopyableAny, U, V> for FilterImpl<T>
where
    InitTraversalContext<Domain<T>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    Self: RunFilter + ValidateCorpusValue<CopyableAny, (), (), (), (), ()>,
    DomainBase<Self, T, CopyableAny>: ReportBadSeedAndExit<T>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<CopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<FilterImpl<T>>,
    ) {
        FilterImpl::<T>::init_with_traversal_ctx::<U, V>(ret, this, prng, ctx)
    }
}

impl<T: Copy> Mutate<CopyableAny, (), (), (), (), false> for FilterImpl<T>
where
    Self: RunFilter,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        FilterImpl::<T>::mutate(this, val, prng, metadata, only_shrink)
    }
}

rt::forward!(FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>> as GetValue<vector<FuzzBinopOp, allocator<FuzzBinopOp>>, CopyableAny, ()>: get_value(ret: *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>, this: *const Self, v: *const CopyableAny) = FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::get_value);
rt::forward!(FilterImpl<Flags<i32, i32, i32>> as container_of_impl::GetValue<CopyableAny, Flags<i32, i32, i32>, ()>: get_value(this: *const Self, v: *const CopyableAny) -> Flags<i32, i32, i32> = FilterImpl::<Flags<i32, i32, i32>>::get_value);

impl<T: Copy, U: Copy, V: Copy> FromValue<CopyableAny, T, U, V, (), (), ()> for FilterImpl<T> {
    #[inline(always)]
    unsafe fn from_value(ret: *mut OptionalCopyableAny, this: *const Self, v: *const T) {
        FilterImpl::<T>::from_value::<U, V>(ret, this, v)
    }
}

impl<T: Copy> GetPrinter<GenericPrinter> for FilterImpl<T> {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> GenericPrinter { FilterImpl::<T>::get_printer(this) }
}

impl<T: Copy> ParseCorpus_2 for FilterImpl<T> {
    #[inline(always)]
    unsafe fn parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) {
        FilterImpl::<T>::parse_corpus(ret, this, obj)
    }
}

rt::forward!(FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>> as ValidateCorpusValue<CopyableAny, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) = FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::validate_corpus_value);
rt::forward!(FilterImpl<Flags<i32, i32, i32>> as ValidateCorpusValue<CopyableAny, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) = FilterImpl::<Flags<i32, i32, i32>>::validate_corpus_value);
rt::forward!(FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>> as RunFilter: run_filter(this: *mut Self, v: *const CopyableAny) -> bool = FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::run_filter);
rt::forward!(FilterImpl<Flags<i32, i32, i32>> as RunFilter: run_filter(this: *mut Self, v: *const CopyableAny) -> bool = FilterImpl::<Flags<i32, i32, i32>>::run_filter);
