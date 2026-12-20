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
// From third_party/abseil-cpp/absl/utility/utility.h

use crate::lib::tuple::{Get, apply_5, tuple, tuple_2, tuple_5};
use crate::lib::type_traits::Invoke;
use crate::src::api::api;
use crate::src::maglev::maglev_graph_builder::Call;
use crate::third_party::fuzztest::src::fuzztest::internal::register_absl_fuzzing_mocks;
use crate::third_party::fuzztest::src::fuzztest::internal::register_absl_fuzzing_mocks::ImplUniform;

/// Historical note: Abseil once provided implementations of these
/// abstractions for platforms that had not yet provided them. Those
/// platforms are no longer supported. New code should simply use the
/// the ones from std directly.
#[inline]
pub unsafe fn apply_ref<T: Copy, U: Copy, V: Copy>(f: *mut T, t: *mut tuple<U>) -> V
where
    T: Call<*mut T, U, V, (), (), (), (), (), (), (), (), (), ()>,
{
    crate::lib::tuple::apply_ref::<T, U, V>(f, t)
}

#[inline]
pub unsafe fn apply_ref_2<T: Copy, U: Copy>(f: *mut T, t: *mut tuple_2<U, U>) -> U
where
    *mut T: Invoke<U, U, U, *mut T, *mut U, *mut U, 0, 0, 0, 0, 0, 0>,
{
    crate::lib::tuple::apply::<*mut T, *mut tuple_2<U, U>, U, *mut T, *mut tuple_2<U, U>, U, *mut U, 0, 0, 0, 0, 0, 0>(
        f, t,
    )
}

#[inline]
pub unsafe fn apply<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(f: *mut T, t: *mut U) -> V
where
    T: register_absl_fuzzing_mocks::Call<W, X, V>,
    *mut U: Get<*mut W, 0, W, X, X> + Get<*mut X, 1, W, X, X> + Get<*mut X, 2, W, X, X>,
{
    apply_5::<*mut T, *mut U, V, *mut T, W, X, 0, 0, 0, 0, 0, 0, 0, 0, 0>(f, t)
}

#[inline]
pub unsafe fn apply_impl_uniform_ref<T: Copy>(f: *mut ImplUniform<T>, t: tuple_5) -> T
where
    ImplUniform<T>: api::Call<*mut ImplUniform<T>, T>,
{
    crate::lib::tuple::apply_impl_uniform_ref::<T>(f, t)
}
