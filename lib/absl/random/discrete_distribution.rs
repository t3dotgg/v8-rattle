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

use crate::imports::init_discrete_distribution;
use crate::lib::absl::random::bernoulli_distribution::bernoulli_distribution;
use crate::lib::absl::random::internal::fast_uniform_bits::{FastUniformBits, Generate};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::vector::{VectorF64Pair, vector};
use rt::{Place as _, Ptr, Text as _};

/// absl::discrete_distribution
///
/// A discrete distribution produces random integers i, where 0 <= i < n
/// distributed according to the discrete probability function:
///
///     P(i|p0,...,pn-1)=pi
///
/// This class is an implementation of discrete_distribution (see
/// [rand.dist.samp.discrete]).
///
/// The algorithm used is Walker's Aliasing algorithm, described in Knuth, Vol 2.
/// absl::discrete_distribution takes O(N) time to precompute the probabilities
/// (where N is the number of possible outcomes in the distribution) at
/// construction, and then takes O(1) time for each variate generation.  Many
/// other implementations also take O(N) time to construct an ordered sequence of
/// partial sums, plus O(log N) time per variate to binary search.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct discrete_distribution {
    pub param: discrete_distribution_param_type,
}

impl discrete_distribution {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { param: discrete_distribution_param_type::new_move(other.param.p()) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { param: discrete_distribution_param_type::new_copy(other.param.p()) }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.param.assign_move(other.param.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.param.destroy(); }

    #[inline]
    pub unsafe fn construct(&self) { self.param.construct(); }

    #[inline]
    pub unsafe fn construct_with_begin(&self, begin: __wrap_iter<Ptr<f64>>, end: __wrap_iter<Ptr<f64>>) {
        self.param.construct_with_begin(begin, end);
    }

    /// generating functions
    #[inline]
    pub unsafe fn call<URBG: Copy>(&self, g: Ptr<URBG>) -> i32
    where
        FastUniformBits<u32>: Generate<URBG, u32>,
    {
        // NOLINT(runtime/references)
        self.call_with_param_type(g, self.param.p())
    }

    pub unsafe fn call_with_param_type<URBG: Copy>(&self, g: Ptr<URBG>, p: Ptr<discrete_distribution_param_type>) -> i32
    where
        FastUniformBits<u32>: Generate<URBG, u32>,
    {
        let idx = Ptr::to(&mut uniform_int_distribution::<i32, u32>::new(0, p.n() as i32)).call(g);
        let q = p.q.index(idx as usize);
        let selected = Ptr::to(&mut bernoulli_distribution::new(q.first)).call(g);
        if selected { idx } else { q.second as i32 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct discrete_distribution_param_type {
    /// normalized probabilities
    pub p: vector<f64, allocator<f64>>,
    /// (acceptance, alternate) pairs
    pub q: VectorF64Pair,
}

impl discrete_distribution_param_type {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().p = vector::<f64, allocator<f64>>::new();
        self.m().q = VectorF64Pair::new();
        self.init();
    }

    #[inline]
    pub unsafe fn construct_with_begin(&self, begin: __wrap_iter<Ptr<f64>>, end: __wrap_iter<Ptr<f64>>) {
        self.m().p = vector::with_first_first_wrap_iter(begin, end);
        self.m().q = VectorF64Pair::new();
        self.init();
    }

    #[inline]
    pub unsafe fn n(&self) -> usize { self.p.size().wrapping_sub(1) }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.p.assign_move(other.p.p());
        self.q.assign_move(other.q.p());
        self.p()
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { p: vector::new_move(other.p.p()), q: VectorF64Pair::new_move(other.q.p()) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { p: vector::new_copy(other.p.p()), q: VectorF64Pair::new_copy_vector_3(other.q.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.q.destroy();
        self.p.destroy();
    }

    pub unsafe fn init(&self) {
        if self.p.empty() {
            self.p.push_back_move(1.0);
            self.q.emplace_back_with_2_args::<f64, i32, _, _>(1.0, 0);
        } else {
            rt::temp!(t, VectorF64Pair);
            self.q.assign_move({
                init_discrete_distribution(t.p().raw(), self.p.p().raw());
                t.live()
            });
        }
    }
}

impl rt::Destroy for discrete_distribution {
    #[inline(always)]
    unsafe fn destroy(this: *mut discrete_distribution) { discrete_distribution::destroy(&*this) }
}
