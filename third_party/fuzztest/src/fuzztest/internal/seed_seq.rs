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

use crate::imports::{WebSafeBase64Escape, WebSafeBase64Unescape, ctor_i8_ptr_i32_i8_ptr, getenv, op_shl_string_view};
use crate::lib::__algorithm::generate::generate___wrap_iter_u32_ptr_Lambda;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8,
    op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__random::seed_seq::seed_seq;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::Uniform_u32_BitGen_ref;
use crate::lib::third_party::abseil_cpp::absl::random::random::BitGen;
use crate::src::copies::lib::__optional::optional::{__optional_storage_base_vector_u32, optional_vector_u32};
use crate::src::copies::lib::__vector::vector::vector_u32;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::Span_const_u32;

pub unsafe fn MakeSeedMaterial(ret: *mut vector_u32) {
    rt::large!(gen_, BitGen);
    BitGen::ctor(gen_);
    vector_u32::ctor(ret, MakeSeedMaterial_kNumberOfEntropyBits as usize / (8 * size_of::<u32>()));
    let _seed_material = rt::guard(ret);
    generate___wrap_iter_u32_ptr_Lambda(vector_u32::begin(ret), vector_u32::end(ret), MakeSeedMaterial_Lambda { gen_ });
    _seed_material.forget();
}

pub const MakeSeedMaterial_kNumberOfEntropyBits: i32 = 256;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeSeedMaterial_Lambda {
    pub gen_: *mut BitGen,
}

impl MakeSeedMaterial_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u32 { Uniform_u32_BitGen_ref((*this).gen_) }
}

pub unsafe fn GetFromEnvOrMakeSeedMaterial(ret: *mut vector_u32, env_var: string_view) {
    let encoded_seed_material = getenv(env_var.__Cr_data_const_6cc5d()) as *const i8;
    if encoded_seed_material.is_null() {
        MakeSeedMaterial(ret);
        return;
    }
    let mut seed_material = rt::room!(optional_vector_u32);
    DecodeSeedMaterial(&raw mut seed_material, string_view::__Cr_new_i8_ptr_1bb49(encoded_seed_material));
    let _seed_material = rt::guard(&raw mut seed_material);
    {
        rt::temp!(t_1, LogMessageFatal);
        if !__optional_storage_base_vector_u32::has_value(&raw const seed_material.base.base.base.base.base) {
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/seed_seq.cc".as_ptr(),
                55,
                c"seed_material.has_value()".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl_string_view(
                LogMessage::op_shl_62(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Failed to decode seed material from the environment variable ".as_ptr() as *const [i8; 62],
                ),
                env_var,
            ));
        }
    }
    *ret = vector_u32::new_vector_u32_ref(optional_vector_u32::__Cr_op_deref_4ec6b(&raw mut seed_material));
}

pub unsafe fn GetFromEnvOrMakeSeedSeq(ret: *mut seed_seq, out: *mut ostream, env_var: string_view) {
    let mut seed_material = rt::room!(vector_u32);
    GetFromEnvOrMakeSeedMaterial(&raw mut seed_material, env_var);
    let _seed_material = rt::guard(&raw mut seed_material);
    let mut encoded_seed_material = rt::room!(string);
    EncodeSeedMaterial(
        &raw mut encoded_seed_material,
        Span_const_u32::new_vector_u32_void_vector_u32_i32(&raw const seed_material),
    );
    let _encoded_seed_material = rt::guard(&raw mut encoded_seed_material);
    op_shl_char_traits_i8(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8(out, env_var), c"=".as_ptr()),
            &raw const encoded_seed_material,
        ),
        b'\n' as i8,
    );
    seed_seq::ctor___wrap_iter_const_u32_ptr(
        ret,
        vector_u32::begin_const(&raw const seed_material),
        vector_u32::end_const(&raw const seed_material),
    );
}

pub unsafe fn EncodeSeedMaterial(ret: *mut string, seed_material: Span_const_u32) {
    WebSafeBase64Escape(
        ret,
        string_view::new_i8_ptr_usize(
            seed_material.data() as *const i8,
            seed_material.size().wrapping_mul(size_of::<u32>()),
        ),
    );
}

pub unsafe fn DecodeSeedMaterial(ret: *mut optional_vector_u32, seed_material: string_view) {
    let mut unescaped = rt::room!(string);
    string::ctor(&raw mut unescaped);
    let _unescaped = rt::guard(&raw mut unescaped);
    if !WebSafeBase64Unescape(seed_material, &raw mut unescaped) {
        *ret = optional_vector_u32::new(nullopt);
        return;
    }
    let mut decoded_seed_material = rt::room!(vector_u32);
    vector_u32::ctor(
        &raw mut decoded_seed_material,
        string::size(&raw const unescaped).wrapping_add(DecodeSeedMaterial_kBlockSize).wrapping_sub(1)
            / DecodeSeedMaterial_kBlockSize,
    );
    let _decoded_seed_material = rt::guard(&raw mut decoded_seed_material);
    rt::memcpy(
        vector_u32::op_index(&raw mut decoded_seed_material, 0) as *mut rt::c_void,
        string::data(&raw mut unescaped) as *const rt::c_void,
        string::size(&raw const unescaped),
    );
    *ret = optional_vector_u32::new_vector_u32_0(&raw mut decoded_seed_material);
}

pub const DecodeSeedMaterial_kBlockSize: usize = size_of::<u32>();
