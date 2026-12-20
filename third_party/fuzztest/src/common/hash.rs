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

use crate::lib::absl::types::span::Span;
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::third_party::fuzztest::src::common::sha1;
use crate::third_party::fuzztest::src::common::defs::as_byte_span_string_view;
use crate::third_party::fuzztest::src::common::sha1::SHA_DIGEST_LENGTH;

/// Hashes are always this many bytes.
pub const HASH_LEN: usize = 40;

/// Returns a printable hash of a byte array. Currently sha1 is used.
pub unsafe fn hash(ret: *mut basic_string<i8>, span: Span<u8>) {
    // Compute SHA1.
    rt::local!(sha1, [u8; SHA_DIGEST_LENGTH]);
    sha1::sha1(span.data(), span.size(), sha1 as *mut u8);
    // Convert SHA1 to text.
    const { assert!(HASH_LEN == 2 * SHA_DIGEST_LENGTH) };
    rt::local!(sha1_hex_text, [i8; HASH_LEN]);
    for i in 0..SHA_DIGEST_LENGTH {
        *(sha1_hex_text as *mut i8).add(i * 2) =
            *(HASH_HEX.p() as *const i8).offset((*(sha1 as *mut u8).add(i) as i32 / 16) as isize);
        *(sha1_hex_text as *mut i8).add(i * 2 + 1) =
            *(HASH_HEX.p() as *const i8).offset((*(sha1 as *mut u8).add(i) as i32 % 16) as isize);
    }
    <basic_string<i8>>::construct_with_first_i8::<*mut i8, CharTraitsI8>(
        ret,
        sha1_hex_text as *mut i8,
        (sha1_hex_text as *mut i8).add(HASH_LEN),
        rt::zeroed!(allocator<i8>),
    );
}

pub static HASH_HEX: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"0123456789abcdef"));

/// Same as above, but for std::string_view.
pub unsafe fn hash_string_view(ret: *mut basic_string<i8>, str_: basic_string_view<i8, CharTraitsI8>) {
    hash(ret, as_byte_span_string_view(str_));
}
