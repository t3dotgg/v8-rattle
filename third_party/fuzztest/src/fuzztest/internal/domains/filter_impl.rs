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
use crate::lib::functional;
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate2;
use crate::lib::absl::strings::str_format::str_format_with_2_args;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::functional::{
    Destroy_2, New, NewCopy, NewCopy_3, NewMove, NewMove_2, __policy_func, __policy_storage, function_2,
};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalCopyableAny};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, ok_status};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::common::fuzztest_status_macros::fuzztest_return_if_not_ok;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::Destroy;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Assign, Domain, GenericPrinter};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    Construct, DomainBase, HasProbabilityToReturnSeed_9, ValidateCorpusValueCopyableAny,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::DomainModel;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::InitTraversalContext;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterImpl<T> {
    pub base: DomainBase<FilterImpl<T>, T, CopyableAny>,
    pub predicate: function_2<*const T>,
    pub inner: Domain<T>,
    pub num_values: usize,
    pub num_skips: usize,
}

rt::derives!([T: Copy] FilterImpl<T>, base: DomainBase<FilterImpl<T>, T, CopyableAny>);

impl<T: Copy> FilterImpl<T> {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>: NewMove_2,
        Domain<T>: Assign<(), (), (), (), (), (), (), (), (), ()>,
    {
        *self.p().cast::<DomainBase<Self, T, CopyableAny>>().m() =
            <DomainBase<FilterImpl<T>, T, CopyableAny>>::new_move(other.cast());
        self.m().predicate = <function_2<*const T>>::new_move(other.predicate.p());
        self.inner.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(other.inner.p());
        self.m().num_values = other.num_values;
        self.m().num_skips = other.num_skips;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>: NewCopy_3,
        Domain<T>: Assign<(), (), (), (), (), (), (), (), (), ()>,
    {
        *self.p().cast::<DomainBase<Self, T, CopyableAny>>().m() =
            <DomainBase<FilterImpl<T>, T, CopyableAny>>::new_copy(other.cast());
        self.m().predicate = <function_2<*const T>>::new_copy(other.predicate.p());
        self.inner.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(other.inner.p());
        self.m().num_values = other.num_values;
        self.m().num_skips = other.num_skips;
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        Domain<T>: Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>: Destroy_2,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        <Domain<T> as Destroy>::destroy(&self.inner);
        self.predicate.destroy();
        <DomainBase<FilterImpl<T>, T, CopyableAny>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, predicate: Ptr<function_2<*const T>>, inner: Ptr<Domain<T>>)
    where
        DomainModel<Self, T>: rt::Destroy + Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
        __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>: NewMove_2,
        Domain<T>: Assign<(), (), (), (), (), (), (), (), (), ()>,
    {
        *self.p().cast::<DomainBase<Self, T, CopyableAny>>().m() = <DomainBase<FilterImpl<T>, T, CopyableAny>>::new();
        self.m().predicate = <function_2<*const T>>::new_move(predicate);
        self.inner.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner);
        self.m().num_values = 0;
        self.m().num_skips = 0;
    }

    #[inline]
    pub unsafe fn init<U: Copy, V: Copy>(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        vector<T, allocator<T>>: rt::Destroy,
        Self: ValidateCorpusValueCopyableAny + HasProbabilityToReturnSeed_9 + RunFilter,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Assign,
    {
        {
            rt::object!(OptionalCopyableAny, mut seed = self.maybe_get_random_seed_bit_gen_ref_6::<U, V>(prng));
            if seed.to_bool() {
                *ret.m() = CopyableAny::new_copy(seed.deref_mut());
                return;
            }
        }
        loop {
            self.inner.init(ret, prng);
            let _v = rt::guard(ret);
            if <Self as RunFilter>::run_filter(self, ret) {
                core::mem::forget(_v);
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx<U: Copy, V: Copy>(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        InitTraversalContext<Domain<T>>: rt::Destroy,
        Self: ValidateCorpusValueCopyableAny + HasProbabilityToReturnSeed_9 + RunFilter,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Assign,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        {
            rt::object!(OptionalCopyableAny, mut seed = self.maybe_get_random_seed_bit_gen_ref_6::<U, V>(prng));
            if seed.to_bool() {
                ret.construct_from_value(seed.deref_move());
                return;
            }
        }
        loop {
            rt::object!(StatusOr<CopyableAny>, mut value_or = self.inner.init_with_traversal_ctx_2(prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Domain<T>>::new(ctx)).0)));
            if !value_or.ok() {
                {
                    rt::object!(Status, t = value_or.status_move());
                    ret.construct_from_status(t);
                }
                return;
            }
            rt::scoped!(
                CopyableAny,
                v = CopyableAny::new_move(value_or.p().cast::<OperatorBase<CopyableAny>>().value())
            );
            if <Self as RunFilter>::run_filter(self, v.p()) {
                ret.construct_from_value(v.p());
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        Self: RunFilter,
    {
        rt::scoped!(CopyableAny, original_val = CopyableAny::new_copy(val));
        loop {
            self.inner.mutate(val, prng, metadata, only_shrink);
            if <Self as RunFilter>::run_filter(self, val) {
                return;
            }
            val.assign(original_val.p());
        }
    }

    #[inline]
    pub unsafe fn from_value<U: Copy, V: Copy>(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<T>) {
        if !self.predicate.call_2::<_, bool>(v) {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
            return;
        }
        self.inner.from_value_2::<U, V>(ret, v);
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> GenericPrinter { self.inner.get_printer() }

    #[inline]
    pub unsafe fn parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        self.inner.parse_corpus(ret, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>) {
        self.inner.serialize_corpus_2(ret, v);
    }
}

impl FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>> {
    #[inline]
    pub unsafe fn get_value(&self, ret: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, v: Ptr<CopyableAny>) {
        self.inner.get_value_copyable_any(ret, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) {
        {
            rt::object!(Status, mut inner_validate_status = self.inner.validate_corpus_value_2(corpus_value));
            if !inner_validate_status.ok() {
                prefix(
                    ret,
                    inner_validate_status.p(),
                    string_view::of(c"Invalid corpus value for the inner domain in Filter()"),
                );
                return;
            }
        }
        if {
            rt::object!(vector<FuzzBinopOp, allocator<FuzzBinopOp>>, t = self.get_value(corpus_value));
            self.predicate.call_2::<_, bool>(t)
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
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".p(),
            ),
        );
    }

    #[inline]
    pub unsafe fn run_filter(&self, v: Ptr<CopyableAny>) -> bool {
        self.m().num_values = self.num_values.wrapping_add(1);
        let res: bool = {
            rt::object!(vector<FuzzBinopOp, allocator<FuzzBinopOp>>, t = self.get_value(v));
            self.predicate.call_2::<_, bool>(t)
        };
        if !res {
            self.m().num_skips = self.num_skips.wrapping_add(1);
            let mut t = rt::room!(FormatSpecTemplate2<655355, 655355>);
            if !(self.num_skips <= 100 || self.num_skips as f64 <= 0.9 * self.num_values as f64) {
                rt::temp!(t_2, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t_2.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".as_ptr(),
                    116,
                    c"num_skips_ <= 100 || static_cast<double>(num_skips_) <= .9 * static_cast<double>(num_values_)"
                        .as_ptr(),
                );
                let a = t_2
                    .live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .raw();
                t = FormatSpecTemplate2::<655355, 655355>::new(c"\n\n[!] Ineffective use of Filter() detected!\n\nFilter predicate failed on more than 90%% of the samples.\n%d out of %d have failed.\n\nPlease use Filter() only to skip unlikely values. To filter out a significant\nchunk of the input domain, consider defining a custom domain by construction.\nSee more details in the User Guide.\n".p());
                rt::object!(
                    string,
                    t_3 = str_format_with_2_args::<usize, usize, 655355, 655355>(
                        t.p(),
                        self.num_skips.p(),
                        self.num_values.p()
                    )
                );
                rt::zeroed!(Voidify).and(Ptr::new(shl(a, t_3.raw())));
            }
        }
        res
    }
}

impl FilterImpl<Flags<i32, i32, i32>> {
    #[inline]
    pub unsafe fn get_value(&self, v: Ptr<CopyableAny>) -> Flags<i32, i32, i32> {
        self.inner.get_value_copyable_any_2(v)
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) {
        {
            rt::object!(Status, mut inner_validate_status = self.inner.validate_corpus_value_2(corpus_value));
            if !inner_validate_status.ok() {
                prefix(
                    ret,
                    inner_validate_status.p(),
                    string_view::of(c"Invalid corpus value for the inner domain in Filter()"),
                );
                return;
            }
        }
        if self.predicate.call_2::<Ptr<Flags<i32, i32, i32>>, bool>(Ptr::to(&mut self.get_value(corpus_value))) {
            ok_status(ret);
            return;
        }
        invalid_argument_error(
            ret,
            string_view::of(c"Value does not match Filter() predicate."),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                104,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".p(),
            ),
        );
    }

    #[inline]
    pub unsafe fn run_filter(&self, v: Ptr<CopyableAny>) -> bool {
        self.m().num_values = self.num_values.wrapping_add(1);
        let res = self.predicate.call_2::<Ptr<Flags<i32, i32, i32>>, bool>(Ptr::to(&mut self.get_value(v)));
        if !res {
            self.m().num_skips = self.num_skips.wrapping_add(1);
            let mut t = rt::room!(FormatSpecTemplate2<655355, 655355>);
            if !(self.num_skips <= 100 || self.num_skips as f64 <= 0.9 * self.num_values as f64) {
                rt::temp!(t_3, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t_3.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/filter_impl.h".as_ptr(),
                    116,
                    c"num_skips_ <= 100 || static_cast<double>(num_skips_) <= .9 * static_cast<double>(num_values_)"
                        .as_ptr(),
                );
                let a = t_3
                    .live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .raw();
                t = FormatSpecTemplate2::<655355, 655355>::new(c"\n\n[!] Ineffective use of Filter() detected!\n\nFilter predicate failed on more than 90%% of the samples.\n%d out of %d have failed.\n\nPlease use Filter() only to skip unlikely values. To filter out a significant\nchunk of the input domain, consider defining a custom domain by construction.\nSee more details in the User Guide.\n".p());
                rt::object!(
                    string,
                    t_2 = str_format_with_2_args::<usize, usize, 655355, 655355>(
                        t.p(),
                        self.num_skips.p(),
                        self.num_values.p()
                    )
                );
                rt::zeroed!(Voidify).and(Ptr::new(shl(a, t_2.raw())));
            }
        }
        res
    }
}

impl<T: Copy> rt::Destroy for FilterImpl<T>
where
    Domain<T>: Destroy,
    __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>: Destroy_2,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut FilterImpl<T>) { FilterImpl::<T>::destroy(&*this) }
}

pub trait RunFilter: Sized {
    unsafe fn run_filter(&self, v: Ptr<CopyableAny>) -> bool;
}

rt::forward!(FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>> as ValidateCorpusValueCopyableAny: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) = Self::validate_corpus_value);
rt::forward!(FilterImpl<Flags<i32, i32, i32>> as ValidateCorpusValueCopyableAny: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) = Self::validate_corpus_value);
rt::forward!(FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>> as RunFilter: run_filter(&self, v: Ptr<CopyableAny>) -> bool = Self::run_filter);
rt::forward!(FilterImpl<Flags<i32, i32, i32>> as RunFilter: run_filter(&self, v: Ptr<CopyableAny>) -> bool = Self::run_filter);
