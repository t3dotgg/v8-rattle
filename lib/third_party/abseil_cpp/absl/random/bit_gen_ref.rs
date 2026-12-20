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

use crate::lib::__random::mersenne_twister_engine::mt19937;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::third_party::abseil_cpp::absl::random::internal::fast_uniform_bits::FastUniformBits;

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
///      int x = absl::Uniform<int>(gen, 0, 1000);
///    }
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitGenRef {
    pub t_erased_gen_ptr_: usize,
    pub mock_call_: Option<unsafe extern "C" fn(usize, usize, *mut rt::c_void, *mut rt::c_void) -> bool>,
    pub generate_impl_fn_: Option<unsafe extern "C" fn(usize) -> usize>,
}

impl BitGenRef {
    #[inline]
    pub unsafe fn new_mt19937_ref_mt19937(gen_: *mut mt19937) -> Self {
        Self {
            t_erased_gen_ptr_: gen_ as usize,
            mock_call_: rt::c_callback(Some(
                Self::NotAMock_plain as unsafe fn(usize, usize, *mut rt::c_void, *mut rt::c_void) -> bool,
            )),
            generate_impl_fn_: rt::c_callback(Some(Self::ImplFn_mt19937 as unsafe fn(usize) -> usize)),
        }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize { rt::known((*this).generate_impl_fn_)((*this).t_erased_gen_ptr_) }

    #[inline]
    pub unsafe fn ImplFn_mt19937(ptr: usize) -> usize {
        // Ensure that the return values from operator() fill the entire
        // range promised by result_type, min() and max().
        let mut fast_uniform_bits = rt::room!(FastUniformBits<usize>);
        FastUniformBits::<usize>::random_internal_call_mt19937_mt19937_ref_122_98bcc(
            &raw mut fast_uniform_bits,
            ptr as *mut mt19937,
        )
    }

    #[inline]
    pub unsafe fn NotAMock(p1: usize, p2: FastTypeIdType, p3: *mut rt::c_void, p4: *mut rt::c_void) -> bool { false }

    pub unsafe fn NotAMock_plain(p0: usize, p1: usize, p2: *mut rt::c_void, p3: *mut rt::c_void) -> bool {
        Self::NotAMock(p0, rt::same_bytes(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn InvokeMock(
        this: *mut Self,
        key_id: FastTypeIdType,
        args_tuple: *mut rt::c_void,
        result: *mut rt::c_void,
    ) -> bool {
        if rt::fn_address(rt::plain_callback::<
            _,
            Option<unsafe fn(usize, usize, *mut rt::c_void, *mut rt::c_void) -> bool>,
        >((*this).mock_call_))
            == rt::fn_address(Self::NotAMock_plain as unsafe fn(usize, usize, *mut rt::c_void, *mut rt::c_void) -> bool)
        {
            // avoids an indirect call.
            return false;
        }
        rt::known((*this).mock_call_)((*this).t_erased_gen_ptr_, rt::same_bytes(key_id), args_tuple, result)
    }
}
