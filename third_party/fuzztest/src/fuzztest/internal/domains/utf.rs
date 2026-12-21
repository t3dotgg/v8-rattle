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
use crate::lib::vector::vector;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::rune::{RUNEERROR, chartorune, runetochar};
use rt::{Place as _, Ptr, Text as _};

/// Encode a sequence of code points as UTF-8 string.
pub unsafe fn encode_as_utf8(ret: Ptr<string>, code_points: Ptr<vector<i32, allocator<i32>>>) {
    *ret.m() = string::new();
    let _out = rt::guard(ret);
    ret.reserve(code_points.size());
    for mut c in rt::values(code_points.begin().__i, code_points.end().__i) {
        if (c as u32) < 0xD800 || (c >= 0xE000 && c <= 0x10FFFF) {
            let mut buf = rt::room!([i8; 4]);
            ret.append(Ptr::to(
                &mut rt::scoped(string::with_value_and_n(
                    buf.p().cast(),
                    runetochar(buf.p().cast(), c.p()) as usize,
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ));
        } else {
            ret.append_with_n(REPLACEMENT_CHARS.p().cast(), rt::len(REPLACEMENT_CHARS.p()));
        }
    }
    core::mem::forget(_out);
}

pub static REPLACEMENT_CHARS: rt::Const<[i8; 3]> = rt::Const::new([-17, -65, -67]);

/// Decode a UTF-8 string into a sequence of code points. Returns nullopt if the
/// string is not valid UTF-8.
pub unsafe fn decode_from_utf8(ret: Ptr<OptionalI32Vector>, utf8: Ptr<string>) {
    rt::scoped!(vector<i32, allocator<i32>>, out = vector::<i32, allocator<i32>>::new());
    let in_ = utf8.to_basic_string_view();
    out.reserve(in_.size());
    while !in_.empty() {
        let mut r: i32 = 0;
        let len = chartorune(r.p(), in_.data());
        out.push_back_copy(r);
        if r == RUNEERROR as i32 && len != 3 {
            *ret.m() = OptionalI32Vector::from_nullopt_t(NULLOPT);
            return;
        }
        in_.remove_prefix(len as usize);
    }
    *ret.m() = OptionalI32Vector::from_value(out.p());
}
