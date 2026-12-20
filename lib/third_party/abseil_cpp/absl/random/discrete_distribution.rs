// Copyright 2017 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/random/discrete_distribution.h

use crate::imports::InitDiscreteDistribution;
use crate::lib::third_party::abseil_cpp::absl::random::bernoulli_distribution::bernoulli_distribution;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_f64_ptr;
use crate::src::copies::lib::__vector::vector::vector_f64;
use crate::test_::common::copies::lib::__random::mersenne_twister_engine::mt19937;
use crate::test_::unittests::copies::lib::__utility::pair::pair_f64_usize;
use crate::test_::unittests::copies::lib::__vector::vector::vector_pair_f64_usize;

// absl::discrete_distribution
//
// A discrete distribution produces random integers i, where 0 <= i < n
// distributed according to the discrete probability function:
//
//     P(i|p0,...,pn-1)=pi
//
// This class is an implementation of discrete_distribution (see
// [rand.dist.samp.discrete]).
//
// The algorithm used is Walker's Aliasing algorithm, described in Knuth, Vol 2.
// absl::discrete_distribution takes O(N) time to precompute the probabilities
// (where N is the number of possible outcomes in the distribution) at
// construction, and then takes O(1) time for each variate generation.  Many
// other implementations also take O(N) time to construct an ordered sequence of
// partial sums, plus O(log N) time per variate to binary search.
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct discrete_distribution {
    pub param_: discrete_distribution_param_type,
}

impl rt::Destroy for discrete_distribution {
    #[inline(always)]
    unsafe fn destroy(this: *mut discrete_distribution) { discrete_distribution::dtor(this) }
}

impl discrete_distribution {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { param_: discrete_distribution_param_type::new(&raw mut (*p1).param_) }
    }

    #[inline]
    pub unsafe fn ctor_discrete_distribution_ref(this: *mut Self, p1: *const Self) {
        discrete_distribution_param_type::ctor_param_type_ref(&raw mut (*this).param_, &raw const (*p1).param_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        discrete_distribution_param_type::op_assign(&raw mut (*this).param_, &raw mut (*p1).param_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { discrete_distribution_param_type::dtor(&raw mut (*this).param_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct discrete_distribution_param_type {
    pub p_: vector_f64,
    pub q_: vector_pair_f64_usize,
}

impl discrete_distribution_param_type {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_f64::op_assign(&raw mut (*this).p_, &raw mut (*p1).p_);
        vector_pair_f64_usize::op_assign(&raw mut (*this).q_, &raw mut (*p1).q_);
        this
    }

    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            p_: vector_f64::new_vector_f64_ref(&raw mut (*p1).p_),
            q_: vector_pair_f64_usize::new_vector_pair_f64_usize_ref(&raw mut (*p1).q_),
        }
    }

    #[inline]
    pub unsafe fn ctor_param_type_ref(this: *mut Self, p1: *const Self) {
        vector_f64::ctor_vector_f64_ref(&raw mut (*this).p_, &raw const (*p1).p_);
        vector_pair_f64_usize::ctor(&raw mut (*this).q_, &raw const (*p1).q_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_pair_f64_usize::dtor(&raw mut (*this).q_);
        vector_f64::dtor(&raw mut (*this).p_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).p_ = vector_f64::new();
        (*this).q_ = vector_pair_f64_usize::new();
        Self::init(this);
    }

    #[inline]
    pub unsafe fn ctor___wrap_iter_f64_ptr(this: *mut Self, begin: __wrap_iter_f64_ptr, end: __wrap_iter_f64_ptr) {
        vector_f64::ctor___wrap_iter_f64_ptr_0(&raw mut (*this).p_, begin, end);
        (*this).q_ = vector_pair_f64_usize::new();
        Self::init(this);
    }

    #[inline]
    pub unsafe fn n(this: *const Self) -> usize { vector_f64::size(&raw const (*this).p_).wrapping_sub(1) }
}

impl discrete_distribution {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { discrete_distribution_param_type::ctor(&raw mut (*this).param_); }

    #[inline]
    pub unsafe fn ctor___wrap_iter_f64_ptr(this: *mut Self, begin: __wrap_iter_f64_ptr, end: __wrap_iter_f64_ptr) {
        discrete_distribution_param_type::ctor___wrap_iter_f64_ptr(&raw mut (*this).param_, begin, end);
    }

    // generating functions
    #[inline]
    pub unsafe fn call_BitGenRef(this: *mut Self, g: *mut BitGenRef) -> i32 {
        Self::call_BitGenRef_param_type_ref(this, g, &raw const (*this).param_)
    }

    #[inline]
    pub unsafe fn call_mt19937(this: *mut Self, g: *mut mt19937) -> i32 {
        Self::call_mt19937_param_type_ref(this, g, &raw const (*this).param_)
    }
}

impl discrete_distribution_param_type {
    pub unsafe fn init(this: *mut Self) {
        if vector_f64::empty(&raw const (*this).p_) {
            vector_f64::__Cr_push_back_f64_ref_12cf7(&raw mut (*this).p_, &mut 1.0);
            vector_pair_f64_usize::emplace_back_f64_i32(&raw mut (*this).q_, &mut 1.0, &mut 0);
        } else {
            {
                rt::temp!(t_1, vector_pair_f64_usize);
                InitDiscreteDistribution(t_1.p(), &raw mut (*this).p_);
                vector_pair_f64_usize::op_assign(&raw mut (*this).q_, t_1.live())
            };
        }
    }
}

impl discrete_distribution {
    pub unsafe fn call_BitGenRef_param_type_ref(
        this: *mut Self,
        g: *mut BitGenRef,
        p: *const discrete_distribution_param_type,
    ) -> i32 {
        let idx = uniform_int_distribution::call_BitGenRef(
            &mut uniform_int_distribution::new(0, discrete_distribution_param_type::n(p) as i32),
            g,
        );
        let q: *const pair_f64_usize = vector_pair_f64_usize::op_index(&raw const (*p).q_, idx as usize);
        let selected = bernoulli_distribution::call_BitGenRef(&mut bernoulli_distribution::new((*q).first), g);
        if selected { idx } else { (*q).second as i32 }
    }

    pub unsafe fn call_mt19937_param_type_ref(
        this: *mut Self,
        g: *mut mt19937,
        p: *const discrete_distribution_param_type,
    ) -> i32 {
        let idx = uniform_int_distribution::call_mt19937(
            &mut uniform_int_distribution::new(0, discrete_distribution_param_type::n(p) as i32),
            g,
        );
        let q: *const pair_f64_usize = vector_pair_f64_usize::op_index(&raw const (*p).q_, idx as usize);
        let selected = bernoulli_distribution::call_mt19937(&mut bernoulli_distribution::new((*q).first), g);
        if selected { idx } else { (*q).second as i32 }
    }
}
