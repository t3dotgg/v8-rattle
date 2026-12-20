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
use crate::lib::absl::random::internal::fast_uniform_bits;
use crate::lib::absl::random::internal::fast_uniform_bits::FastUniformBits;
use crate::lib::absl::random::uniform_int_distribution::{Call, uniform_int_distribution};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::vector::{VectorF64Pair, vector};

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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { param: discrete_distribution_param_type::new_copy(&raw const (*other).param) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { param: discrete_distribution_param_type::new_move(&raw mut (*other).param) }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        discrete_distribution_param_type::assign_move(&raw mut (*this).param, &raw mut (*other).param);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { discrete_distribution_param_type::destroy(&raw mut (*this).param); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) { discrete_distribution_param_type::construct(&raw mut (*this).param); }

    #[inline]
    pub unsafe fn construct_with_begin(this: *mut Self, begin: __wrap_iter<*mut f64>, end: __wrap_iter<*mut f64>) {
        discrete_distribution_param_type::construct_with_begin(&raw mut (*this).param, begin, end);
    }

    /// generating functions
    #[inline]
    pub unsafe fn call<URBG: Copy, const N: usize, const M: usize>(this: *mut Self, g: *mut URBG) -> i32
    where
        FastUniformBits<u32>: Call<URBG, u32, N, 0, 0>,
        URBG: fast_uniform_bits::Call,
    {
        // NOLINT(runtime/references)
        Self::call_with_p::<URBG, N, M>(this, g, &raw const (*this).param)
    }

    pub unsafe fn call_with_p<URBG: Copy, const N: usize, const M: usize>(
        this: *mut Self,
        g: *mut URBG,
        p: *const discrete_distribution_param_type,
    ) -> i32
    where
        FastUniformBits<u32>: Call<URBG, u32, N, 0, 0>,
        URBG: fast_uniform_bits::Call,
    {
        let idx = uniform_int_distribution::<i32, u32>::call::<URBG, N>(
            &mut uniform_int_distribution::<i32, u32>::new(0, discrete_distribution_param_type::n(p) as i32),
            g,
        );
        let q = VectorF64Pair::index(&raw const (*p).q, idx as usize);
        let selected = bernoulli_distribution::call::<URBG, M>(&mut bernoulli_distribution::new((*q).first), g);
        if selected { idx } else { (*q).second as i32 }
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
    pub unsafe fn construct(this: *mut Self) {
        (*this).p = vector::<f64, allocator<f64>>::new();
        (*this).q = VectorF64Pair::new();
        Self::init(this);
    }

    #[inline]
    pub unsafe fn construct_with_begin(this: *mut Self, begin: __wrap_iter<*mut f64>, end: __wrap_iter<*mut f64>) {
        (*this).p = vector::<f64, allocator<f64>>::with_first_first::<__wrap_iter<*mut f64>, *mut f64>(begin, end);
        (*this).q = VectorF64Pair::new();
        Self::init(this);
    }

    #[inline]
    pub unsafe fn n(this: *const Self) -> usize {
        vector::<f64, allocator<f64>>::size(&raw const (*this).p).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        vector::<f64, allocator<f64>>::assign_move(&raw mut (*this).p, &raw mut (*other).p);
        VectorF64Pair::assign_move(&raw mut (*this).q, &raw mut (*other).q);
        this
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            p: vector::<f64, allocator<f64>>::new_copy(&raw const (*other).p),
            q: VectorF64Pair::new_copy_vector_4(&raw const (*other).q),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            p: vector::<f64, allocator<f64>>::new_move(&raw mut (*other).p),
            q: VectorF64Pair::new_move(&raw mut (*other).q),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorF64Pair::destroy(&raw mut (*this).q);
        vector::<f64, allocator<f64>>::destroy(&raw mut (*this).p);
    }

    pub unsafe fn init(this: *mut Self) {
        if vector::<f64, allocator<f64>>::empty(&raw const (*this).p) {
            vector::<f64, allocator<f64>>::push_back_move(&raw mut (*this).p, 1.0);
            VectorF64Pair::emplace_back::<f64, i32, f64, i32>(&raw mut (*this).q, 1.0, 0);
        } else {
            {
                rt::temp!(t, VectorF64Pair);
                init_discrete_distribution(t.p(), &raw mut (*this).p);
                VectorF64Pair::assign_move(&raw mut (*this).q, t.live());
            }
        }
    }
}

impl rt::Destroy for discrete_distribution {
    #[inline(always)]
    unsafe fn destroy(this: *mut discrete_distribution) { discrete_distribution::destroy(this) }
}
