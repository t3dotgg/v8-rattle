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

use crate::lib::algorithm::InvokeGetArgumentValuesAsTupleClosure;
use crate::lib::tuple::{GetBigint, InvokeI8, InvokeResolveAllClosure, apply_2, apply_3, apply_4, apply_7, tuple_0};
use crate::lib::type_traits::Call;
use crate::src::regexp::regexp_bytecode_generator::{Get, GetI8};
use crate::third_party::fuzztest::src::fuzztest::internal::register_absl_fuzzing_mocks::ImplUniform;
use rt::{Place as _, Ptr, Text as _};

/// Historical note: Abseil once provided implementations of these
/// abstractions for platforms that had not yet provided them. Those
/// platforms are no longer supported. New code should simply use the
/// the ones from std directly.
#[inline]
pub unsafe fn apply_ref_2<T: Copy, U: Copy, V: Copy, W: Copy>(f: Ptr<T>, t: Ptr<U>) -> V
where
    Ptr<T>: InvokeResolveAllClosure<W, V, Ptr<T>, Ptr<W>, (), 0, 0, 0>,
    Ptr<U>: GetBigint<W>,
{
    apply_7::<Ptr<T>, _, _, _, W, (), 0, 0, 0>(f, t)
}

#[inline]
pub unsafe fn apply_ref<T: Copy, U: Copy, V: Copy>(f: Ptr<T>, t: Ptr<U>) -> V
where
    Ptr<T>: InvokeGetArgumentValuesAsTupleClosure<V, V, V, Ptr<T>, Ptr<V>, Ptr<V>, (), 0, 0, 0, 0, 0, 0>,
    Ptr<U>: Get<V, 0, V, V> + Get<V, 1, V, V>,
{
    apply_2::<Ptr<T>, _, _, _, _, V, V, (), 0, 0, 0, 0, 0, 0>(f, t)
}

#[inline]
pub unsafe fn apply<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(f: Ptr<T>, t: Ptr<U>) -> V
where
    Ptr<T>: InvokeI8<W, X, V, Ptr<T>, Ptr<W>, Ptr<X>>,
    Ptr<U>: GetI8<W, 0, W, X, X> + GetI8<X, 1, W, X, X> + GetI8<X, 2, W, X, X>,
{
    apply_3::<Ptr<T>, _, _, _, _, W, X>(f, t)
}

#[inline]
pub unsafe fn apply_impl_uniform<T: Copy>(f: Ptr<ImplUniform<T>>, t: tuple_0) -> T
where
    ImplUniform<T>: Call<T>,
{
    apply_4(f, t)
}
