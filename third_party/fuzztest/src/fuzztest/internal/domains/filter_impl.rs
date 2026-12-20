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

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::imports::{construct_with_file_and_failure_msg, shl};
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate_2;
use crate::lib::absl::strings::str_format::str_format_3;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::functional::{
    Assign, New, NewCopy, NewCopy_3, NewMove, NewMove_2, __policy_func, __policy_storage, function_3,
};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseCopyableAny, optional_2};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorFuzzBinopOpAllocator, vector};
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, ok_status};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{GetPrinter, GetValue, Init, Mutate};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    FromValue, InitWithTraversalCtx, ValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, GenericPrinter};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseFlags, DomainBaseFuzzBinopOpVectorFilterImpl, ReportBadSeedAndExit,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{Construct, DomainModel};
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
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>: NewCopy_3,
        Domain<T>: ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <DomainBase<FilterImpl<T>, T, CopyableAny>>::construct_copy(
            this as *mut DomainBase<Self, T, CopyableAny>,
            p1 as *const DomainBase<Self, T, CopyableAny>,
        );
        (*this).predicate = <function_3<*const T>>::new_copy(&raw const (*p1).predicate);
        <Domain<T> as ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).inner,
            &raw const (*p1).inner,
        );
        (*this).num_values = (*p1).num_values;
        (*this).num_skips = (*p1).num_skips;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>: NewMove_2,
        Domain<T>: ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        *(this as *mut DomainBase<Self, T, CopyableAny>) =
            <DomainBase<FilterImpl<T>, T, CopyableAny>>::new_move(p1 as *mut DomainBase<Self, T, CopyableAny>);
        (*this).predicate = <function_3<*const T>>::new_move(&raw mut (*p1).predicate);
        <Domain<T> as ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).inner,
            &raw const (*p1).inner,
        );
        (*this).num_values = (*p1).num_values;
        (*this).num_skips = (*p1).num_skips;
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, predicate: *mut function_3<*const T>, inner: *mut Domain<T>)
    where
        DomainModel<Self, T>: rt::Destroy + Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
        __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>: NewMove_2,
        Domain<T>: ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        *(this as *mut DomainBase<Self, T, CopyableAny>) = <DomainBase<FilterImpl<T>, T, CopyableAny>>::new();
        (*this).predicate = <function_3<*const T>>::new_move(predicate);
        <Domain<T> as ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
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
        DomainBase<Self, T, CopyableAny>: ReportBadSeedAndExit<T>,
        Self: ValidateCorpusValue<CopyableAny, (), (), (), (), ()> + RunFilter,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        {
            let mut seed = rt::room!(optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            <DomainBase<FilterImpl<T>, T, CopyableAny>>::maybe_get_random_seed_bit_gen_ref_2::<U, V>(
                &raw mut seed,
                this as *mut DomainBase<Self, T, CopyableAny>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(&raw const seed) {
                *ret = CopyableAny::new_copy(optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut(
                    &raw mut seed,
                ));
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
            let mut seed = rt::room!(optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            <DomainBase<FilterImpl<T>, T, CopyableAny>>::maybe_get_random_seed_bit_gen_ref_2::<U, V>(
                &raw mut seed,
                this as *mut DomainBase<Self, T, CopyableAny>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(&raw const seed) {
                <StatusOr<CopyableAny>>::construct_from_u(
                    ret,
                    optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(&raw mut seed),
                );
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
                    <StatusOr<CopyableAny>>::status_mut(t.p(), &raw mut value_or);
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
    pub unsafe fn from_value<U: Copy, V: Copy>(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        v: *const T,
    ) {
        if !<function_3<*const T>>::call(&raw const (*this).predicate, v) {
            *ret = optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::from_nullopt_t(NULLOPT);
            return;
        }
        Domain::<T>::from_value_2::<U, V>(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> GenericPrinter {
        Domain::<T>::get_printer(&raw const (*this).inner)
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        Domain::<T>::parse_corpus(ret, &raw const (*this).inner, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const CopyableAny) {
        Domain::<T>::serialize_corpus_2(ret, &raw const (*this).inner, v);
    }
}

impl FilterImpl<VectorFuzzBinopOpAllocator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Domain::<VectorFuzzBinopOpAllocator>::destroy(&raw mut (*this).inner);
        <function_3<*const VectorFuzzBinopOpAllocator>>::destroy(&raw mut (*this).predicate);
        DomainBaseFuzzBinopOpVectorFilterImpl::destroy_2(this as *mut DomainBaseFuzzBinopOpVectorFilterImpl);
    }

    #[inline]
    pub unsafe fn get_value(ret: *mut VectorFuzzBinopOpAllocator, this: *const Self, v: *const CopyableAny) {
        Domain::<VectorFuzzBinopOpAllocator>::get_value_copyable_any(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        {
            let mut inner_validate_status = rt::room!(Status);
            Domain::<VectorFuzzBinopOpAllocator>::validate_corpus_value(
                &raw mut inner_validate_status,
                &raw const (*this).inner,
                corpus_value,
            );
            let _inner_validate_status = rt::guard(&raw mut inner_validate_status);
            if !Status::ok(&raw const inner_validate_status) {
                prefix(
                    ret,
                    &raw const inner_validate_status,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Invalid corpus value for the inner domain in Filter()".as_ptr(),
                        __size: 53,
                        _of: std::marker::PhantomData,
                    },
                );
                return;
            }
        }
        if {
            rt::temp!(t, VectorFuzzBinopOpAllocator);
            Self::get_value(t.p(), this, corpus_value);
            <function_3<*const VectorFuzzBinopOpAllocator>>::call(&raw const (*this).predicate, t.live())
        } {
            ok_status(ret);
            return;
        }
        invalid_argument_error(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Value does not match Filter() predicate.".as_ptr(),
                __size: 40,
                _of: std::marker::PhantomData,
            },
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
            rt::temp!(t, VectorFuzzBinopOpAllocator);
            Self::get_value(t.p(), this, v);
            <function_3<*const VectorFuzzBinopOpAllocator>>::call(&raw const (*this).predicate, t.live())
        };
        if !res {
            (*this).num_skips = (*this).num_skips.wrapping_add(1);
            {
                rt::temp!(t, LogMessageFatal);
                let mut t_2 = rt::room!(FormatSpecTemplate_2<655355, 655355>);
                rt::temp!(t_3, basic_string<i8>);
                if !((*this).num_skips <= 100 || (*this).num_skips as f64 <= 0.9 * (*this).num_values as f64) {
                    construct_with_file_and_failure_msg(t.p(), c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".as_ptr(), 116, c"num_skips_ <= 100 || static_cast<double>(num_skips_) <= .9 * static_cast<double>(num_values_)".as_ptr());
                    rt::zeroed!(Voidify).and(shl(LogMessage::shl_i8::<40>(LogMessage::internal_stream(t.live() as *mut LogMessage), rt::literal(b"[Failed precondition] Incorrect usage: \0")), {
                        str_format_3::<655355, 655355, usize, usize>(t_3.p(), {
                            t_2 = FormatSpecTemplate_2::<655355, 655355>::new(c"\n\n[!] Ineffective use of Filter() detected!\n\nFilter predicate failed on more than 90%% of the samples.\n%d out of %d have failed.\n\nPlease use Filter() only to skip unlikely values. To filter out a significant\nchunk of the input domain, consider defining a custom domain by construction.\nSee more details in the User Guide.\n".as_ptr());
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

impl FilterImpl<FlagsPropertyHandlerFlags> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Domain::<FlagsPropertyHandlerFlags>::destroy_2(&raw mut (*this).inner);
        <function_3<*const FlagsPropertyHandlerFlags>>::destroy(&raw mut (*this).predicate);
        DomainBaseFlags::destroy_2(this as *mut DomainBaseFlags);
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, v: *const CopyableAny) -> FlagsPropertyHandlerFlags {
        Domain::<FlagsPropertyHandlerFlags>::get_value_copyable_any_2(&raw const (*this).inner, v)
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        {
            let mut inner_validate_status = rt::room!(Status);
            Domain::<FlagsPropertyHandlerFlags>::validate_corpus_value(
                &raw mut inner_validate_status,
                &raw const (*this).inner,
                corpus_value,
            );
            let _inner_validate_status = rt::guard(&raw mut inner_validate_status);
            if !Status::ok(&raw const inner_validate_status) {
                prefix(
                    ret,
                    &raw const inner_validate_status,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Invalid corpus value for the inner domain in Filter()".as_ptr(),
                        __size: 53,
                        _of: std::marker::PhantomData,
                    },
                );
                return;
            }
        }
        if <function_3<*const FlagsPropertyHandlerFlags>>::call(
            &raw const (*this).predicate,
            &Self::get_value(this, corpus_value),
        ) {
            ok_status(ret);
            return;
        }
        invalid_argument_error(
            ret,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Value does not match Filter() predicate.".as_ptr(),
                __size: 40,
                _of: std::marker::PhantomData,
            },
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
        let res = <function_3<*const FlagsPropertyHandlerFlags>>::call(
            &raw const (*this).predicate,
            &Self::get_value(this, v),
        );
        if !res {
            (*this).num_skips = (*this).num_skips.wrapping_add(1);
            {
                rt::temp!(t, LogMessageFatal);
                let mut t_3 = rt::room!(FormatSpecTemplate_2<655355, 655355>);
                rt::temp!(t_2, basic_string<i8>);
                if !((*this).num_skips <= 100 || (*this).num_skips as f64 <= 0.9 * (*this).num_values as f64) {
                    construct_with_file_and_failure_msg(t.p(), c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".as_ptr(), 116, c"num_skips_ <= 100 || static_cast<double>(num_skips_) <= .9 * static_cast<double>(num_values_)".as_ptr());
                    rt::zeroed!(Voidify).and(shl(LogMessage::shl_i8::<40>(LogMessage::internal_stream(t.live() as *mut LogMessage), rt::literal(b"[Failed precondition] Incorrect usage: \0")), {
                        str_format_3::<655355, 655355, usize, usize>(t_2.p(), {
                            t_3 = FormatSpecTemplate_2::<655355, 655355>::new(c"\n\n[!] Ineffective use of Filter() detected!\n\nFilter predicate failed on more than 90%% of the samples.\n%d out of %d have failed.\n\nPlease use Filter() only to skip unlikely values. To filter out a significant\nchunk of the input domain, consider defining a custom domain by construction.\nSee more details in the User Guide.\n".as_ptr());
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

impl<T: Copy> ConstructCopy<*mut FilterImpl<T>, 0, (), (), (), (), (), (), (), (), (), (), 0> for FilterImpl<T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>: NewMove_2,
    Domain<T>: ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { FilterImpl::<T>::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for FilterImpl<VectorFuzzBinopOpAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FilterImpl::<VectorFuzzBinopOpAllocator>::destroy(this) }
}

impl rt::Destroy for FilterImpl<VectorFuzzBinopOpAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilterImpl<VectorFuzzBinopOpAllocator>) {
        FilterImpl::<VectorFuzzBinopOpAllocator>::destroy(this)
    }
}

impl rt::Destroy for FilterImpl<FlagsPropertyHandlerFlags> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilterImpl<FlagsPropertyHandlerFlags>) {
        FilterImpl::<FlagsPropertyHandlerFlags>::destroy(this)
    }
}

impl<T: Copy, U: Copy, V: Copy> Init<CopyableAny, U, V> for FilterImpl<T>
where
    vector<T, allocator<T>>: rt::Destroy,
    DomainBase<Self, T, CopyableAny>: ReportBadSeedAndExit<T>,
    Self: ValidateCorpusValue<CopyableAny, (), (), (), (), ()> + RunFilter,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        FilterImpl::<T>::init::<U, V>(ret, this, prng)
    }
}

impl<T: Copy, U: Copy, V: Copy> InitWithTraversalCtx<CopyableAny, U, V> for FilterImpl<T>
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

impl<T: Copy> Mutate<CopyableAny, (), (), (), ()> for FilterImpl<T>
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

impl GetValue<VectorFuzzBinopOpAllocator, CopyableAny, ()> for FilterImpl<VectorFuzzBinopOpAllocator> {
    #[inline(always)]
    unsafe fn get_value(ret: *mut VectorFuzzBinopOpAllocator, this: *const Self, v: *const CopyableAny) {
        FilterImpl::<VectorFuzzBinopOpAllocator>::get_value(ret, this, v)
    }
}

impl aggregate_of_impl::GetValue<CopyableAny, FlagsPropertyHandlerFlags, ()> for FilterImpl<FlagsPropertyHandlerFlags> {
    #[inline(always)]
    unsafe fn get_value(this: *const Self, v: *const CopyableAny) -> FlagsPropertyHandlerFlags {
        FilterImpl::<FlagsPropertyHandlerFlags>::get_value(this, v)
    }
}

impl<T: Copy, U: Copy, V: Copy> FromValue<CopyableAny, OptionalMoveBaseCopyableAny, T, U, V, (), (), ()>
    for FilterImpl<T>
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<CopyableAny, OptionalMoveBaseCopyableAny>,
        this: *const Self,
        v: *const T,
    ) {
        FilterImpl::<T>::from_value::<U, V>(ret, this, v)
    }
}

impl<T: Copy> GetPrinter<GenericPrinter> for FilterImpl<T> {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> GenericPrinter { FilterImpl::<T>::get_printer(this) }
}

impl ValidateCorpusValue<CopyableAny, (), (), (), (), ()> for FilterImpl<VectorFuzzBinopOpAllocator> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        FilterImpl::<VectorFuzzBinopOpAllocator>::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<CopyableAny, (), (), (), (), ()> for FilterImpl<FlagsPropertyHandlerFlags> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        FilterImpl::<FlagsPropertyHandlerFlags>::validate_corpus_value(ret, this, corpus_value)
    }
}

pub trait RunFilter: Sized {
    unsafe fn run_filter(this: *mut Self, v: *const CopyableAny) -> bool;
}

impl RunFilter for FilterImpl<VectorFuzzBinopOpAllocator> {
    #[inline(always)]
    unsafe fn run_filter(this: *mut Self, v: *const CopyableAny) -> bool {
        FilterImpl::<VectorFuzzBinopOpAllocator>::run_filter(this, v)
    }
}

impl RunFilter for FilterImpl<FlagsPropertyHandlerFlags> {
    #[inline(always)]
    unsafe fn run_filter(this: *mut Self, v: *const CopyableAny) -> bool {
        FilterImpl::<FlagsPropertyHandlerFlags>::run_filter(this, v)
    }
}
