// Copyright 2025 Google LLC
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
// From third_party/fuzztest/src/fuzztest/internal/domains/utf.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_vector_i32_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_i32;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::rune::{Runeerror, chartorune, runetochar};

/// Encode a sequence of code points as UTF-8 string.
pub unsafe fn EncodeAsUTF8(ret: *mut basic_string<i8>, code_points: *const vector_i32) {
    <basic_string<i8>>::ctor(ret);
    let _out = rt::guard(ret);
    <basic_string<i8>>::__Cr_reserve_usize_7eeac(ret, vector_i32::size(code_points));
    for c in rt::values(vector_i32::begin_const(code_points).__i_, vector_i32::end_const(code_points).__i_) {
        if (c as u32) < 0xD800 || (c >= 0xE000 && c <= 0x10FFFF) {
            let mut buf = rt::room!([i8; 4]);
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_i8_ptr(
                    t_1.p(),
                    &raw mut buf as *const i8,
                    runetochar(&raw mut buf as *mut i8, &raw const c) as usize,
                    rt::zeroed!(allocator<i8>),
                );
                <basic_string<i8>>::append_string_ref(ret, t_1.live());
            }
        } else {
            <basic_string<i8>>::append_i8_ptr_usize(
                ret,
                EncodeAsUTF8_ReplacementChars.p() as *const i8,
                size_of::<[i8; 3]>(),
            );
        }
    }
    core::mem::forget(_out);
}

pub static EncodeAsUTF8_ReplacementChars: rt::Const<[i8; 3]> = rt::Const::new([-17, -65, -67]);

/// Decode a UTF-8 string into a sequence of code points. Returns nullopt if the
/// string is not valid UTF-8.
pub unsafe fn DecodeFromUTF8(
    ret: *mut __Cr_optional_695cf<vector_i32, __optional_move_base_vector_i32_0>,
    utf8: *const basic_string<i8>,
) {
    let mut out = vector_i32::new();
    let _out = rt::guard(&raw mut out);
    let mut in_ = <basic_string<i8>>::to_string_view(utf8);
    vector_i32::__Cr_reserve_usize_4df19(&raw mut out, in_.size());
    while !in_.empty() {
        let mut r: i32 = 0;
        let len = chartorune(&raw mut r, in_.data());
        vector_i32::__Cr_push_back_T_7444b(&raw mut out, r);
        if r == Runeerror as i32 && len != 3 {
            *ret =
                __Cr_optional_695cf::<vector_i32, __optional_move_base_vector_i32_0>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut in_, len as usize);
    }
    *ret = __Cr_optional_695cf::<vector_i32, __optional_move_base_vector_i32_0>::__Cr_new_T_389_1142f(&raw mut out);
}
