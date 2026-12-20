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
use crate::lib::optional::{NULLOPT, OptionalMoveBaseI32Vector, optional_2};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorI32Allocator;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::rune::{RUNEERROR, chartorune, runetochar};

/// Encode a sequence of code points as UTF-8 string.
pub unsafe fn encode_as_utf8(ret: *mut basic_string<i8>, code_points: *const VectorI32Allocator) {
    <basic_string<i8>>::construct(ret);
    let _out = rt::guard(ret);
    <basic_string<i8>>::reserve(ret, VectorI32Allocator::size(code_points));
    for c in
        rt::values(VectorI32Allocator::begin_const(code_points).__i, VectorI32Allocator::end_const(code_points).__i)
    {
        if (c as u32) < 0xD800 || (c >= 0xE000 && c <= 0x10FFFF) {
            let mut buf = rt::room!([i8; 4]);
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s_and_n(
                    t.p(),
                    &raw mut buf as *const i8,
                    runetochar(&raw mut buf as *mut i8, &raw const c) as usize,
                    rt::zeroed!(allocator<i8>),
                );
                <basic_string<i8>>::append(ret, t.live());
            }
        } else {
            <basic_string<i8>>::append_with_n(ret, REPLACEMENT_CHARS.p() as *const i8, size_of::<[i8; 3]>());
        }
    }
    core::mem::forget(_out);
}

pub static REPLACEMENT_CHARS: rt::Const<[i8; 3]> = rt::Const::new([-17, -65, -67]);

/// Decode a UTF-8 string into a sequence of code points. Returns nullopt if the
/// string is not valid UTF-8.
pub unsafe fn decode_from_utf8(
    ret: *mut optional_2<VectorI32Allocator, OptionalMoveBaseI32Vector>,
    utf8: *const basic_string<i8>,
) {
    rt::scoped!(VectorI32Allocator, out = VectorI32Allocator::new());
    let mut in_ = <basic_string<i8>>::to_string_view(utf8);
    VectorI32Allocator::reserve(&raw mut out, in_.size());
    while !in_.empty() {
        let mut r: i32 = 0;
        let len = chartorune(&raw mut r, in_.data());
        VectorI32Allocator::push_back(&raw mut out, r);
        if r == RUNEERROR as i32 && len != 3 {
            *ret = optional_2::<VectorI32Allocator, OptionalMoveBaseI32Vector>::from_nullopt_t(NULLOPT);
            return;
        }
        basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut in_, len as usize);
    }
    *ret = optional_2::<VectorI32Allocator, OptionalMoveBaseI32Vector>::from_v(&raw mut out);
}
