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
// -----------------------------------------------------------------------------
// File: bit_gen_ref.h
// -----------------------------------------------------------------------------
//
// This header defines a bit generator "reference" class, for use in interfaces
// that take both Abseil (e.g. `absl::BitGen`) and standard library (e.g.
// `std::mt19937`) bit generators.
//
// From third_party/abseil-cpp/absl/random/bit_gen_ref.h

use crate::lib::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::absl::random::internal::fast_uniform_bits::{
    FastUniformBits, GENERATE_ITERS_MT19937, GENERATE_SHIFT_MT19937,
};
use crate::lib::random::MersenneTwisterEngine32;
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::Call;

/// -----------------------------------------------------------------------------
/// absl::BitGenRef
/// -----------------------------------------------------------------------------
///
/// `absl::BitGenRef` is a type-erasing class that provides a generator-agnostic
/// non-owning "reference" interface for use in place of any specific uniform
/// random bit generator (URBG). This class may be used for both Abseil
/// (e.g. `absl::BitGen`, `absl::InsecureBitGen`) and Standard library (e.g
/// `std::mt19937`, `std::minstd_rand`) bit generators.
///
/// Like other reference classes, `absl::BitGenRef` does not own the
/// underlying bit generator, and the underlying instance must outlive the
/// `absl::BitGenRef`.
///
/// `absl::BitGenRef` is particularly useful when used with an
/// `absl::MockingBitGen` to test specific paths in functions which use random
/// values.
///
/// Example:
///    void TakesBitGenRef(absl::BitGenRef gen) {
///      int x = absl::uniform<int>(gen, 0, 1000);
///    }
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitGenRef {
    pub t_erased_gen_ptr: usize,
    pub mock_call: Option<unsafe extern "C" fn(usize, usize, *mut rt::c_void, *mut rt::c_void) -> bool>,
    pub generate_impl_fn: Option<unsafe extern "C" fn(usize) -> usize>,
}

impl BitGenRef {
    #[inline]
    pub unsafe fn new(gen_: *mut MersenneTwisterEngine32) -> Self {
        Self {
            t_erased_gen_ptr: gen_ as usize,
            mock_call: rt::c_callback(Some(
                Self::not_a_mock_plain as unsafe fn(usize, usize, *mut rt::c_void, *mut rt::c_void) -> bool,
            )),
            generate_impl_fn: rt::c_callback(Some(Self::impl_fn as unsafe fn(usize) -> usize)),
        }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize { rt::known((*this).generate_impl_fn)((*this).t_erased_gen_ptr) }

    #[inline]
    pub unsafe fn impl_fn(ptr: usize) -> usize {
        // Ensure that the return values from operator() fill the entire
        // range promised by result_type, min() and max().
        let mut fast_uniform_bits = rt::room!(FastUniformBits<usize>);
        FastUniformBits::<usize>::call::<MersenneTwisterEngine32, { GENERATE_ITERS_MT19937 }, { GENERATE_SHIFT_MT19937 }>(
            &raw mut fast_uniform_bits,
            ptr as *mut MersenneTwisterEngine32,
        )
    }

    #[inline]
    pub unsafe fn not_a_mock(p1: usize, p2: FastTypeIdType, p3: *mut rt::c_void, p4: *mut rt::c_void) -> bool { false }

    pub unsafe fn not_a_mock_plain(p0: usize, p1: usize, p2: *mut rt::c_void, p3: *mut rt::c_void) -> bool {
        Self::not_a_mock(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn invoke_mock(
        this: *mut Self,
        key_id: FastTypeIdType,
        args_tuple: *mut rt::c_void,
        result: *mut rt::c_void,
    ) -> bool {
        if rt::fn_address(rt::plain_callback::<
            _,
            Option<unsafe fn(usize, usize, *mut rt::c_void, *mut rt::c_void) -> bool>,
        >((*this).mock_call))
            == rt::fn_address(
                Self::not_a_mock_plain as unsafe fn(usize, usize, *mut rt::c_void, *mut rt::c_void) -> bool,
            )
        {
            // avoids an indirect call.
            return false;
        }
        rt::known((*this).mock_call)((*this).t_erased_gen_ptr, rt::same_bytes(key_id), args_tuple, result)
    }
}

impl Call for BitGenRef {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> usize { BitGenRef::call(this) }
}
