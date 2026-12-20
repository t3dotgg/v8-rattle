// Copyright 2022 The Centipede Authors.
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
// From third_party/fuzztest/src/common/hash.cc, third_party/fuzztest/src/common/hash.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::third_party::fuzztest::src::common::defs::AsByteSpan_string_view;
use crate::third_party::fuzztest::src::common::sha1::{SHA1, kShaDigestLength};

/// Returns a printable hash of a byte array. Currently sha1 is used.
pub unsafe fn Hash_Span_const_u8(ret: *mut basic_string<i8>, span: Span<u8>) {
    // Compute SHA1.
    rt::local!(sha1, [u8; kShaDigestLength]);
    SHA1(span.data(), span.size(), sha1 as *mut u8);
    // Convert SHA1 to text.
    const { assert!(kHashLen == 2 * kShaDigestLength) };
    rt::local!(sha1_hex_text, [i8; kHashLen]);
    for i in 0..kShaDigestLength {
        *(sha1_hex_text as *mut i8).add(i.wrapping_mul(2)) =
            *(Hash_hex.p() as *const i8).offset((*(sha1 as *mut u8).add(i) as i32 / 16) as isize);
        *(sha1_hex_text as *mut i8).add(i.wrapping_mul(2).wrapping_add(1)) =
            *(Hash_hex.p() as *const i8).offset((*(sha1 as *mut u8).add(i) as i32 % 16) as isize);
    }
    <basic_string<i8>>::ctor_i8_ptr_0(
        ret,
        sha1_hex_text as *mut i8,
        (sha1_hex_text as *mut i8).add(kHashLen),
        rt::zeroed!(allocator<i8>),
    );
}

pub static Hash_hex: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"0123456789abcdef"));

/// Same as above, but for std::string_view.
pub unsafe fn Hash(ret: *mut basic_string<i8>, str_: basic_string_view<i8, char_traits_i8>) {
    Hash_Span_const_u8(ret, AsByteSpan_string_view(str_));
}

/// Hashes are always this many bytes.
pub const kHashLen: usize = 40;
