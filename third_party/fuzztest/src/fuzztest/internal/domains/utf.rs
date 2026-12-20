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

use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalI32Vector};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::rune::{RUNEERROR, chartorune, runetochar};

/// Encode a sequence of code points as UTF-8 string.
pub unsafe fn encode_as_utf8(ret: *mut string, code_points: *const vector<i32, allocator<i32>>) {
    *ret = string::new();
    let _out = rt::guard(ret);
    string::reserve(ret, vector::<i32, allocator<i32>>::size(code_points));
    for c in rt::values(
        vector::<i32, allocator<i32>>::begin(code_points).__i,
        vector::<i32, allocator<i32>>::end(code_points).__i,
    ) {
        if (c as u32) < 0xD800 || (c >= 0xE000 && c <= 0x10FFFF) {
            let mut buf = rt::room!([i8; 4]);
            string::append(
                ret,
                &rt::scoped(string::with_s_and_n(
                    &raw mut buf as *const i8,
                    runetochar(&raw mut buf as *mut i8, &raw const c) as usize,
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
        } else {
            string::append_with_n(ret, REPLACEMENT_CHARS.p() as *const i8, rt::len(REPLACEMENT_CHARS.p()));
        }
    }
    core::mem::forget(_out);
}

pub static REPLACEMENT_CHARS: rt::Const<[i8; 3]> = rt::Const::new([-17, -65, -67]);

/// Decode a UTF-8 string into a sequence of code points. Returns nullopt if the
/// string is not valid UTF-8.
pub unsafe fn decode_from_utf8(ret: *mut OptionalI32Vector, utf8: *const string) {
    rt::scoped!(vector<i32, allocator<i32>>, out = vector::<i32, allocator<i32>>::new());
    let mut in_ = string::to_string_view(utf8);
    vector::<i32, allocator<i32>>::reserve(&raw mut out, in_.size());
    while !in_.empty() {
        let mut r: i32 = 0;
        let len = chartorune(&raw mut r, in_.data());
        vector::<i32, allocator<i32>>::push_back_copy(&raw mut out, r);
        if r == RUNEERROR as i32 && len != 3 {
            *ret = OptionalI32Vector::from_nullopt_t(NULLOPT);
            return;
        }
        string_view::remove_prefix(&raw mut in_, len as usize);
    }
    *ret = OptionalI32Vector::from_v(&raw mut out);
}
