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

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8,
    op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::{WebSafeBase64Escape, WebSafeBase64Unescape, ctor_i8_ptr_i32_i8_ptr, getenv, op_shl_string_view};
use crate::lib::__algorithm::generate::generate___wrap_iter_u32_ptr_Lambda;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_695cf, __optional_move_base_vector_u32_0, __optional_storage_base_vector_u32,
};
use crate::lib::__random::seed_seq::seed_seq;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_BigO;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::Uniform_u32_BitGen_ref;
use crate::lib::third_party::abseil_cpp::absl::random::random::BitGen;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;

pub unsafe fn MakeSeedMaterial(ret: *mut vector_BigO) {
    rt::local!(gen_, BitGen);
    BitGen::ctor(gen_);
    vector_BigO::__Cr_ctor_usize_44d9b(ret, 256 / (8 * size_of::<u32>()));
    let _seed_material = rt::guard(ret);
    generate___wrap_iter_u32_ptr_Lambda(
        vector_BigO::begin(ret),
        vector_BigO::end(ret),
        MakeSeedMaterial_Lambda { gen_ },
    );
    core::mem::forget(_seed_material);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeSeedMaterial_Lambda {
    pub gen_: *mut BitGen,
}

impl MakeSeedMaterial_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u32 { Uniform_u32_BitGen_ref((*this).gen_) }
}

pub unsafe fn GetFromEnvOrMakeSeedMaterial(ret: *mut vector_BigO, env_var: basic_string_view<i8, char_traits_i8>) {
    let encoded_seed_material = getenv(env_var.data()) as *const i8;
    if encoded_seed_material.is_null() {
        MakeSeedMaterial(ret);
        return;
    }
    rt::local!(seed_material, __Cr_optional_695cf<vector_BigO, __optional_move_base_vector_u32_0>);
    DecodeSeedMaterial(
        seed_material,
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(encoded_seed_material),
    );
    let _seed_material = rt::guard(seed_material);
    {
        rt::temp!(t_1, LogMessageFatal);
        if !__optional_storage_base_vector_u32::__Cr_has_value_const_c7ad7(
            &raw const (*seed_material).base.base.base.base.base,
        ) {
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/seed_seq.cc".as_ptr(),
                55,
                c"seed_material.has_value()".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl_string_view(
                LogMessage::op_shl_i8_array_ref::<62>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Failed to decode seed material from the environment variable ".as_ptr() as *const [i8; 62],
                ),
                env_var,
            ));
        }
    }
    *ret = vector_BigO::__Cr_new_T_8c437(
        __Cr_optional_695cf::<vector_BigO, __optional_move_base_vector_u32_0>::__Cr_op_deref_a3bed(seed_material),
    );
}

/// Returns the seed sequence decoded from the value associated with the
/// environment variable `env_var`. If the environment variable `env_var` is not
/// set in the environment, returns a new random seed sequence. In either case,
/// outputs the encoding of the returned seed sequence to `out`.
///
/// Note: The return type is `std::seed_seq`, and not `absl::SeedSeq`, since
/// Abseil doesn't guarantee seed stability
/// (https://abseil.io/docs/cpp/guides/random#seed-stability).
pub unsafe fn GetFromEnvOrMakeSeedSeq(
    ret: *mut seed_seq,
    out: *mut ostream,
    env_var: basic_string_view<i8, char_traits_i8>,
) {
    rt::local!(seed_material, vector_BigO);
    GetFromEnvOrMakeSeedMaterial(seed_material, env_var);
    let _seed_material = rt::guard(seed_material);
    rt::local!(encoded_seed_material, basic_string<i8>);
    EncodeSeedMaterial(encoded_seed_material, <Span<u32>>::new_T_247(seed_material));
    let _encoded_seed_material = rt::guard(encoded_seed_material);
    op_shl_char_traits_i8(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8(out, env_var), c"=".as_ptr()),
            encoded_seed_material,
        ),
        b'\n' as i8,
    );
    seed_seq::ctor___wrap_iter_const_u32_ptr(
        ret,
        vector_BigO::begin_const(seed_material),
        vector_BigO::end_const(seed_material),
    );
}

/// Returns an encoding of `seed_material` as a displayable string.
///
/// Note: This function is exported so that it can be used in unit tests. Client
/// code should use `GetFromEnvOrMakeSeedSeq()` instead.
pub unsafe fn EncodeSeedMaterial(ret: *mut basic_string<i8>, seed_material: Span<u32>) {
    WebSafeBase64Escape(
        ret,
        basic_string_view::<i8, char_traits_i8>::new_T(
            seed_material.data() as *const i8,
            seed_material.size().wrapping_mul(size_of::<u32>()),
        ),
    );
}

/// Returns a sequence of integers decoded from `seed_material`.  If
/// `seed_material` is not an encoding of a sequence of integers obtained from
/// `EncodeSeedMaterial()`, returns `std::nullopt`.
///
/// Note: This function is exported so that it can be used in unit tests. Client
/// code should use `GetFromEnvOrMakeSeedSeq()` instead.
pub unsafe fn DecodeSeedMaterial(
    ret: *mut __Cr_optional_695cf<vector_BigO, __optional_move_base_vector_u32_0>,
    seed_material: basic_string_view<i8, char_traits_i8>,
) {
    rt::local!(unescaped, basic_string<i8>);
    <basic_string<i8>>::ctor(unescaped);
    let _unescaped = rt::guard(unescaped);
    if !WebSafeBase64Unescape(seed_material, unescaped) {
        *ret = __Cr_optional_695cf::<vector_BigO, __optional_move_base_vector_u32_0>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    rt::local!(decoded_seed_material, vector_BigO);
    vector_BigO::__Cr_ctor_usize_44d9b(
        decoded_seed_material,
        <basic_string<i8>>::__Cr_size_const_a6eef(unescaped)
            .wrapping_add(DecodeSeedMaterial_kBlockSize)
            .wrapping_sub(1)
            / DecodeSeedMaterial_kBlockSize,
    );
    let _decoded_seed_material = rt::guard(decoded_seed_material);
    rt::memcpy(
        vector_BigO::op_index(decoded_seed_material, 0) as *mut rt::c_void,
        <basic_string<i8>>::__Cr_data_2ff9e(unescaped) as *const rt::c_void,
        <basic_string<i8>>::__Cr_size_const_a6eef(unescaped),
    );
    *ret = __Cr_optional_695cf::<vector_BigO, __optional_move_base_vector_u32_0>::__Cr_new_T_389_1142f(
        decoded_seed_material,
    );
}

pub const DecodeSeedMaterial_kBlockSize: usize = size_of::<u32>();
