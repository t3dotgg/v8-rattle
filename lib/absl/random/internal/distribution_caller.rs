//
// Copyright 2018 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/random/internal/distribution_caller.h

use std::marker::PhantomData;
use crate::lib::tuple;
use crate::lib::absl::base::fast_type_id::{
    fast_type_id_fn, fast_type_id_fn_105, fast_type_id_fn_106, fast_type_id_fn_107, fast_type_id_fn_14,
    fast_type_id_fn_15, fast_type_id_fn_17, fast_type_id_fn_27, fast_type_id_fn_28, fast_type_id_fn_29,
    fast_type_id_fn_30, fast_type_id_fn_32, fast_type_id_fn_33, fast_type_id_fn_4, fast_type_id_fn_5,
    fast_type_id_fn_6, fast_type_id_fn_69, fast_type_id_fn_70, fast_type_id_fn_71, fast_type_id_fn_78,
    fast_type_id_fn_79, fast_type_id_fn_80, fast_type_id_fn_87, fast_type_id_fn_91, fast_type_id_fn_92,
};
use crate::lib::absl::random::bernoulli_distribution::bernoulli_distribution;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::internal::uniform_helper::{
    IntervalClosedClosedTag, IntervalClosedOpenTag, IntervalOpenClosedTag, UniformDistributionWrapper,
};
use crate::lib::absl::random::mocking_access::RandomMockingAccess;
use crate::lib::absl::random::poisson_distribution::poisson_distribution;
use crate::lib::absl::random::random::BitGen;
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::random::uniform_real_distribution::uniform_real_distribution;
use crate::lib::absl::random::zipf_distribution::zipf_distribution;
use crate::lib::tuple::{
    TupleI32_2, TupleI8, TupleU16, TupleU32_2, TupleU8, TupleUsize, make_from_tuple, make_from_tuple_f64,
    make_from_tuple_uniform_distribution_wrapper,
};
use crate::lib::type_traits::false_type;
use crate::src::copies::lib::tuple::TupleI32I32;
use crate::test_::unittests::copies::lib::tuple::{TupleF64, TupleF64F64, TupleUsizeUsize};
use rt::{Place as _, Ptr, Text as _};

/// DistributionCaller provides an opportunity to overload the general
/// mechanism for calling a distribution, allowing for mock-RNG classes
/// to intercept such calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DistributionCaller<URBG> {
    pub _empty: u8,
    pub _of: PhantomData<URBG>,
}

impl DistributionCaller<BitGen> {
    /// Default implementation of distribution caller.
    #[inline]
    pub unsafe fn impl_(p1: false_type, urbg: Ptr<BitGen>) -> u32 {
        let mut dist = <UniformDistributionWrapper<u32>>::new();
        dist.call::<BitGen>(urbg)
    }

    /// Default implementation of distribution caller.
    #[inline]
    pub unsafe fn call(urbg: Ptr<BitGen>) -> u32 { Self::impl_(false_type { _empty: 0, _of: PhantomData }, urbg) }
}

impl DistributionCaller<BitGenRef> {
    /// Mock implementation of distribution caller.
    /// The underlying KeyT must match the KeyT constructed by MockOverloadSet.
    #[inline]
    pub unsafe fn impl_true_type_bernoulli_distribution(p1: false_type, urbg: Ptr<BitGenRef>, args: f64) -> bool {
        let mut arg_tuple = TupleF64::from_value(args);
        let mut result = false;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple_f64::<bernoulli_distribution>(arg_tuple.p());
            result = dist.call(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i32_poisson_distribution(p1: false_type, urbg: Ptr<BitGenRef>, args: f64) -> i32 {
        let mut arg_tuple = TupleF64::from_value(args);
        let mut result: i32 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_27(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple_f64::<poisson_distribution<i32>>(arg_tuple.p());
            result = dist.call(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i8_interval_closed_closed_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalClosedClosedTag,
        args_2: i8,
        args_3: i8,
    ) -> i8 {
        let mut arg_tuple = TupleI8::new(args, args_2, args_3);
        let mut result: i8 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_4(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<i8, uniform_int_distribution<i8, u8>>, _, _, _>(
                arg_tuple.p(),
            );
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i8_interval_closed_open_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalClosedOpenTag,
        args_2: i8,
        args_3: i8,
    ) -> i8 {
        let mut arg_tuple = TupleI8::new(args, args_2, args_3);
        let mut result: i8 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_5(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<i8, uniform_int_distribution<i8, u8>>, _, _, _>(
                arg_tuple.p(),
            );
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i8_interval_open_closed_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalOpenClosedTag,
        args_2: i8,
        args_3: i8,
    ) -> i8 {
        let mut arg_tuple = TupleI8::new(args, args_2, args_3);
        let mut result: i8 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_6(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<i8, uniform_int_distribution<i8, u8>>, _, _, _>(
                arg_tuple.p(),
            );
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_f64_interval_closed_open_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalClosedOpenTag,
        args_2: f64,
        args_3: f64,
    ) -> f64 {
        let mut arg_tuple = tuple::TupleF64::new(args, args_2, args_3);
        let mut result = 0.0f64;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_14(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<f64, uniform_real_distribution<f64>>, _, _, _>(
                arg_tuple.p(),
            );
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_f64_interval_open_closed_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalOpenClosedTag,
        args_2: f64,
        args_3: f64,
    ) -> f64 {
        let mut arg_tuple = tuple::TupleF64::new(args, args_2, args_3);
        let mut result = 0.0f64;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_15(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<f64, uniform_real_distribution<f64>>, _, _, _>(
                arg_tuple.p(),
            );
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_f64_f64(p1: false_type, urbg: Ptr<BitGenRef>, args: f64, args_2: f64) -> f64 {
        let mut arg_tuple = TupleF64F64::new(args, args_2);
        let mut result = 0.0f64;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_17(), arg_tuple.p().cast(), result.p().cast()) {
            let dist =
                make_from_tuple_uniform_distribution_wrapper::<_, _, uniform_real_distribution<f64>>(arg_tuple.p());
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i32_uniform_distribution_wrapper_interval_closed_closed_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalClosedClosedTag,
        args_2: i32,
        args_3: i32,
    ) -> i32 {
        let mut arg_tuple = TupleI32_2::new(args, args_2, args_3);
        let mut result: i32 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_28(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<i32, uniform_int_distribution<i32, u32>>, _, _, _>(
                arg_tuple.p(),
            );
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i32_uniform_distribution_wrapper_interval_closed_open_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalClosedOpenTag,
        args_2: i32,
        args_3: i32,
    ) -> i32 {
        let mut arg_tuple = TupleI32_2::new(args, args_2, args_3);
        let mut result: i32 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_29(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<i32, uniform_int_distribution<i32, u32>>, _, _, _>(
                arg_tuple.p(),
            );
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i32_uniform_distribution_wrapper_interval_open_closed_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalOpenClosedTag,
        args_2: i32,
        args_3: i32,
    ) -> i32 {
        let mut arg_tuple = TupleI32_2::new(args, args_2, args_3);
        let mut result: i32 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_30(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<i32, uniform_int_distribution<i32, u32>>, _, _, _>(
                arg_tuple.p(),
            );
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i32_uniform_distribution_wrapper_i32(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: i32,
        args_2: i32,
    ) -> i32 {
        let mut arg_tuple = TupleI32I32::with_value(args, args_2);
        let mut result: i32 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_32(), arg_tuple.p().cast(), result.p().cast()) {
            let dist =
                make_from_tuple_uniform_distribution_wrapper::<_, _, uniform_int_distribution<i32, u32>>(arg_tuple.p());
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u8_interval_closed_closed_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalClosedClosedTag,
        args_2: u8,
        args_3: u8,
    ) -> u8 {
        let mut arg_tuple = TupleU8::new(args, args_2, args_3);
        let mut result: u8 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_69(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<u8>, _, _, _>(arg_tuple.p());
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u8_interval_closed_open_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalClosedOpenTag,
        args_2: u8,
        args_3: u8,
    ) -> u8 {
        let mut arg_tuple = TupleU8::new(args, args_2, args_3);
        let mut result: u8 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_70(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<u8>, _, _, _>(arg_tuple.p());
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u8_interval_open_closed_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalOpenClosedTag,
        args_2: u8,
        args_3: u8,
    ) -> u8 {
        let mut arg_tuple = TupleU8::new(args, args_2, args_3);
        let mut result: u8 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_71(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<u8>, _, _, _>(arg_tuple.p());
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u32_interval_closed_closed_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalClosedClosedTag,
        args_2: u32,
        args_3: u32,
    ) -> u32 {
        let mut arg_tuple = TupleU32_2::new(args, args_2, args_3);
        let mut result: u32 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_78(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<u32>, _, _, _>(arg_tuple.p());
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u32_interval_closed_open_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalClosedOpenTag,
        args_2: u32,
        args_3: u32,
    ) -> u32 {
        let mut arg_tuple = TupleU32_2::new(args, args_2, args_3);
        let mut result: u32 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_79(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<u32>, _, _, _>(arg_tuple.p());
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u32_interval_open_closed_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalOpenClosedTag,
        args_2: u32,
        args_3: u32,
    ) -> u32 {
        let mut arg_tuple = TupleU32_2::new(args, args_2, args_3);
        let mut result: u32 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_80(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<u32>, _, _, _>(arg_tuple.p());
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_usize_uniform_distribution_wrapper(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalClosedClosedTag,
        args_2: usize,
        args_3: usize,
    ) -> usize {
        let mut arg_tuple = TupleUsize::<IntervalClosedClosedTag>::new(args, args_2, args_3);
        let mut result: usize = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_87(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<usize>, _, _, _>(arg_tuple.p());
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u16_interval_closed_closed_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalClosedClosedTag,
        args_2: u16,
        args_3: u16,
    ) -> u16 {
        let mut arg_tuple = TupleU16::new(args, args_2, args_3);
        let mut result: u16 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_105(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<u16>, _, _, _>(arg_tuple.p());
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u16_interval_closed_open_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalClosedOpenTag,
        args_2: u16,
        args_3: u16,
    ) -> u16 {
        let mut arg_tuple = TupleU16::new(args, args_2, args_3);
        let mut result: u16 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_106(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<u16>, _, _, _>(arg_tuple.p());
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u16_interval_open_closed_tag(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: IntervalOpenClosedTag,
        args_2: u16,
        args_3: u16,
    ) -> u16 {
        let mut arg_tuple = TupleU16::new(args, args_2, args_3);
        let mut result: u16 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_107(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<UniformDistributionWrapper<u16>, _, _, _>(arg_tuple.p());
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i32_zipf_distribution(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: i32,
        args_2: f64,
        args_3: f64,
    ) -> i32 {
        let mut arg_tuple = tuple::tuple::with_3_values_0(args, args_2, args_3);
        let mut result: i32 = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_33(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<zipf_distribution<i32>, _, _, _>(arg_tuple.p());
            result = dist.call(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_usize_zipf_distribution(
        p1: false_type,
        urbg: Ptr<BitGenRef>,
        args: usize,
        args_2: f64,
        args_3: f64,
    ) -> usize {
        let mut arg_tuple = tuple::tuple::with_3_values_0(args, args_2, args_3);
        let mut result: usize = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_92(), arg_tuple.p().cast(), result.p().cast()) {
            let dist = make_from_tuple::<zipf_distribution<usize>, _, _, _>(arg_tuple.p());
            result = dist.call(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type(p1: false_type, urbg: Ptr<BitGenRef>, args: usize, args_2: usize) -> usize {
        let mut arg_tuple = TupleUsizeUsize::new(args, args_2);
        let mut result: usize = 0;
        if !RandomMockingAccess::invoke_mock(urbg, fast_type_id_fn_91(), arg_tuple.p().cast(), result.p().cast()) {
            let dist =
                make_from_tuple_uniform_distribution_wrapper::<_, _, uniform_int_distribution<usize>>(arg_tuple.p());
            result = dist.call::<BitGenRef>(urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn call_f64<DistrT: Copy, T: Copy>(urbg: Ptr<BitGenRef>, args: f64) -> T
    where
        Self: Impl<T, DistrT>,
    {
        <Self as Impl<T, DistrT>>::impl_(false_type { _empty: 0, _of: PhantomData }, urbg, args)
    }

    #[inline]
    pub unsafe fn call<DistrT: Copy, T: Copy, U: Copy, V: Copy>(
        urbg: Ptr<BitGenRef>,
        args: T,
        args_2: U,
        args_3: U,
    ) -> V
    where
        Self: ImplIntervalClosedClosedTag<T, U, V, DistrT, Ptr<T>, Ptr<U>>,
    {
        <Self as ImplIntervalClosedClosedTag<T, U, V, DistrT, Ptr<T>, Ptr<U>>>::impl_(
            false_type { _empty: 0, _of: PhantomData },
            urbg,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn call_2<Args0: Copy, T: Copy, U: Copy>(urbg: Ptr<BitGenRef>, args: T, args_2: T) -> T
    where
        Self: ImplUsize<T, UniformDistributionWrapper<T, U>, Args0>,
    {
        <Self as ImplUsize<T, UniformDistributionWrapper<T, U>, Args0>>::impl_(
            false_type { _empty: 0, _of: PhantomData },
            urbg,
            args,
            args_2,
        )
    }
}

rt::forward!(DistributionCaller<BitGenRef> as Impl<bool, bernoulli_distribution>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: f64) -> bool = Self::impl_true_type_bernoulli_distribution);
rt::forward!(DistributionCaller<BitGenRef> as Impl<i32, poisson_distribution<i32>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: f64) -> i32 = Self::impl_true_type_i32_poisson_distribution);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalClosedClosedTag, i8, i8, UniformDistributionWrapper<i8, uniform_int_distribution<i8, u8>>, Ptr<IntervalClosedClosedTag>, Ptr<i8>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalClosedClosedTag, args_2: i8, args_3: i8) -> i8 = Self::impl_true_type_i8_interval_closed_closed_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalClosedOpenTag, i8, i8, UniformDistributionWrapper<i8, uniform_int_distribution<i8, u8>>, Ptr<IntervalClosedOpenTag>, Ptr<i8>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalClosedOpenTag, args_2: i8, args_3: i8) -> i8 = Self::impl_true_type_i8_interval_closed_open_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalOpenClosedTag, i8, i8, UniformDistributionWrapper<i8, uniform_int_distribution<i8, u8>>, Ptr<IntervalOpenClosedTag>, Ptr<i8>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalOpenClosedTag, args_2: i8, args_3: i8) -> i8 = Self::impl_true_type_i8_interval_open_closed_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalClosedOpenTag, f64, f64, UniformDistributionWrapper<f64, uniform_real_distribution<f64>>, Ptr<IntervalClosedOpenTag>, Ptr<f64>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalClosedOpenTag, args_2: f64, args_3: f64) -> f64 = Self::impl_true_type_f64_interval_closed_open_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalOpenClosedTag, f64, f64, UniformDistributionWrapper<f64, uniform_real_distribution<f64>>, Ptr<IntervalOpenClosedTag>, Ptr<f64>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalOpenClosedTag, args_2: f64, args_3: f64) -> f64 = Self::impl_true_type_f64_interval_open_closed_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplUsize<f64, UniformDistributionWrapper<f64, uniform_real_distribution<f64>>, Ptr<f64>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: f64, args_2: f64) -> f64 = Self::impl_true_type_f64_f64);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalClosedClosedTag, i32, i32, UniformDistributionWrapper<i32, uniform_int_distribution<i32, u32>>, Ptr<IntervalClosedClosedTag>, Ptr<i32>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalClosedClosedTag, args_2: i32, args_3: i32) -> i32 = Self::impl_true_type_i32_uniform_distribution_wrapper_interval_closed_closed_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalClosedOpenTag, i32, i32, UniformDistributionWrapper<i32, uniform_int_distribution<i32, u32>>, Ptr<IntervalClosedOpenTag>, Ptr<i32>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalClosedOpenTag, args_2: i32, args_3: i32) -> i32 = Self::impl_true_type_i32_uniform_distribution_wrapper_interval_closed_open_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalOpenClosedTag, i32, i32, UniformDistributionWrapper<i32, uniform_int_distribution<i32, u32>>, Ptr<IntervalOpenClosedTag>, Ptr<i32>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalOpenClosedTag, args_2: i32, args_3: i32) -> i32 = Self::impl_true_type_i32_uniform_distribution_wrapper_interval_open_closed_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplUsize<i32, UniformDistributionWrapper<i32, uniform_int_distribution<i32, u32>>, Ptr<i32>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: i32, args_2: i32) -> i32 = Self::impl_true_type_i32_uniform_distribution_wrapper_i32);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalClosedClosedTag, u8, u8, UniformDistributionWrapper<u8>, Ptr<IntervalClosedClosedTag>, Ptr<u8>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalClosedClosedTag, args_2: u8, args_3: u8) -> u8 = Self::impl_true_type_u8_interval_closed_closed_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalClosedOpenTag, u8, u8, UniformDistributionWrapper<u8>, Ptr<IntervalClosedOpenTag>, Ptr<u8>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalClosedOpenTag, args_2: u8, args_3: u8) -> u8 = Self::impl_true_type_u8_interval_closed_open_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalOpenClosedTag, u8, u8, UniformDistributionWrapper<u8>, Ptr<IntervalOpenClosedTag>, Ptr<u8>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalOpenClosedTag, args_2: u8, args_3: u8) -> u8 = Self::impl_true_type_u8_interval_open_closed_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalClosedClosedTag, u32, u32, UniformDistributionWrapper<u32>, Ptr<IntervalClosedClosedTag>, Ptr<u32>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalClosedClosedTag, args_2: u32, args_3: u32) -> u32 = Self::impl_true_type_u32_interval_closed_closed_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalClosedOpenTag, u32, u32, UniformDistributionWrapper<u32>, Ptr<IntervalClosedOpenTag>, Ptr<u32>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalClosedOpenTag, args_2: u32, args_3: u32) -> u32 = Self::impl_true_type_u32_interval_closed_open_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalOpenClosedTag, u32, u32, UniformDistributionWrapper<u32>, Ptr<IntervalOpenClosedTag>, Ptr<u32>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalOpenClosedTag, args_2: u32, args_3: u32) -> u32 = Self::impl_true_type_u32_interval_open_closed_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalClosedClosedTag, usize, usize, UniformDistributionWrapper<usize>, Ptr<IntervalClosedClosedTag>, Ptr<usize>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalClosedClosedTag, args_2: usize, args_3: usize) -> usize = Self::impl_true_type_usize_uniform_distribution_wrapper);

impl<T: Copy> ImplUsize<usize, UniformDistributionWrapper<usize>, T> for DistributionCaller<BitGenRef> {
    #[inline(always)]
    unsafe fn impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: usize, args_2: usize) -> usize {
        DistributionCaller::<BitGenRef>::impl_true_type(p1, urbg, args, args_2)
    }
}

rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalClosedClosedTag, u16, u16, UniformDistributionWrapper<u16>, Ptr<IntervalClosedClosedTag>, Ptr<u16>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalClosedClosedTag, args_2: u16, args_3: u16) -> u16 = Self::impl_true_type_u16_interval_closed_closed_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalClosedOpenTag, u16, u16, UniformDistributionWrapper<u16>, Ptr<IntervalClosedOpenTag>, Ptr<u16>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalClosedOpenTag, args_2: u16, args_3: u16) -> u16 = Self::impl_true_type_u16_interval_closed_open_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<IntervalOpenClosedTag, u16, u16, UniformDistributionWrapper<u16>, Ptr<IntervalOpenClosedTag>, Ptr<u16>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: IntervalOpenClosedTag, args_2: u16, args_3: u16) -> u16 = Self::impl_true_type_u16_interval_open_closed_tag);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<i32, f64, i32, zipf_distribution<i32>, Ptr<i32>, Ptr<f64>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: i32, args_2: f64, args_3: f64) -> i32 = Self::impl_true_type_i32_zipf_distribution);
rt::forward!(DistributionCaller<BitGenRef> as ImplIntervalClosedClosedTag<usize, f64, usize, zipf_distribution<usize>, Ptr<usize>, Ptr<f64>>: impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: usize, args_2: f64, args_3: f64) -> usize = Self::impl_true_type_usize_zipf_distribution);

pub trait Impl<T, DistrT>: Sized {
    unsafe fn impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: f64) -> T;
}

pub trait ImplIntervalClosedClosedTag<T, U, V, DistrT, Args0, Args1>: Sized {
    unsafe fn impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: T, args_2: U, args_3: U) -> V;
}

pub trait ImplUsize<T, DistrT, Args0>: Sized {
    unsafe fn impl_(p1: false_type, urbg: Ptr<BitGenRef>, args: T, args_2: T) -> T;
}
