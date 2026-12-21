// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/seed_seq.cc

use crate::imports::{
    construct_with_file_and_failure_msg, getenv, shl_string_view, web_safe_base64_escape, web_safe_base64_unescape,
};
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::distributions::uniform;
use crate::lib::absl::random::random::BitGen;
use crate::lib::absl::types::span::Span;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalStorageBaseU32Vector, OptionalU32Vector};
use crate::lib::ostream::{ostream, print_i8, print_str, print_string, print_string_view};
use crate::lib::random::seed_seq;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::test_::unittests::copies::lib::algorithm::generate;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn make_seed_material(ret: Ptr<vector<u32, allocator<u32>>>) {
    rt::local!(gen_ = BitGen::construct());
    *ret.m() = vector::<u32, allocator<u32>>::with_n(256 / (8 * size_of::<u32>()));
    let _seed_material = rt::guard(ret);
    generate(ret.begin_mut(), ret.end_mut(), MakeSeedMaterialClosure { gen_ });
    core::mem::forget(_seed_material);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeSeedMaterialClosure {
    pub gen_: Ptr<BitGen>,
}

impl MakeSeedMaterialClosure {
    #[inline]
    pub unsafe fn call(&self) -> u32 { uniform(self.gen_) }
}

pub unsafe fn get_from_env_or_make_seed_material(ret: Ptr<vector<u32, allocator<u32>>>, env_var: string_view) {
    let encoded_seed_material = Ptr::new(getenv(env_var.data().raw()));
    if encoded_seed_material.is_null() {
        make_seed_material(ret);
        return;
    }
    rt::object!(
        OptionalU32Vector,
        seed_material = decode_seed_material(string_view::from_value(encoded_seed_material))
    );
    if !OptionalStorageBaseU32Vector::has_value(&seed_material.base) {
        rt::temp!(t, LogMessageFatal);
        construct_with_file_and_failure_msg(
            t.p().raw(),
            c"../../third_party/fuzztest/src/fuzztest/internal/seed_seq.cc".as_ptr(),
            55,
            c"seed_material.has_value()".as_ptr(),
        );
        rt::zeroed!(Voidify).and(Ptr::new(shl_string_view(
            t.live()
                .internal_stream()
                .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                .shl_i8::<62>(Ptr::new(rt::literal(b"Failed to decode seed material from the environment variable \0")))
                .raw(),
            rt::same_bytes(env_var),
        )));
    }
    *ret.m() = vector::new_move((*seed_material).deref_move());
}

/// Returns the seed sequence decoded from the value associated with the
/// environment variable `env_var`. If the environment variable `env_var` is not
/// set in the environment, returns a new random seed sequence. In either case,
/// outputs the encoding of the returned seed sequence to `out`.
///
/// Note: The return type is `std::seed_seq`, and not `absl::SeedSeq`, since
/// Abseil doesn't guarantee seed stability
/// (https://abseil.io/docs/cpp/guides/random#seed-stability).
pub unsafe fn get_from_env_or_make_seed_seq(ret: Ptr<seed_seq>, out: Ptr<ostream>, env_var: string_view) {
    rt::object!(vector<u32, allocator<u32>>, seed_material = get_from_env_or_make_seed_material(env_var));
    rt::object!(string, encoded_seed_material = encode_seed_material(Span::from_vector(seed_material)));
    print_i8(print_string(print_str(print_string_view(out, env_var), c"=".p()), encoded_seed_material), b'\n' as i8);
    *ret.m() = seed_seq::new(seed_material.begin(), seed_material.end());
}

/// Returns an encoding of `seed_material` as a displayable string.
///
/// Note: This function is exported so that it can be used in unit tests. Client
/// code should use `get_from_env_or_make_seed_seq()` instead.
pub unsafe fn encode_seed_material(ret: Ptr<string>, seed_material: Span<u32>) {
    web_safe_base64_escape(
        ret.raw(),
        rt::same_bytes(string_view::with_value(
            seed_material.data().cast(),
            seed_material.size().wrapping_mul(size_of::<u32>()),
        )),
    );
}

/// Returns a sequence of integers decoded from `seed_material`.  If
/// `seed_material` is not an encoding of a sequence of integers obtained from
/// `encode_seed_material()`, returns `std::nullopt`.
///
/// Note: This function is exported so that it can be used in unit tests. Client
/// code should use `get_from_env_or_make_seed_seq()` instead.
pub unsafe fn decode_seed_material(ret: Ptr<OptionalU32Vector>, seed_material: string_view) {
    rt::scoped!(string, unescaped = string::new());
    if !web_safe_base64_unescape(rt::same_bytes(seed_material), unescaped.p().raw()) {
        *ret.m() = OptionalU32Vector::from_nullopt_t(NULLOPT);
        return;
    }
    rt::scoped!(vector<u32, allocator<u32>>, decoded_seed_material = vector::<u32, allocator<u32>>::with_n(unescaped.size().wrapping_add(BLOCK_SIZE).wrapping_sub(1) / BLOCK_SIZE));
    rt::memcpy(
        decoded_seed_material.index_mut(0).cast::<rt::c_void>(),
        unescaped.data_mut().cast::<rt::c_void>(),
        unescaped.size(),
    );
    *ret.m() = OptionalU32Vector::from_value(decoded_seed_material.p());
}

pub const BLOCK_SIZE: usize = size_of::<u32>();
