// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/keywords-gen.h

use crate::src::base::bounds::is_in_range_i32_enum;
use crate::src::parsing::token::TokenValue;

// The character set is not based on ISO-646.

// If you see this error, please report a bug to <bug-gperf@gnu.org>.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfectKeywordHashTableEntry {
    pub name: *const i8,
    pub value: TokenValue,
}

pub type Enum = u32;
pub const TOTAL_KEYWORDS: Enum = 52;
pub const MIN_WORD_LENGTH: Enum = 2;
pub const MAX_WORD_LENGTH: Enum = 10;
pub const MIN_HASH_VALUE: Enum = 3;
pub const MAX_HASH_VALUE: Enum = 64;

// maximum key range = 62, duplicates = 0

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfectKeywordHash {
    pub _empty: u8,
}

impl PerfectKeywordHash {
    #[inline]
    // DCHECK_LT(str[1] + 1, 129);
    // DCHECK_LT(str[0], 129);
    pub unsafe fn hash(str_: *const i8, len: i32) -> u32 {
        len.wrapping_add(*(ASSO_VALUES.p() as *const u8).offset((*str_.add(1) as u8).wrapping_add(1) as isize) as i32)
            .wrapping_add(*(ASSO_VALUES.p() as *const u8).offset(*str_.add(0) as u8 as isize) as i32) as u32
    }
}

pub static ASSO_VALUES: rt::Const<[u8; 129]> = rt::Const::new([
    65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
    65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
    65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
    65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 33, 0, 24, 18, 17, 0, 31, 65, 15, 33, 65, 0, 25, 24, 14, 1, 65, 0, 10, 3,
    36, 4, 23, 26, 13, 1, 65, 65, 65, 65, 65, 65,
]);

pub static PERFECT_KEYWORD_LENGTH_TABLE: rt::Const<[u8; 128]> = rt::Const::new([
    0, 0, 0, 3, 3, 5, 6, 3, 7, 4, 6, 6, 8, 3, 0, 5, 3, 4, 7, 5, 9, 2, 4, 5, 6, 7, 8, 3, 4, 5, 5, 2, 4, 8, 3, 4, 6, 7,
    9, 10, 7, 5, 6, 5, 5, 6, 4, 2, 2, 10, 0, 5, 6, 0, 5, 0, 0, 0, 0, 8, 4, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
]);

pub static PERFECT_KEYWORD_HASH_TABLE: rt::Const<[PerfectKeywordHashTableEntry; 128]> = rt::Const::new([
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: c"let".as_ptr(), value: TokenValue::Let },
    PerfectKeywordHashTableEntry { name: c"for".as_ptr(), value: TokenValue::For },
    PerfectKeywordHashTableEntry { name: c"false".as_ptr(), value: TokenValue::FalseLiteral },
    PerfectKeywordHashTableEntry { name: c"return".as_ptr(), value: TokenValue::Return },
    PerfectKeywordHashTableEntry { name: c"var".as_ptr(), value: TokenValue::Var },
    PerfectKeywordHashTableEntry { name: c"package".as_ptr(), value: TokenValue::FutureStrictReservedWord },
    PerfectKeywordHashTableEntry { name: c"void".as_ptr(), value: TokenValue::Void },
    PerfectKeywordHashTableEntry { name: c"typeof".as_ptr(), value: TokenValue::TypeOf },
    PerfectKeywordHashTableEntry { name: c"public".as_ptr(), value: TokenValue::FutureStrictReservedWord },
    PerfectKeywordHashTableEntry { name: c"function".as_ptr(), value: TokenValue::Function },
    PerfectKeywordHashTableEntry { name: c"set".as_ptr(), value: TokenValue::Set },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: c"break".as_ptr(), value: TokenValue::Break },
    PerfectKeywordHashTableEntry { name: c"try".as_ptr(), value: TokenValue::Try },
    PerfectKeywordHashTableEntry { name: c"true".as_ptr(), value: TokenValue::TrueLiteral },
    PerfectKeywordHashTableEntry { name: c"private".as_ptr(), value: TokenValue::FutureStrictReservedWord },
    PerfectKeywordHashTableEntry { name: c"super".as_ptr(), value: TokenValue::Super },
    PerfectKeywordHashTableEntry { name: c"protected".as_ptr(), value: TokenValue::FutureStrictReservedWord },
    PerfectKeywordHashTableEntry { name: c"do".as_ptr(), value: TokenValue::Do },
    PerfectKeywordHashTableEntry { name: c"this".as_ptr(), value: TokenValue::This },
    PerfectKeywordHashTableEntry { name: c"throw".as_ptr(), value: TokenValue::Throw },
    PerfectKeywordHashTableEntry { name: c"delete".as_ptr(), value: TokenValue::Delete },
    PerfectKeywordHashTableEntry { name: c"default".as_ptr(), value: TokenValue::Default },
    PerfectKeywordHashTableEntry { name: c"debugger".as_ptr(), value: TokenValue::Debugger },
    PerfectKeywordHashTableEntry { name: c"new".as_ptr(), value: TokenValue::New },
    PerfectKeywordHashTableEntry { name: c"case".as_ptr(), value: TokenValue::Case },
    PerfectKeywordHashTableEntry { name: c"catch".as_ptr(), value: TokenValue::Catch },
    PerfectKeywordHashTableEntry { name: c"const".as_ptr(), value: TokenValue::Const },
    PerfectKeywordHashTableEntry { name: c"in".as_ptr(), value: TokenValue::In },
    PerfectKeywordHashTableEntry { name: c"null".as_ptr(), value: TokenValue::NullLiteral },
    PerfectKeywordHashTableEntry { name: c"continue".as_ptr(), value: TokenValue::Continue },
    PerfectKeywordHashTableEntry { name: c"get".as_ptr(), value: TokenValue::Get },
    PerfectKeywordHashTableEntry { name: c"enum".as_ptr(), value: TokenValue::Enum },
    PerfectKeywordHashTableEntry { name: c"export".as_ptr(), value: TokenValue::Export },
    PerfectKeywordHashTableEntry { name: c"extends".as_ptr(), value: TokenValue::Extends },
    PerfectKeywordHashTableEntry { name: c"interface".as_ptr(), value: TokenValue::FutureStrictReservedWord },
    PerfectKeywordHashTableEntry { name: c"instanceof".as_ptr(), value: TokenValue::InstanceOf },
    PerfectKeywordHashTableEntry { name: c"finally".as_ptr(), value: TokenValue::Finally },
    PerfectKeywordHashTableEntry { name: c"async".as_ptr(), value: TokenValue::Async },
    PerfectKeywordHashTableEntry { name: c"switch".as_ptr(), value: TokenValue::Switch },
    PerfectKeywordHashTableEntry { name: c"while".as_ptr(), value: TokenValue::While },
    PerfectKeywordHashTableEntry { name: c"using".as_ptr(), value: TokenValue::Using },
    PerfectKeywordHashTableEntry { name: c"import".as_ptr(), value: TokenValue::Import },
    PerfectKeywordHashTableEntry { name: c"else".as_ptr(), value: TokenValue::Else },
    PerfectKeywordHashTableEntry { name: c"of".as_ptr(), value: TokenValue::Of },
    PerfectKeywordHashTableEntry { name: c"if".as_ptr(), value: TokenValue::If },
    PerfectKeywordHashTableEntry { name: c"implements".as_ptr(), value: TokenValue::FutureStrictReservedWord },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: c"yield".as_ptr(), value: TokenValue::Yield },
    PerfectKeywordHashTableEntry { name: c"static".as_ptr(), value: TokenValue::Static },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: c"class".as_ptr(), value: TokenValue::Class },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: c"accessor".as_ptr(), value: TokenValue::Accessor },
    PerfectKeywordHashTableEntry { name: c"with".as_ptr(), value: TokenValue::With },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: c"await".as_ptr(), value: TokenValue::Await },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: TokenValue::Identifier },
]);

impl PerfectKeywordHash {
    #[inline]
    pub unsafe fn get_token(mut str_: *const i8, len: i32) -> TokenValue {
        if is_in_range_i32_enum(len, MIN_WORD_LENGTH, MAX_WORD_LENGTH) {
            let key = Self::hash(str_, len) & 0x7f;
            rt::dcheck!((key as usize) < rt::len(PERFECT_KEYWORD_LENGTH_TABLE.p()));
            rt::dcheck!((key as usize) < rt::len(PERFECT_KEYWORD_HASH_TABLE.p()));
            if len == *(PERFECT_KEYWORD_LENGTH_TABLE.p() as *const u8).offset(key as isize) as i32 {
                let mut s = (*(PERFECT_KEYWORD_HASH_TABLE.p() as *const PerfectKeywordHashTableEntry)
                    .offset(key as isize))
                .name;
                while *s != 0 {
                    let is = *s != *str_;
                    s = s.add(1);
                    str_ = str_.add(1);
                    if is {
                        return TokenValue::Identifier;
                    }
                }
                return (*(PERFECT_KEYWORD_HASH_TABLE.p() as *const PerfectKeywordHashTableEntry).offset(key as isize))
                    .value;
            }
        }
        TokenValue::Identifier
    }
}
