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

use crate::lib::tuple;
use crate::lib::tuple::{apply_5, tuple_0};
use crate::lib::type_traits::{CallWithMin, CallWithTest};
use crate::src::compiler::turboshaft::assembler;
use crate::src::compiler::turboshaft::operations::Get;
use crate::src::objects::backing_store;
use crate::src::regexp::regexp_bytecode_generator;
use crate::third_party::fuzztest::src::fuzztest::internal::register_absl_fuzzing_mocks::{Call, ImplUniform};

/// Historical note: Abseil once provided implementations of these
/// abstractions for platforms that had not yet provided them. Those
/// platforms are no longer supported. New code should simply use the
/// the ones from std directly.
#[inline]
pub unsafe fn apply_ref_2<T: Copy, U: Copy, V: Copy, W: Copy>(f: *mut T, t: *mut U) -> V
where
    T: CallWithTest<*mut T, W, V, (), (), (), (), (), (), (), (), (), ()>,
    *mut U: Get<W>,
{
    tuple::apply_ref_2::<T, U, V, W>(f, t)
}

#[inline]
pub unsafe fn apply_ref<T: Copy, U: Copy, V: Copy>(f: *mut T, t: *mut U) -> V
where
    T: CallWithMin<*mut T, V, V>,
    *mut U: regexp_bytecode_generator::Get<V, 0, V, V> + regexp_bytecode_generator::Get<V, 1, V, V>,
{
    tuple::apply_ref::<T, U, V>(f, t)
}

#[inline]
pub unsafe fn apply<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(f: *mut T, t: *mut U) -> V
where
    T: Call<W, X, V>,
    *mut U:
        assembler::Get<*mut W, 0, W, X, X> + assembler::Get<*mut X, 1, W, X, X> + assembler::Get<*mut X, 2, W, X, X>,
{
    apply_5::<*mut T, *mut U, V, *mut T, W, X, 0, 0, 0, 0, 0, 0, 0, 0, 0>(f, t)
}

#[inline]
pub unsafe fn apply_impl_uniform<T: Copy>(f: *mut ImplUniform<T>, t: tuple_0) -> T
where
    ImplUniform<T>: backing_store::Call<*mut ImplUniform<T>, T>,
{
    tuple::apply_impl_uniform::<T>(f, t)
}
