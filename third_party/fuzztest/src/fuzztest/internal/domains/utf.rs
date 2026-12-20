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

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::test_::unittests::copies::lib::__optional::optional::optional_vector_i32;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::rune::{Runeerror, chartorune, runetochar};

pub unsafe fn EncodeAsUTF8(ret: *mut string, code_points: *const vector_i32) {
    string::ctor(ret);
    let _out = rt::guard(ret);
    string::reserve(ret, vector_i32::size(code_points));
    for c in rt::values(vector_i32::begin_const(code_points).__i_, vector_i32::end_const(code_points).__i_) {
        if (c as u32) < 0xD800 || (c >= 0xE000 && c <= 0x10FFFF) {
            let mut buf = rt::room!([i8; 4]);
            {
                rt::temp!(t_1, string);
                string::ctor_i8_ptr(
                    t_1.p(),
                    &raw mut buf as *const i8,
                    runetochar(&raw mut buf as *mut i8, &raw const c) as usize,
                    rt::zeroed!(allocator_i8),
                );
                string::append_string_ref(ret, t_1.live())
            };
        } else {
            string::append_i8_ptr_usize(ret, EncodeAsUTF8_ReplacementChars.p() as *const i8, size_of::<[i8; 3]>());
        }
    }
    _out.forget();
}

pub static EncodeAsUTF8_ReplacementChars: rt::Const<[i8; 3]> = rt::Const::new([-17, -65, -67]);

pub unsafe fn DecodeFromUTF8(ret: *mut optional_vector_i32, utf8: *const string) {
    let mut out = vector_i32::new();
    let _out = rt::guard(&raw mut out);
    let mut in_ = string::to_string_view(utf8);
    vector_i32::reserve(&raw mut out, in_.__Cr_size_const_ed89c());
    while !in_.__Cr_empty_const_13357() {
        let mut r: i32 = 0;
        let len = chartorune(&raw mut r, in_.__Cr_data_const_6cc5d());
        vector_i32::__Cr_push_back_i32_ref_d2721(&raw mut out, &raw const r);
        if r == Runeerror as i32 && len != 3 {
            *ret = optional_vector_i32::new_nullopt_t(nullopt);
            return;
        }
        string_view::__Cr_remove_prefix_usize_12681(&raw mut in_, len as usize);
    }
    *ret = optional_vector_i32::new_vector_i32_0(&raw mut out);
}
