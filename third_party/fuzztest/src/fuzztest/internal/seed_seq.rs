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
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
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

pub unsafe fn make_seed_material(ret: *mut vector<u32, allocator<u32>>) {
    rt::local!(gen_ = BitGen::construct());
    *ret = vector::<u32, allocator<u32>>::with_n(256 / (8 * size_of::<u32>()));
    let _seed_material = rt::guard(ret);
    generate(
        vector::<u32, allocator<u32>>::begin_mut(ret),
        vector::<u32, allocator<u32>>::end_mut(ret),
        MakeSeedMaterialClosure { gen_ },
    );
    core::mem::forget(_seed_material);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeSeedMaterialClosure {
    pub gen_: *mut BitGen,
}

impl MakeSeedMaterialClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u32 { uniform((*this).gen_) }
}

pub unsafe fn get_from_env_or_make_seed_material(ret: *mut vector<u32, allocator<u32>>, env_var: string_view) {
    let encoded_seed_material = getenv(env_var.data()) as *const i8;
    if encoded_seed_material.is_null() {
        make_seed_material(ret);
        return;
    }
    rt::object!(OptionalU32Vector, seed_material = decode_seed_material(string_view::from_s(encoded_seed_material)));
    {
        rt::temp!(t, LogMessageFatal);
        if !OptionalStorageBaseU32Vector::has_value(&raw const (*seed_material).base.base.base.base.base) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/seed_seq.cc".as_ptr(),
                55,
                c"seed_material.has_value()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(shl_string_view(
                LogMessage::shl_i8::<62>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Failed to decode seed material from the environment variable \0"),
                ),
                env_var,
            ));
        }
    }
    *ret = vector::<u32, allocator<u32>>::new_move(OptionalU32Vector::deref_move(seed_material));
}

/// Returns the seed sequence decoded from the value associated with the
/// environment variable `env_var`. If the environment variable `env_var` is not
/// set in the environment, returns a new random seed sequence. In either case,
/// outputs the encoding of the returned seed sequence to `out`.
///
/// Note: The return type is `std::seed_seq`, and not `absl::SeedSeq`, since
/// Abseil doesn't guarantee seed stability
/// (https://abseil.io/docs/cpp/guides/random#seed-stability).
pub unsafe fn get_from_env_or_make_seed_seq(ret: *mut seed_seq, out: *mut ostream, env_var: string_view) {
    rt::object!(vector<u32, allocator<u32>>, seed_material = get_from_env_or_make_seed_material(env_var));
    rt::object!(string, encoded_seed_material = encode_seed_material(<Span<u32>>::from_vector(seed_material)));
    print_i8(
        print_string(print_str(print_string_view(out, env_var), c"=".as_ptr()), encoded_seed_material),
        b'\n' as i8,
    );
    *ret = seed_seq::new(
        vector::<u32, allocator<u32>>::begin(seed_material),
        vector::<u32, allocator<u32>>::end(seed_material),
    );
}

/// Returns an encoding of `seed_material` as a displayable string.
///
/// Note: This function is exported so that it can be used in unit tests. Client
/// code should use `get_from_env_or_make_seed_seq()` instead.
pub unsafe fn encode_seed_material(ret: *mut string, seed_material: Span<u32>) {
    web_safe_base64_escape(
        ret,
        string_view::with_s(seed_material.data() as *const i8, seed_material.size().wrapping_mul(size_of::<u32>())),
    );
}

/// Returns a sequence of integers decoded from `seed_material`.  If
/// `seed_material` is not an encoding of a sequence of integers obtained from
/// `encode_seed_material()`, returns `std::nullopt`.
///
/// Note: This function is exported so that it can be used in unit tests. Client
/// code should use `get_from_env_or_make_seed_seq()` instead.
pub unsafe fn decode_seed_material(ret: *mut OptionalU32Vector, seed_material: string_view) {
    rt::scoped!(string, unescaped = string::new());
    if !web_safe_base64_unescape(seed_material, &raw mut unescaped) {
        *ret = OptionalU32Vector::from_nullopt_t(NULLOPT);
        return;
    }
    rt::scoped!(vector<u32, allocator<u32>>, decoded_seed_material = vector::<u32, allocator<u32>>::with_n(string::size(&raw const unescaped).wrapping_add(BLOCK_SIZE).wrapping_sub(1) / BLOCK_SIZE));
    rt::memcpy(
        vector::<u32, allocator<u32>>::index_mut(&raw mut decoded_seed_material, 0) as *mut rt::c_void,
        string::data_mut(&raw mut unescaped) as *const rt::c_void,
        string::size(&raw const unescaped),
    );
    *ret = OptionalU32Vector::from_v(&raw mut decoded_seed_material);
}

pub const BLOCK_SIZE: usize = size_of::<u32>();
