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
    UniformDistributionWrapperF64, UniformDistributionWrapperI32, UniformDistributionWrapperI8,
};
use crate::lib::absl::random::mocking_access::RandomMockingAccess;
use crate::lib::absl::random::poisson_distribution::poisson_distribution;
use crate::lib::absl::random::random::BitGen;
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::random::uniform_real_distribution::uniform_real_distribution;
use crate::lib::absl::random::zipf_distribution::zipf_distribution;
use crate::lib::tuple::{
    TupleF64I32, TupleF64Usize, make_from_tuple, make_from_tuple_f64, make_from_tuple_uniform_distribution_wrapper,
    tuple, tuple_12, tuple_2,
};
use crate::lib::type_traits::integral_constant;

/// DistributionCaller provides an opportunity to overload the general
/// mechanism for calling a distribution, allowing for mock-RNG classes
/// to intercept such calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DistributionCaller<URBG> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<URBG>,
}

impl DistributionCaller<BitGen> {
    /// Default implementation of distribution caller.
    #[inline]
    pub unsafe fn impl_(p1: integral_constant<bool>, urbg: *mut BitGen) -> u32 {
        let mut dist = <UniformDistributionWrapper<u32>>::new();
        <uniform_int_distribution<u32>>::call::<BitGen>(&raw mut dist as *mut uniform_int_distribution<u32>, urbg)
    }

    /// Default implementation of distribution caller.
    #[inline]
    pub unsafe fn call_bit_gen(urbg: *mut BitGen) -> u32 {
        Self::impl_(integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }, urbg)
    }
}

impl DistributionCaller<BitGenRef> {
    /// Mock implementation of distribution caller.
    /// The underlying KeyT must match the KeyT constructed by MockOverloadSet.
    #[inline]
    pub unsafe fn impl_true_type_bernoulli_distribution(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: f64,
    ) -> bool {
        let mut arg_tuple = tuple::<f64>::from_u_2(args);
        let mut result = false;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_f64::<bernoulli_distribution>(&raw mut arg_tuple);
            result = bernoulli_distribution::call::<BitGenRef>(&raw mut dist, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i32_poisson_distribution(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: f64,
    ) -> i32 {
        let mut arg_tuple = tuple::<f64>::from_u_2(args);
        let mut result: i32 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_27(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_f64::<poisson_distribution<i32>>(&raw mut arg_tuple);
            result = poisson_distribution::<i32>::call::<BitGenRef>(&raw mut dist, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i8_interval_closed_closed_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: i8,
        args_5: i8,
    ) -> i8 {
        let mut arg_tuple = tuple_12::<IntervalClosedClosedTag, i8>::new(args, args_4, args_5);
        let mut result: i8 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_4(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalClosedClosedTag, i8>,
                UniformDistributionWrapperI8,
                IntervalClosedClosedTag,
                i8,
            >(&raw mut arg_tuple);
            result = uniform_int_distribution::<i8, u8>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i8_interval_closed_open_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: i8,
        args_5: i8,
    ) -> i8 {
        let mut arg_tuple = tuple_12::<IntervalClosedOpenTag, i8>::new(args, args_4, args_5);
        let mut result: i8 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_5(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalClosedOpenTag, i8>,
                UniformDistributionWrapperI8,
                IntervalClosedOpenTag,
                i8,
            >(&raw mut arg_tuple);
            result = uniform_int_distribution::<i8, u8>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i8_interval_open_closed_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: i8,
        args_5: i8,
    ) -> i8 {
        let mut arg_tuple = tuple_12::<IntervalOpenClosedTag, i8>::new(args, args_4, args_5);
        let mut result: i8 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_6(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalOpenClosedTag, i8>,
                UniformDistributionWrapperI8,
                IntervalOpenClosedTag,
                i8,
            >(&raw mut arg_tuple);
            result = uniform_int_distribution::<i8, u8>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_f64_interval_closed_open_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: f64,
        args_5: f64,
    ) -> f64 {
        let mut arg_tuple = tuple_12::<IntervalClosedOpenTag, f64>::new(args, args_4, args_5);
        let mut result = 0.0f64;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_14(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalClosedOpenTag, f64>,
                UniformDistributionWrapperF64,
                IntervalClosedOpenTag,
                f64,
            >(&raw mut arg_tuple);
            result = uniform_real_distribution::<f64>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_f64_interval_open_closed_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: f64,
        args_5: f64,
    ) -> f64 {
        let mut arg_tuple = tuple_12::<IntervalOpenClosedTag, f64>::new(args, args_4, args_5);
        let mut result = 0.0f64;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_15(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalOpenClosedTag, f64>,
                UniformDistributionWrapperF64,
                IntervalOpenClosedTag,
                f64,
            >(&raw mut arg_tuple);
            result = uniform_real_distribution::<f64>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_f64_f64(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: f64,
        args_4: f64,
    ) -> f64 {
        let mut arg_tuple = tuple_2::<f64, f64>::with_u(args, args_4);
        let mut result = 0.0f64;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_17(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist =
                make_from_tuple_uniform_distribution_wrapper::<f64, uniform_real_distribution<f64>>(&raw mut arg_tuple);
            result = uniform_real_distribution::<f64>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i32_uniform_distribution_wrapper_interval_closed_closed_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: i32,
        args_5: i32,
    ) -> i32 {
        let mut arg_tuple = tuple_12::<IntervalClosedClosedTag, i32>::new(args, args_4, args_5);
        let mut result: i32 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_28(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalClosedClosedTag, i32>,
                UniformDistributionWrapperI32,
                IntervalClosedClosedTag,
                i32,
            >(&raw mut arg_tuple);
            result = uniform_int_distribution::<i32, u32>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i32_uniform_distribution_wrapper_interval_closed_open_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: i32,
        args_5: i32,
    ) -> i32 {
        let mut arg_tuple = tuple_12::<IntervalClosedOpenTag, i32>::new(args, args_4, args_5);
        let mut result: i32 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_29(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalClosedOpenTag, i32>,
                UniformDistributionWrapperI32,
                IntervalClosedOpenTag,
                i32,
            >(&raw mut arg_tuple);
            result = uniform_int_distribution::<i32, u32>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i32_uniform_distribution_wrapper_interval_open_closed_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: i32,
        args_5: i32,
    ) -> i32 {
        let mut arg_tuple = tuple_12::<IntervalOpenClosedTag, i32>::new(args, args_4, args_5);
        let mut result: i32 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_30(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalOpenClosedTag, i32>,
                UniformDistributionWrapperI32,
                IntervalOpenClosedTag,
                i32,
            >(&raw mut arg_tuple);
            result = uniform_int_distribution::<i32, u32>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i32_uniform_distribution_wrapper_i32(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: i32,
        args_4: i32,
    ) -> i32 {
        let mut arg_tuple = tuple_2::<i32, i32>::with_u(args, args_4);
        let mut result: i32 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_32(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_uniform_distribution_wrapper::<i32, uniform_int_distribution<i32, u32>>(
                &raw mut arg_tuple,
            );
            result = uniform_int_distribution::<i32, u32>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u8_interval_closed_closed_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: u8,
        args_5: u8,
    ) -> u8 {
        let mut arg_tuple = tuple_12::<IntervalClosedClosedTag, u8>::new(args, args_4, args_5);
        let mut result: u8 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_69(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalClosedClosedTag, u8>,
                UniformDistributionWrapper<u8>,
                IntervalClosedClosedTag,
                u8,
            >(&raw mut arg_tuple);
            result = <uniform_int_distribution<u8>>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u8_interval_closed_open_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: u8,
        args_5: u8,
    ) -> u8 {
        let mut arg_tuple = tuple_12::<IntervalClosedOpenTag, u8>::new(args, args_4, args_5);
        let mut result: u8 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_70(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalClosedOpenTag, u8>,
                UniformDistributionWrapper<u8>,
                IntervalClosedOpenTag,
                u8,
            >(&raw mut arg_tuple);
            result = <uniform_int_distribution<u8>>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u8_interval_open_closed_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: u8,
        args_5: u8,
    ) -> u8 {
        let mut arg_tuple = tuple_12::<IntervalOpenClosedTag, u8>::new(args, args_4, args_5);
        let mut result: u8 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_71(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalOpenClosedTag, u8>,
                UniformDistributionWrapper<u8>,
                IntervalOpenClosedTag,
                u8,
            >(&raw mut arg_tuple);
            result = <uniform_int_distribution<u8>>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u32_interval_closed_closed_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: u32,
        args_5: u32,
    ) -> u32 {
        let mut arg_tuple = tuple_12::<IntervalClosedClosedTag, u32>::new(args, args_4, args_5);
        let mut result: u32 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_78(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalClosedClosedTag, u32>,
                UniformDistributionWrapper<u32>,
                IntervalClosedClosedTag,
                u32,
            >(&raw mut arg_tuple);
            result = <uniform_int_distribution<u32>>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u32_interval_closed_open_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: u32,
        args_5: u32,
    ) -> u32 {
        let mut arg_tuple = tuple_12::<IntervalClosedOpenTag, u32>::new(args, args_4, args_5);
        let mut result: u32 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_79(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalClosedOpenTag, u32>,
                UniformDistributionWrapper<u32>,
                IntervalClosedOpenTag,
                u32,
            >(&raw mut arg_tuple);
            result = <uniform_int_distribution<u32>>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u32_interval_open_closed_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: u32,
        args_5: u32,
    ) -> u32 {
        let mut arg_tuple = tuple_12::<IntervalOpenClosedTag, u32>::new(args, args_4, args_5);
        let mut result: u32 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_80(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalOpenClosedTag, u32>,
                UniformDistributionWrapper<u32>,
                IntervalOpenClosedTag,
                u32,
            >(&raw mut arg_tuple);
            result = <uniform_int_distribution<u32>>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_usize_uniform_distribution_wrapper(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: usize,
        args_5: usize,
    ) -> usize {
        let mut arg_tuple = tuple_12::<IntervalClosedClosedTag, usize>::new(args, args_4, args_5);
        let mut result: usize = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_87(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalClosedClosedTag, usize>,
                UniformDistributionWrapper<usize>,
                IntervalClosedClosedTag,
                usize,
            >(&raw mut arg_tuple);
            result = <uniform_int_distribution<usize>>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u16_interval_closed_closed_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: u16,
        args_5: u16,
    ) -> u16 {
        let mut arg_tuple = tuple_12::<IntervalClosedClosedTag, u16>::new(args, args_4, args_5);
        let mut result: u16 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_105(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalClosedClosedTag, u16>,
                UniformDistributionWrapper<u16>,
                IntervalClosedClosedTag,
                u16,
            >(&raw mut arg_tuple);
            result = <uniform_int_distribution<u16>>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u16_interval_closed_open_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: u16,
        args_5: u16,
    ) -> u16 {
        let mut arg_tuple = tuple_12::<IntervalClosedOpenTag, u16>::new(args, args_4, args_5);
        let mut result: u16 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_106(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalClosedOpenTag, u16>,
                UniformDistributionWrapper<u16>,
                IntervalClosedOpenTag,
                u16,
            >(&raw mut arg_tuple);
            result = <uniform_int_distribution<u16>>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_u16_interval_open_closed_tag(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: u16,
        args_5: u16,
    ) -> u16 {
        let mut arg_tuple = tuple_12::<IntervalOpenClosedTag, u16>::new(args, args_4, args_5);
        let mut result: u16 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_107(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<
                tuple_12<IntervalOpenClosedTag, u16>,
                UniformDistributionWrapper<u16>,
                IntervalOpenClosedTag,
                u16,
            >(&raw mut arg_tuple);
            result = <uniform_int_distribution<u16>>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_i32_zipf_distribution(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: i32,
        args_4: f64,
        args_5: f64,
    ) -> i32 {
        let mut arg_tuple = TupleF64I32::with_u(args, args_4, args_5);
        let mut result: i32 = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_33(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<TupleF64I32, zipf_distribution<i32>, i32, f64>(&raw mut arg_tuple);
            result = zipf_distribution::<i32>::call::<BitGenRef>(&raw mut dist, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type_usize_zipf_distribution(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: usize,
        args_4: f64,
        args_5: f64,
    ) -> usize {
        let mut arg_tuple = TupleF64Usize::with_u(args, args_4, args_5);
        let mut result: usize = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_92(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple::<TupleF64Usize, zipf_distribution<usize>, usize, f64>(&raw mut arg_tuple);
            result = zipf_distribution::<usize>::call::<BitGenRef>(&raw mut dist, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn impl_true_type(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: usize,
        args_4: usize,
    ) -> usize {
        let mut arg_tuple = tuple_2::<usize, usize>::with_u(args, args_4);
        let mut result: usize = 0;
        if !RandomMockingAccess::invoke_mock(
            urbg,
            fast_type_id_fn_91(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_uniform_distribution_wrapper::<usize, uniform_int_distribution<usize>>(
                &raw mut arg_tuple,
            );
            result = <uniform_int_distribution<usize>>::call::<BitGenRef>(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn call_f64<T: Copy, DistrT: Copy>(urbg: *mut BitGenRef, args: f64) -> T
    where
        Self: Impl_3<T, DistrT>,
    {
        <Self as Impl_3<T, DistrT>>::impl_(
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            urbg,
            args,
        )
    }

    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, DistrT: Copy>(
        urbg: *mut BitGenRef,
        args: T,
        args_3: U,
        args_4: U,
    ) -> V
    where
        Self: Impl<T, U, V, DistrT, *mut T, *mut U>,
    {
        <Self as Impl<T, U, V, DistrT, *mut T, *mut U>>::impl_(
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            urbg,
            args,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, Args0: Copy>(urbg: *mut BitGenRef, args: T, args_3: T) -> T
    where
        Self: Impl_2<T, UniformDistributionWrapper<T, U>, Args0>,
    {
        <Self as Impl_2<T, UniformDistributionWrapper<T, U>, Args0>>::impl_(
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            urbg,
            args,
            args_3,
        )
    }
}

pub trait Impl_3<T, DistrT>: Sized {
    unsafe fn impl_(p1: integral_constant<bool>, urbg: *mut BitGenRef, args: f64) -> T;
}

pub trait Impl<T, U, V, DistrT, Args0, Args1>: Sized {
    unsafe fn impl_(p1: integral_constant<bool>, urbg: *mut BitGenRef, args: T, args_4: U, args_5: U) -> V;
}

pub trait Impl_2<T, DistrT, Args0>: Sized {
    unsafe fn impl_(p1: integral_constant<bool>, urbg: *mut BitGenRef, args: T, args_4: T) -> T;
}

impl Impl_3<bool, bernoulli_distribution> for DistributionCaller<BitGenRef> {
    #[inline(always)]
    unsafe fn impl_(p1: integral_constant<bool>, urbg: *mut BitGenRef, args: f64) -> bool {
        DistributionCaller::<BitGenRef>::impl_true_type_bernoulli_distribution(p1, urbg, args)
    }
}

impl Impl_3<i32, poisson_distribution<i32>> for DistributionCaller<BitGenRef> {
    #[inline(always)]
    unsafe fn impl_(p1: integral_constant<bool>, urbg: *mut BitGenRef, args: f64) -> i32 {
        DistributionCaller::<BitGenRef>::impl_true_type_i32_poisson_distribution(p1, urbg, args)
    }
}

impl Impl<IntervalClosedClosedTag, i8, i8, UniformDistributionWrapperI8, *mut IntervalClosedClosedTag, *mut i8>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: i8,
        args_5: i8,
    ) -> i8 {
        DistributionCaller::<BitGenRef>::impl_true_type_i8_interval_closed_closed_tag(p1, urbg, args, args_4, args_5)
    }
}

impl Impl<IntervalClosedOpenTag, i8, i8, UniformDistributionWrapperI8, *mut IntervalClosedOpenTag, *mut i8>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: i8,
        args_5: i8,
    ) -> i8 {
        DistributionCaller::<BitGenRef>::impl_true_type_i8_interval_closed_open_tag(p1, urbg, args, args_4, args_5)
    }
}

impl Impl<IntervalOpenClosedTag, i8, i8, UniformDistributionWrapperI8, *mut IntervalOpenClosedTag, *mut i8>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: i8,
        args_5: i8,
    ) -> i8 {
        DistributionCaller::<BitGenRef>::impl_true_type_i8_interval_open_closed_tag(p1, urbg, args, args_4, args_5)
    }
}

impl Impl<IntervalClosedOpenTag, f64, f64, UniformDistributionWrapperF64, *mut IntervalClosedOpenTag, *mut f64>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: f64,
        args_5: f64,
    ) -> f64 {
        DistributionCaller::<BitGenRef>::impl_true_type_f64_interval_closed_open_tag(p1, urbg, args, args_4, args_5)
    }
}

impl Impl<IntervalOpenClosedTag, f64, f64, UniformDistributionWrapperF64, *mut IntervalOpenClosedTag, *mut f64>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: f64,
        args_5: f64,
    ) -> f64 {
        DistributionCaller::<BitGenRef>::impl_true_type_f64_interval_open_closed_tag(p1, urbg, args, args_4, args_5)
    }
}

impl Impl_2<f64, UniformDistributionWrapperF64, *mut f64> for DistributionCaller<BitGenRef> {
    #[inline(always)]
    unsafe fn impl_(p1: integral_constant<bool>, urbg: *mut BitGenRef, args: f64, args_4: f64) -> f64 {
        DistributionCaller::<BitGenRef>::impl_true_type_f64_f64(p1, urbg, args, args_4)
    }
}

impl Impl<IntervalClosedClosedTag, i32, i32, UniformDistributionWrapperI32, *mut IntervalClosedClosedTag, *mut i32>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: i32,
        args_5: i32,
    ) -> i32 {
        DistributionCaller::<BitGenRef>::impl_true_type_i32_uniform_distribution_wrapper_interval_closed_closed_tag(
            p1, urbg, args, args_4, args_5,
        )
    }
}

impl Impl<IntervalClosedOpenTag, i32, i32, UniformDistributionWrapperI32, *mut IntervalClosedOpenTag, *mut i32>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: i32,
        args_5: i32,
    ) -> i32 {
        DistributionCaller::<BitGenRef>::impl_true_type_i32_uniform_distribution_wrapper_interval_closed_open_tag(
            p1, urbg, args, args_4, args_5,
        )
    }
}

impl Impl<IntervalOpenClosedTag, i32, i32, UniformDistributionWrapperI32, *mut IntervalOpenClosedTag, *mut i32>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: i32,
        args_5: i32,
    ) -> i32 {
        DistributionCaller::<BitGenRef>::impl_true_type_i32_uniform_distribution_wrapper_interval_open_closed_tag(
            p1, urbg, args, args_4, args_5,
        )
    }
}

impl Impl_2<i32, UniformDistributionWrapperI32, *mut i32> for DistributionCaller<BitGenRef> {
    #[inline(always)]
    unsafe fn impl_(p1: integral_constant<bool>, urbg: *mut BitGenRef, args: i32, args_4: i32) -> i32 {
        DistributionCaller::<BitGenRef>::impl_true_type_i32_uniform_distribution_wrapper_i32(p1, urbg, args, args_4)
    }
}

impl Impl<IntervalClosedClosedTag, u8, u8, UniformDistributionWrapper<u8>, *mut IntervalClosedClosedTag, *mut u8>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: u8,
        args_5: u8,
    ) -> u8 {
        DistributionCaller::<BitGenRef>::impl_true_type_u8_interval_closed_closed_tag(p1, urbg, args, args_4, args_5)
    }
}

impl Impl<IntervalClosedOpenTag, u8, u8, UniformDistributionWrapper<u8>, *mut IntervalClosedOpenTag, *mut u8>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: u8,
        args_5: u8,
    ) -> u8 {
        DistributionCaller::<BitGenRef>::impl_true_type_u8_interval_closed_open_tag(p1, urbg, args, args_4, args_5)
    }
}

impl Impl<IntervalOpenClosedTag, u8, u8, UniformDistributionWrapper<u8>, *mut IntervalOpenClosedTag, *mut u8>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: u8,
        args_5: u8,
    ) -> u8 {
        DistributionCaller::<BitGenRef>::impl_true_type_u8_interval_open_closed_tag(p1, urbg, args, args_4, args_5)
    }
}

impl Impl<IntervalClosedClosedTag, u32, u32, UniformDistributionWrapper<u32>, *mut IntervalClosedClosedTag, *mut u32>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: u32,
        args_5: u32,
    ) -> u32 {
        DistributionCaller::<BitGenRef>::impl_true_type_u32_interval_closed_closed_tag(p1, urbg, args, args_4, args_5)
    }
}

impl Impl<IntervalClosedOpenTag, u32, u32, UniformDistributionWrapper<u32>, *mut IntervalClosedOpenTag, *mut u32>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: u32,
        args_5: u32,
    ) -> u32 {
        DistributionCaller::<BitGenRef>::impl_true_type_u32_interval_closed_open_tag(p1, urbg, args, args_4, args_5)
    }
}

impl Impl<IntervalOpenClosedTag, u32, u32, UniformDistributionWrapper<u32>, *mut IntervalOpenClosedTag, *mut u32>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: u32,
        args_5: u32,
    ) -> u32 {
        DistributionCaller::<BitGenRef>::impl_true_type_u32_interval_open_closed_tag(p1, urbg, args, args_4, args_5)
    }
}

impl
    Impl<
        IntervalClosedClosedTag,
        usize,
        usize,
        UniformDistributionWrapper<usize>,
        *mut IntervalClosedClosedTag,
        *mut usize,
    > for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: usize,
        args_5: usize,
    ) -> usize {
        DistributionCaller::<BitGenRef>::impl_true_type_usize_uniform_distribution_wrapper(
            p1, urbg, args, args_4, args_5,
        )
    }
}

impl<T: Copy> Impl_2<usize, UniformDistributionWrapper<usize>, T> for DistributionCaller<BitGenRef> {
    #[inline(always)]
    unsafe fn impl_(p1: integral_constant<bool>, urbg: *mut BitGenRef, args: usize, args_4: usize) -> usize {
        DistributionCaller::<BitGenRef>::impl_true_type(p1, urbg, args, args_4)
    }
}

impl Impl<IntervalClosedClosedTag, u16, u16, UniformDistributionWrapper<u16>, *mut IntervalClosedClosedTag, *mut u16>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: u16,
        args_5: u16,
    ) -> u16 {
        DistributionCaller::<BitGenRef>::impl_true_type_u16_interval_closed_closed_tag(p1, urbg, args, args_4, args_5)
    }
}

impl Impl<IntervalClosedOpenTag, u16, u16, UniformDistributionWrapper<u16>, *mut IntervalClosedOpenTag, *mut u16>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: u16,
        args_5: u16,
    ) -> u16 {
        DistributionCaller::<BitGenRef>::impl_true_type_u16_interval_closed_open_tag(p1, urbg, args, args_4, args_5)
    }
}

impl Impl<IntervalOpenClosedTag, u16, u16, UniformDistributionWrapper<u16>, *mut IntervalOpenClosedTag, *mut u16>
    for DistributionCaller<BitGenRef>
{
    #[inline(always)]
    unsafe fn impl_(
        p1: integral_constant<bool>,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: u16,
        args_5: u16,
    ) -> u16 {
        DistributionCaller::<BitGenRef>::impl_true_type_u16_interval_open_closed_tag(p1, urbg, args, args_4, args_5)
    }
}

impl Impl<i32, f64, i32, zipf_distribution<i32>, *mut i32, *mut f64> for DistributionCaller<BitGenRef> {
    #[inline(always)]
    unsafe fn impl_(p1: integral_constant<bool>, urbg: *mut BitGenRef, args: i32, args_4: f64, args_5: f64) -> i32 {
        DistributionCaller::<BitGenRef>::impl_true_type_i32_zipf_distribution(p1, urbg, args, args_4, args_5)
    }
}

impl Impl<usize, f64, usize, zipf_distribution<usize>, *mut usize, *mut f64> for DistributionCaller<BitGenRef> {
    #[inline(always)]
    unsafe fn impl_(p1: integral_constant<bool>, urbg: *mut BitGenRef, args: usize, args_4: f64, args_5: f64) -> usize {
        DistributionCaller::<BitGenRef>::impl_true_type_usize_zipf_distribution(p1, urbg, args, args_4, args_5)
    }
}
