// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/keywords-gen.h

use crate::src::base::bounds::IsInRange_i32_Enum;
use crate::src::parsing::token::{Token, Token_Value};

// The character set is not based on ISO-646.

// If you see this error, please report a bug to <bug-gperf@gnu.org>.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfectKeywordHashTableEntry {
    pub name: *const i8,
    pub value: Token_Value,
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
    pub unsafe fn Hash(str_: *const i8, len: i32) -> u32 {
        len.wrapping_add(*(PerfectKeywordHash_Hash_asso_values.p() as *const u8).offset((*str_.add(1) as u8).wrapping_add(1) as isize) as i32).wrapping_add(*(PerfectKeywordHash_Hash_asso_values.p() as *const u8).offset(*str_.add(0) as u8 as isize) as i32) as u32
    }
}

pub static PerfectKeywordHash_Hash_asso_values: rt::Const<[u8; 129]> = rt::Const::new([
    65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
    65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
    65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
    65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 33, 0, 24, 18, 17, 0, 31, 65, 15, 33, 65, 0, 25, 24, 14, 1, 65, 0, 10, 3,
    36, 4, 23, 26, 13, 1, 65, 65, 65, 65, 65, 65,
]);

pub static kPerfectKeywordLengthTable: rt::Const<[u8; 128]> = rt::Const::new([
    0, 0, 0, 3, 3, 5, 6, 3, 7, 4, 6, 6, 8, 3, 0, 5, 3, 4, 7, 5, 9, 2, 4, 5, 6, 7, 8, 3, 4, 5, 5, 2, 4, 8, 3, 4, 6, 7,
    9, 10, 7, 5, 6, 5, 5, 6, 4, 2, 2, 10, 0, 5, 6, 0, 5, 0, 0, 0, 0, 8, 4, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
]);

pub static kPerfectKeywordHashTable: rt::Const<[PerfectKeywordHashTableEntry; 128]> = rt::Const::new([
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: c"let".as_ptr(), value: Token::kLet },
    PerfectKeywordHashTableEntry { name: c"for".as_ptr(), value: Token::kFor },
    PerfectKeywordHashTableEntry { name: c"false".as_ptr(), value: Token::kFalseLiteral },
    PerfectKeywordHashTableEntry { name: c"return".as_ptr(), value: Token::kReturn },
    PerfectKeywordHashTableEntry { name: c"var".as_ptr(), value: Token::kVar },
    PerfectKeywordHashTableEntry { name: c"package".as_ptr(), value: Token::kFutureStrictReservedWord },
    PerfectKeywordHashTableEntry { name: c"void".as_ptr(), value: Token::kVoid },
    PerfectKeywordHashTableEntry { name: c"typeof".as_ptr(), value: Token::kTypeOf },
    PerfectKeywordHashTableEntry { name: c"public".as_ptr(), value: Token::kFutureStrictReservedWord },
    PerfectKeywordHashTableEntry { name: c"function".as_ptr(), value: Token::kFunction },
    PerfectKeywordHashTableEntry { name: c"set".as_ptr(), value: Token::kSet },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: c"break".as_ptr(), value: Token::kBreak },
    PerfectKeywordHashTableEntry { name: c"try".as_ptr(), value: Token::kTry },
    PerfectKeywordHashTableEntry { name: c"true".as_ptr(), value: Token::kTrueLiteral },
    PerfectKeywordHashTableEntry { name: c"private".as_ptr(), value: Token::kFutureStrictReservedWord },
    PerfectKeywordHashTableEntry { name: c"super".as_ptr(), value: Token::kSuper },
    PerfectKeywordHashTableEntry { name: c"protected".as_ptr(), value: Token::kFutureStrictReservedWord },
    PerfectKeywordHashTableEntry { name: c"do".as_ptr(), value: Token::kDo },
    PerfectKeywordHashTableEntry { name: c"this".as_ptr(), value: Token::kThis },
    PerfectKeywordHashTableEntry { name: c"throw".as_ptr(), value: Token::kThrow },
    PerfectKeywordHashTableEntry { name: c"delete".as_ptr(), value: Token::kDelete },
    PerfectKeywordHashTableEntry { name: c"default".as_ptr(), value: Token::kDefault },
    PerfectKeywordHashTableEntry { name: c"debugger".as_ptr(), value: Token::kDebugger },
    PerfectKeywordHashTableEntry { name: c"new".as_ptr(), value: Token::kNew },
    PerfectKeywordHashTableEntry { name: c"case".as_ptr(), value: Token::kCase },
    PerfectKeywordHashTableEntry { name: c"catch".as_ptr(), value: Token::kCatch },
    PerfectKeywordHashTableEntry { name: c"const".as_ptr(), value: Token::kConst },
    PerfectKeywordHashTableEntry { name: c"in".as_ptr(), value: Token::kIn },
    PerfectKeywordHashTableEntry { name: c"null".as_ptr(), value: Token::kNullLiteral },
    PerfectKeywordHashTableEntry { name: c"continue".as_ptr(), value: Token::kContinue },
    PerfectKeywordHashTableEntry { name: c"get".as_ptr(), value: Token::kGet },
    PerfectKeywordHashTableEntry { name: c"enum".as_ptr(), value: Token::kEnum },
    PerfectKeywordHashTableEntry { name: c"export".as_ptr(), value: Token::kExport },
    PerfectKeywordHashTableEntry { name: c"extends".as_ptr(), value: Token::kExtends },
    PerfectKeywordHashTableEntry { name: c"interface".as_ptr(), value: Token::kFutureStrictReservedWord },
    PerfectKeywordHashTableEntry { name: c"instanceof".as_ptr(), value: Token::kInstanceOf },
    PerfectKeywordHashTableEntry { name: c"finally".as_ptr(), value: Token::kFinally },
    PerfectKeywordHashTableEntry { name: c"async".as_ptr(), value: Token::kAsync },
    PerfectKeywordHashTableEntry { name: c"switch".as_ptr(), value: Token::kSwitch },
    PerfectKeywordHashTableEntry { name: c"while".as_ptr(), value: Token::kWhile },
    PerfectKeywordHashTableEntry { name: c"using".as_ptr(), value: Token::kUsing },
    PerfectKeywordHashTableEntry { name: c"import".as_ptr(), value: Token::kImport },
    PerfectKeywordHashTableEntry { name: c"else".as_ptr(), value: Token::kElse },
    PerfectKeywordHashTableEntry { name: c"of".as_ptr(), value: Token::kOf },
    PerfectKeywordHashTableEntry { name: c"if".as_ptr(), value: Token::kIf },
    PerfectKeywordHashTableEntry { name: c"implements".as_ptr(), value: Token::kFutureStrictReservedWord },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: c"yield".as_ptr(), value: Token::kYield },
    PerfectKeywordHashTableEntry { name: c"static".as_ptr(), value: Token::kStatic },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: c"class".as_ptr(), value: Token::kClass },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: c"accessor".as_ptr(), value: Token::kAccessor },
    PerfectKeywordHashTableEntry { name: c"with".as_ptr(), value: Token::kWith },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: c"await".as_ptr(), value: Token::kAwait },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
    PerfectKeywordHashTableEntry { name: rt::EMPTY.as_ptr(), value: Token::kIdentifier },
]);

impl PerfectKeywordHash {
    #[inline]
    pub unsafe fn GetToken(mut str_: *const i8, len: i32) -> Token_Value {
        if IsInRange_i32_Enum(len, MIN_WORD_LENGTH, MAX_WORD_LENGTH) {
            let key = Self::Hash(str_, len) & 0x7f;
            if len == *(kPerfectKeywordLengthTable.p() as *const u8).offset(key as isize) as i32 {
                let mut s =
                    (*(kPerfectKeywordHashTable.p() as *const PerfectKeywordHashTableEntry).offset(key as isize)).name;
                while *s != 0 {
                    let is_1 = *s != *str_;
                    s = s.add(1);
                    str_ = str_.add(1);
                    if is_1 {
                        return Token::kIdentifier;
                    }
                }
                return (*(kPerfectKeywordHashTable.p() as *const PerfectKeywordHashTableEntry).offset(key as isize))
                    .value;
            }
        }
        Token::kIdentifier
    }
}
