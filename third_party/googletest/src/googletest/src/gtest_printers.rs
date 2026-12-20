// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/src/gtest-printers.cc

use crate::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__string::char_traits::{char_traits_i32, char_traits_i8, char_traits_u16, char_traits_u32, char_traits_u8};
use crate::lib::ctype::iscntrl;
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setfill_i8, setw};
use crate::lib::ios::{hex, ios_base, uppercase};
use crate::lib::string::string;
use crate::lib::string_view::{string_view, wstring_view};
use crate::src::copies::lib::string_view::u16string_view;
use crate::test_::common::copies::lib::string_view::{u32string_view, u8string_view};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    ImplicitCast__const_void_ptr, IsXDigit, IsXDigit_i32, IsXDigit_u16, IsXDigit_u32, IsXDigit_u8,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_string::String_;
use crate::third_party::googletest::src::googletest::src::gtest::FLAGS_gtest_print_utf8;

pub unsafe fn PrintByteSegmentInObjectTo(obj_bytes: *const u8, start: usize, count: usize, os: *mut ostream) {
    let mut text: [i8; 5] = [0; 5];
    let mut i: usize = 0;
    while i != count {
        let j: usize = start.wrapping_add(i);
        if i != 0 {
            // Organizes the bytes into groups of 2 for easy parsing by
            // human.
            if j % 2 == 0 {
                op_shl_char_traits_i8(os, b' ' as i8);
            } else {
                op_shl_char_traits_i8(os, b'-' as i8);
            }
        }
        rt::snprintf(
            &raw mut text as *mut i8,
            size_of::<[i8; 5]>(),
            c"%02X".as_ptr(),
            rt::va!(*obj_bytes.add(j) as i32),
        );
        op_shl_char_traits_i8_i8_ptr(os, &raw mut text as *const i8);
        i = i.wrapping_add(1);
    }
}

// Prints the bytes in the given value to the given ostream.
pub unsafe fn PrintBytesInObjectToImpl(obj_bytes: *const u8, count: usize, os: *mut ostream) {
    // Tells the user how big the object is.
    op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(os, count), c"-byte object <".as_ptr());
    let kThreshold: usize = 132;
    let kChunkSize: usize = 64;
    // If the object size is bigger than kThreshold, we'll have to omit
    // some details by printing only the first and the last kChunkSize
    // bytes.
    if count < kThreshold {
        PrintByteSegmentInObjectTo(obj_bytes, 0, count, os);
    } else {
        PrintByteSegmentInObjectTo(obj_bytes, 0, kChunkSize, os);
        op_shl_char_traits_i8_i8_ptr(os, c" ... ".as_ptr());
        // Rounds up to 2-byte boundary.
        let resume_pos: usize = (count.wrapping_sub(kChunkSize).wrapping_add(1) / 2).wrapping_mul(2);
        PrintByteSegmentInObjectTo(obj_bytes, resume_pos, count.wrapping_sub(resume_pos), os);
    }
    op_shl_char_traits_i8_i8_ptr(os, c">".as_ptr());
}

// Helpers for widening a character to char32_t. Since the standard does not
// specify if char / wchar_t is signed or unsigned, it is important to first
// convert it to the unsigned type of the same width before widening it to
// char32_t.
pub unsafe fn ToChar32_u16(in_: u16) -> u32 { in_ as u32 }

pub unsafe fn ToChar32_u32(in_: u32) -> u32 { in_ }

pub unsafe fn local_ToChar32_u8_u8_117_74265(in_: u8) -> u32 { in_ as u32 }

pub unsafe fn local_ToChar32_i8_i8_117_82411(in_: i8) -> u32 { in_ as u8 as u32 }

pub unsafe fn local_ToChar32_i8_i8_117_54a3b(in_: i8) -> u32 { in_ as u8 as u32 }

pub unsafe fn local_ToChar32_u8_u8_117_da4ec(in_: u8) -> u32 { in_ as u32 }

pub unsafe fn ToChar32_i32(in_: i32) -> u32 { in_ as u32 }

// Delegates to PrintBytesInObjectToImpl() to print the bytes in the
// given object.  The delegation simplifies the implementation, which
// uses the << operator and thus is easier done outside of the
// ::testing::internal namespace, which contains a << operator that
// sometimes conflicts with the one in STL.
pub unsafe fn PrintBytesInObjectTo(obj_bytes: *const u8, count: usize, os: *mut ostream) {
    PrintBytesInObjectToImpl(obj_bytes, count, os);
}

// Depending on the value of a char (or wchar_t), we print it in one
// of three formats:
//   - as is if it's a printable ASCII (e.g. 'a', '2', ' '),
//   - as a hexadecimal escape sequence (e.g. '\x7F'), or
//   - as a special escape sequence (e.g. '\r', '\n').
pub type CharFormat = u32;
pub const kAsIs: CharFormat = 0;
pub const kHexEscape: CharFormat = 1;
pub const kSpecialEscape: CharFormat = 2;

// Returns true if c is a printable ASCII character.  We test the
// value of c directly instead of calling isprint(), which is buggy on
// Windows Mobile.
#[inline]
pub unsafe fn IsPrintableAscii(c: u32) -> bool { 0x20 <= c && c <= 0x7E }

// Prints c (of type char, char8_t, char16_t, char32_t, or wchar_t) as a
// character literal without the quotes, escaping it when necessary; returns how
// c was formatted.
pub unsafe fn PrintAsCharLiteralTo_u16(c: u16, os: *mut ostream) -> CharFormat {
    let u_c = ToChar32_u16(c);
    match u_c {
        0 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\0".as_ptr());
        }
        39 /* '\'' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\'".as_ptr());
        }
        92 /* '\\' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\\\".as_ptr());
        }
        7 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\a".as_ptr());
        }
        8 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\b".as_ptr());
        }
        12 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\f".as_ptr());
        }
        10 /* '\n' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\n".as_ptr());
        }
        13 /* '\r' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\r".as_ptr());
        }
        9 /* '\t' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\t".as_ptr());
        }
        11 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\v".as_ptr());
        }
        _ => {
            if IsPrintableAscii(u_c) {
                op_shl_char_traits_i8(os, c as i8);
                return kAsIs;
            } else {
                let flags = ios_base::flags_const(rt::virtual_base::<ostream, ios_base>(os, -3));
                ostream::op_shl_i32(ostream::__Cr_op_shl_fn_912af(ostream::__Cr_op_shl_fn_912af(op_shl_char_traits_i8_i8_ptr(os, c"\\x".as_ptr()), Some(hex)), Some(uppercase)), u_c as i32);
                ios_base::flags(rt::virtual_base::<ostream, ios_base>(os, -3), flags);
                return kHexEscape;
            }
        }
    }
    kSpecialEscape
}

pub unsafe fn PrintAsCharLiteralTo_u32(c: u32, os: *mut ostream) -> CharFormat {
    let u_c = ToChar32_u32(c);
    match u_c {
        0 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\0".as_ptr());
        }
        39 /* '\'' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\'".as_ptr());
        }
        92 /* '\\' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\\\".as_ptr());
        }
        7 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\a".as_ptr());
        }
        8 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\b".as_ptr());
        }
        12 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\f".as_ptr());
        }
        10 /* '\n' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\n".as_ptr());
        }
        13 /* '\r' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\r".as_ptr());
        }
        9 /* '\t' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\t".as_ptr());
        }
        11 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\v".as_ptr());
        }
        _ => {
            if IsPrintableAscii(u_c) {
                op_shl_char_traits_i8(os, c as i8);
                return kAsIs;
            } else {
                let flags = ios_base::flags_const(rt::virtual_base::<ostream, ios_base>(os, -3));
                ostream::op_shl_i32(ostream::__Cr_op_shl_fn_912af(ostream::__Cr_op_shl_fn_912af(op_shl_char_traits_i8_i8_ptr(os, c"\\x".as_ptr()), Some(hex)), Some(uppercase)), u_c as i32);
                ios_base::flags(rt::virtual_base::<ostream, ios_base>(os, -3), flags);
                return kHexEscape;
            }
        }
    }
    kSpecialEscape
}

pub unsafe fn internal_PrintAsCharLiteralTo_u8_u8_ostream_ptr_151_7ccec(c: u8, os: *mut ostream) -> CharFormat {
    let u_c = local_ToChar32_u8_u8_117_74265(c);
    match u_c {
        0 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\0".as_ptr());
        }
        39 /* '\'' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\'".as_ptr());
        }
        92 /* '\\' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\\\".as_ptr());
        }
        7 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\a".as_ptr());
        }
        8 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\b".as_ptr());
        }
        12 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\f".as_ptr());
        }
        10 /* '\n' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\n".as_ptr());
        }
        13 /* '\r' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\r".as_ptr());
        }
        9 /* '\t' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\t".as_ptr());
        }
        11 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\v".as_ptr());
        }
        _ => {
            if IsPrintableAscii(u_c) {
                op_shl_char_traits_i8(os, c as i8);
                return kAsIs;
            } else {
                let flags = ios_base::flags_const(rt::virtual_base::<ostream, ios_base>(os, -3));
                ostream::op_shl_i32(ostream::__Cr_op_shl_fn_912af(ostream::__Cr_op_shl_fn_912af(op_shl_char_traits_i8_i8_ptr(os, c"\\x".as_ptr()), Some(hex)), Some(uppercase)), u_c as i32);
                ios_base::flags(rt::virtual_base::<ostream, ios_base>(os, -3), flags);
                return kHexEscape;
            }
        }
    }
    kSpecialEscape
}

pub unsafe fn PrintAsCharLiteralTo_i8(c: i8, os: *mut ostream) -> CharFormat {
    let u_c = local_ToChar32_i8_i8_117_54a3b(c);
    match u_c {
        0 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\0".as_ptr());
        }
        39 /* '\'' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\'".as_ptr());
        }
        92 /* '\\' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\\\".as_ptr());
        }
        7 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\a".as_ptr());
        }
        8 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\b".as_ptr());
        }
        12 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\f".as_ptr());
        }
        10 /* '\n' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\n".as_ptr());
        }
        13 /* '\r' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\r".as_ptr());
        }
        9 /* '\t' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\t".as_ptr());
        }
        11 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\v".as_ptr());
        }
        _ => {
            if IsPrintableAscii(u_c) {
                op_shl_char_traits_i8(os, c);
                return kAsIs;
            } else {
                let flags = ios_base::flags_const(rt::virtual_base::<ostream, ios_base>(os, -3));
                ostream::op_shl_i32(ostream::__Cr_op_shl_fn_912af(ostream::__Cr_op_shl_fn_912af(op_shl_char_traits_i8_i8_ptr(os, c"\\x".as_ptr()), Some(hex)), Some(uppercase)), u_c as i32);
                ios_base::flags(rt::virtual_base::<ostream, ios_base>(os, -3), flags);
                return kHexEscape;
            }
        }
    }
    kSpecialEscape
}

pub unsafe fn internal_PrintAsCharLiteralTo_u8_u8_ostream_ptr_151_51b82(c: u8, os: *mut ostream) -> CharFormat {
    let u_c = local_ToChar32_u8_u8_117_da4ec(c);
    match u_c {
        0 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\0".as_ptr());
        }
        39 /* '\'' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\'".as_ptr());
        }
        92 /* '\\' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\\\".as_ptr());
        }
        7 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\a".as_ptr());
        }
        8 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\b".as_ptr());
        }
        12 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\f".as_ptr());
        }
        10 /* '\n' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\n".as_ptr());
        }
        13 /* '\r' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\r".as_ptr());
        }
        9 /* '\t' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\t".as_ptr());
        }
        11 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\v".as_ptr());
        }
        _ => {
            if IsPrintableAscii(u_c) {
                op_shl_char_traits_i8(os, c as i8);
                return kAsIs;
            } else {
                let flags = ios_base::flags_const(rt::virtual_base::<ostream, ios_base>(os, -3));
                ostream::op_shl_i32(ostream::__Cr_op_shl_fn_912af(ostream::__Cr_op_shl_fn_912af(op_shl_char_traits_i8_i8_ptr(os, c"\\x".as_ptr()), Some(hex)), Some(uppercase)), u_c as i32);
                ios_base::flags(rt::virtual_base::<ostream, ios_base>(os, -3), flags);
                return kHexEscape;
            }
        }
    }
    kSpecialEscape
}

pub unsafe fn PrintAsCharLiteralTo_i32(c: i32, os: *mut ostream) -> CharFormat {
    let u_c = ToChar32_i32(c);
    match u_c {
        0 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\0".as_ptr());
        }
        39 /* '\'' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\'".as_ptr());
        }
        92 /* '\\' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\\\".as_ptr());
        }
        7 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\a".as_ptr());
        }
        8 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\b".as_ptr());
        }
        12 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\f".as_ptr());
        }
        10 /* '\n' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\n".as_ptr());
        }
        13 /* '\r' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\r".as_ptr());
        }
        9 /* '\t' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\t".as_ptr());
        }
        11 => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\v".as_ptr());
        }
        _ => {
            if IsPrintableAscii(u_c) {
                op_shl_char_traits_i8(os, c as i8);
                return kAsIs;
            } else {
                let flags = ios_base::flags_const(rt::virtual_base::<ostream, ios_base>(os, -3));
                ostream::op_shl_i32(ostream::__Cr_op_shl_fn_912af(ostream::__Cr_op_shl_fn_912af(op_shl_char_traits_i8_i8_ptr(os, c"\\x".as_ptr()), Some(hex)), Some(uppercase)), u_c as i32);
                ios_base::flags(rt::virtual_base::<ostream, ios_base>(os, -3), flags);
                return kHexEscape;
            }
        }
    }
    kSpecialEscape
}

// Prints a char32_t c as if it's part of a string literal, escaping it when
// necessary; returns how c was formatted.
pub unsafe fn PrintAsStringLiteralTo_u32(c: u32, os: *mut ostream) -> CharFormat {
    match c {
        39 /* '\'' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"'".as_ptr());
            kAsIs
        }
        34 /* '"' */ => {
            op_shl_char_traits_i8_i8_ptr(os, c"\\\"".as_ptr());
            kSpecialEscape
        }
        _ => PrintAsCharLiteralTo_u32(c, os),
    }
}

pub unsafe fn internal_GetCharWidthPrefix_i8_48679(p1: i8) -> *const i8 { rt::EMPTY.as_ptr() }

pub unsafe fn internal_GetCharWidthPrefix_i8_2304c(p1: i8) -> *const i8 { rt::EMPTY.as_ptr() }

pub unsafe fn internal_GetCharWidthPrefix_u8_8146d(p1: u8) -> *const i8 { rt::EMPTY.as_ptr() }

pub unsafe fn internal_GetCharWidthPrefix_u8_bc7f3(p1: u8) -> *const i8 { c"u8".as_ptr() }

pub unsafe fn GetCharWidthPrefix_u16(p1: u16) -> *const i8 { c"u".as_ptr() }

pub unsafe fn GetCharWidthPrefix_u32(p1: u32) -> *const i8 { c"U".as_ptr() }

pub unsafe fn GetCharWidthPrefix_i32(p1: i32) -> *const i8 { c"L".as_ptr() }

// Prints a char c as if it's part of a string literal, escaping it when
// necessary; returns how c was formatted.
pub unsafe fn PrintAsStringLiteralTo(c: i8, os: *mut ostream) -> CharFormat {
    PrintAsStringLiteralTo_u32(local_ToChar32_i8_i8_117_82411(c), os)
}

pub unsafe fn PrintAsStringLiteralTo_u8(c: u8, os: *mut ostream) -> CharFormat {
    PrintAsStringLiteralTo_u32(local_ToChar32_u8_u8_117_74265(c), os)
}

pub unsafe fn PrintAsStringLiteralTo_u16(c: u16, os: *mut ostream) -> CharFormat {
    PrintAsStringLiteralTo_u32(ToChar32_u16(c), os)
}

pub unsafe fn PrintAsStringLiteralTo_i32(c: i32, os: *mut ostream) -> CharFormat {
    PrintAsStringLiteralTo_u32(ToChar32_i32(c), os)
}

// Prints a character c (of type char, char8_t, char16_t, char32_t, or wchar_t)
// and its code. '\0' is printed as "'\\0'", other unprintable characters are
// also properly escaped using the standard C++ escape sequence.
pub unsafe fn PrintCharAndCodeTo_u16(c: u16, os: *mut ostream) {
    // First, print c as a literal in the most readable form we can find.
    op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, GetCharWidthPrefix_u16(c)), c"'".as_ptr());
    let format = PrintAsCharLiteralTo_u16(c, os);
    op_shl_char_traits_i8_i8_ptr(os, c"'".as_ptr());
    // To aid user debugging, we also print c's code in decimal, unless
    // it's 0 (in which case c was printed as '\\0', making the code
    // obvious).
    if c == 0 {
        return;
    }
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c" (".as_ptr()), c as i32);
    // For more convenience, we print c's code again in hexadecimal,
    // unless c was already printed in the form '\x##' or the code is in
    // [1, 9].
    if !(format as i32 == kHexEscape as i32 || (1 <= c && c <= 9)) {
        {
            rt::temp!(t_1, string);
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c", 0x".as_ptr()), {
                String_::FormatHexInt(t_1.p(), c as i32);
                t_1.live()
            })
        };
    }
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn internal_PrintCharAndCodeTo_u8_u8_ostream_ptr_253_4f39e(c: u8, os: *mut ostream) {
    // First, print c as a literal in the most readable form we can find.
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(os, internal_GetCharWidthPrefix_u8_bc7f3(c)),
        c"'".as_ptr(),
    );
    let format = internal_PrintAsCharLiteralTo_u8_u8_ostream_ptr_151_7ccec(c, os);
    op_shl_char_traits_i8_i8_ptr(os, c"'".as_ptr());
    // To aid user debugging, we also print c's code in decimal, unless
    // it's 0 (in which case c was printed as '\\0', making the code
    // obvious).
    if c == 0 {
        return;
    }
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c" (".as_ptr()), c as i32);
    // For more convenience, we print c's code again in hexadecimal,
    // unless c was already printed in the form '\x##' or the code is in
    // [1, 9].
    if !(format as i32 == kHexEscape as i32 || (1 <= c && c <= 9)) {
        {
            rt::temp!(t_1, string);
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c", 0x".as_ptr()), {
                String_::FormatHexInt(t_1.p(), c as i32);
                t_1.live()
            })
        };
    }
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintCharAndCodeTo_i8(c: i8, os: *mut ostream) {
    // First, print c as a literal in the most readable form we can find.
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(os, internal_GetCharWidthPrefix_i8_2304c(c)),
        c"'".as_ptr(),
    );
    let format = PrintAsCharLiteralTo_i8(c, os);
    op_shl_char_traits_i8_i8_ptr(os, c"'".as_ptr());
    // To aid user debugging, we also print c's code in decimal, unless
    // it's 0 (in which case c was printed as '\\0', making the code
    // obvious).
    if c == 0 {
        return;
    }
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c" (".as_ptr()), c as i32);
    // For more convenience, we print c's code again in hexadecimal,
    // unless c was already printed in the form '\x##' or the code is in
    // [1, 9].
    if !(format as i32 == kHexEscape as i32 || (1 <= c && c <= 9)) {
        {
            rt::temp!(t_1, string);
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c", 0x".as_ptr()), {
                String_::FormatHexInt(t_1.p(), c as i32);
                t_1.live()
            })
        };
    }
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn internal_PrintCharAndCodeTo_u8_u8_ostream_ptr_253_9229c(c: u8, os: *mut ostream) {
    // First, print c as a literal in the most readable form we can find.
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(os, internal_GetCharWidthPrefix_u8_8146d(c)),
        c"'".as_ptr(),
    );
    let format = internal_PrintAsCharLiteralTo_u8_u8_ostream_ptr_151_51b82(c, os);
    op_shl_char_traits_i8_i8_ptr(os, c"'".as_ptr());
    // To aid user debugging, we also print c's code in decimal, unless
    // it's 0 (in which case c was printed as '\\0', making the code
    // obvious).
    if c == 0 {
        return;
    }
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c" (".as_ptr()), c as i32);
    // For more convenience, we print c's code again in hexadecimal,
    // unless c was already printed in the form '\x##' or the code is in
    // [1, 9].
    if !(format as i32 == kHexEscape as i32 || (1 <= c && c <= 9)) {
        {
            rt::temp!(t_1, string);
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c", 0x".as_ptr()), {
                String_::FormatHexInt(t_1.p(), c as i32);
                t_1.live()
            })
        };
    }
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn PrintCharAndCodeTo_i32(c: i32, os: *mut ostream) {
    // First, print c as a literal in the most readable form we can find.
    op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, GetCharWidthPrefix_i32(c)), c"'".as_ptr());
    let format = PrintAsCharLiteralTo_i32(c, os);
    op_shl_char_traits_i8_i8_ptr(os, c"'".as_ptr());
    // To aid user debugging, we also print c's code in decimal, unless
    // it's 0 (in which case c was printed as '\\0', making the code
    // obvious).
    if c == 0 {
        return;
    }
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c" (".as_ptr()), c);
    // For more convenience, we print c's code again in hexadecimal,
    // unless c was already printed in the form '\x##' or the code is in
    // [1, 9].
    if !(format as i32 == kHexEscape as i32 || (1 <= c && c <= 9)) {
        {
            rt::temp!(t_1, string);
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c", 0x".as_ptr()), {
                String_::FormatHexInt(t_1.p(), c);
                t_1.live()
            })
        };
    }
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
}

pub unsafe fn internal_PrintTo_u8_ostream_ptr_f6d5c(c: u8, os: *mut ostream) {
    internal_PrintCharAndCodeTo_u8_u8_ostream_ptr_253_9229c(c, os);
}

pub unsafe fn PrintTo(c: i8, os: *mut ostream) { PrintCharAndCodeTo_i8(c, os); }

// Prints a wchar_t as a symbol if it is printable or as its internal
// code otherwise and also as its code.  L'\0' is printed as "L'\\0'".
pub unsafe fn PrintTo_i32(wc: i32, os: *mut ostream) { PrintCharAndCodeTo_i32(wc, os); }

// TODO(dcheng): Consider making this delegate to PrintCharAndCodeTo() as well.
pub unsafe fn PrintTo_u32(c: u32, os: *mut ostream) {
    ostream::op_shl_u32(
        op_shl_i8_char_traits_i8(
            crate::lib::iomanip::op_shl_char_traits_i8(
                ostream::__Cr_op_shl_fn_912af(
                    op_shl_char_traits_i8_i8_ptr(ostream::__Cr_op_shl_fn_912af(os, Some(hex)), c"U+".as_ptr()),
                    Some(uppercase),
                ),
                setfill_i8(b'0' as i8),
            ),
            setw(4),
        ),
        c,
    );
}

// char8_t and char16_t hold code units, not code points, so the U+XXXX
// notation only applies to the values that encode a code point on their own.
// The rest -- non-ASCII char8_t, which are always part of a multi-unit UTF-8
// sequence, and the UTF-16 surrogates -- are printed as code units.
pub unsafe fn PrintTo_u16(c: u16, os: *mut ostream) {
    if c >= 0xD800 && c <= 0xDFFF {
        PrintCharAndCodeTo_u16(c, os);
    } else {
        PrintTo_u32(c as u32, os);
    }
}

pub unsafe fn internal_PrintTo_u8_ostream_ptr_014cb(c: u8, os: *mut ostream) {
    if c >= 0x80 {
        internal_PrintCharAndCodeTo_u8_u8_ostream_ptr_253_4f39e(c, os);
    } else {
        PrintTo_u32(c as u32, os);
    }
}

pub unsafe fn PrintTo_u128(v: u128, os: *mut ostream) {
    if v == 0 {
        op_shl_char_traits_i8_i8_ptr(os, c"0".as_ptr());
        return;
    }
    // Buffer large enough for ceil(log10(2^128))==39 and the null terminator
    rt::large!(buf, [i8; 40]);
    let mut p: *mut i8 = (buf as *mut i8).add(size_of::<[i8; 40]>());
    let mut high = (v >> 64) as usize;
    let mut low = v as usize;
    p = p.sub(1);
    *p = 0;
    while high != 0 || low != 0 {
        let high_mod: usize = high % 10;
        high = high / 10;
        // This is the long division algorithm specialized for a divisor of 10 and
        // only two elements.
        // Notable values:
        //   2^64 / 10 == 1844674407370955161
        //   2^64 % 10 == 6
        let carry: usize = 6usize.wrapping_mul(high_mod).wrapping_add(low % 10);
        low = (low / 10).wrapping_add(high_mod.wrapping_mul(1844674407370955161)).wrapping_add(carry / 10);
        let digit = (carry % 10) as i8;
        p = p.sub(1);
        *p = (b'0' as i8).wrapping_add(digit);
    }
    op_shl_char_traits_i8_i8_ptr(os, p);
}

pub unsafe fn PrintTo_i128(v: i128, os: *mut ostream) {
    let mut uv = v as u128;
    if v < 0 {
        op_shl_char_traits_i8_i8_ptr(os, c"-".as_ptr());
        uv = uv.wrapping_neg();
    }
    PrintTo_u128(uv, os);
}

// Prints the given array of characters to the ostream.  CharType must be either
// char, char8_t, char16_t, char32_t, or wchar_t.
// The array starts at begin (which may be nullptr) and contains len characters.
// The array may include '\0' characters and may not be NUL-terminated.
pub unsafe fn PrintCharsAsStringTo_u16(begin: *const u16, len: usize, os: *mut ostream) -> CharFormat {
    let quote_prefix = GetCharWidthPrefix_u16(0);
    op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, quote_prefix), c"\"".as_ptr());
    let mut is_previous_hex: bool = false;
    let mut print_format: CharFormat = kAsIs;
    for index in 0..len {
        let cur = *begin.add(index);
        if is_previous_hex && IsXDigit_u16(cur) {
            // Previous character is of '\x..' form and this character can be
            // interpreted as another hexadecimal digit in its number. Break string to
            // disambiguate.
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c"\" ".as_ptr()), quote_prefix),
                c"\"".as_ptr(),
            );
        }
        is_previous_hex = PrintAsStringLiteralTo_u16(cur, os) as i32 == kHexEscape as i32;
        // Remember if any characters required hex escaping.
        if is_previous_hex {
            print_format = kHexEscape;
        }
    }
    op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr());
    print_format
}

pub unsafe fn PrintCharsAsStringTo_u32(begin: *const u32, len: usize, os: *mut ostream) -> CharFormat {
    let quote_prefix = GetCharWidthPrefix_u32(0);
    op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, quote_prefix), c"\"".as_ptr());
    let mut is_previous_hex: bool = false;
    let mut print_format: CharFormat = kAsIs;
    for index in 0..len {
        let cur = *begin.add(index);
        if is_previous_hex && IsXDigit_u32(cur) {
            // Previous character is of '\x..' form and this character can be
            // interpreted as another hexadecimal digit in its number. Break string to
            // disambiguate.
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c"\" ".as_ptr()), quote_prefix),
                c"\"".as_ptr(),
            );
        }
        is_previous_hex = PrintAsStringLiteralTo_u32(cur, os) as i32 == kHexEscape as i32;
        // Remember if any characters required hex escaping.
        if is_previous_hex {
            print_format = kHexEscape;
        }
    }
    op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr());
    print_format
}

pub unsafe fn PrintCharsAsStringTo_u8(begin: *const u8, len: usize, os: *mut ostream) -> CharFormat {
    let quote_prefix = internal_GetCharWidthPrefix_u8_bc7f3(0);
    op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, quote_prefix), c"\"".as_ptr());
    let mut is_previous_hex: bool = false;
    let mut print_format: CharFormat = kAsIs;
    for index in 0..len {
        let cur = *begin.add(index);
        if is_previous_hex && IsXDigit_u8(cur) {
            // Previous character is of '\x..' form and this character can be
            // interpreted as another hexadecimal digit in its number. Break string to
            // disambiguate.
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c"\" ".as_ptr()), quote_prefix),
                c"\"".as_ptr(),
            );
        }
        is_previous_hex = PrintAsStringLiteralTo_u8(cur, os) as i32 == kHexEscape as i32;
        // Remember if any characters required hex escaping.
        if is_previous_hex {
            print_format = kHexEscape;
        }
    }
    op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr());
    print_format
}

pub unsafe fn PrintCharsAsStringTo_i8(begin: *const i8, len: usize, os: *mut ostream) -> CharFormat {
    let quote_prefix = internal_GetCharWidthPrefix_i8_48679(0);
    op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, quote_prefix), c"\"".as_ptr());
    let mut is_previous_hex: bool = false;
    let mut print_format: CharFormat = kAsIs;
    for index in 0..len {
        let cur = *begin.add(index);
        if is_previous_hex && IsXDigit(cur) {
            // Previous character is of '\x..' form and this character can be
            // interpreted as another hexadecimal digit in its number. Break string to
            // disambiguate.
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c"\" ".as_ptr()), quote_prefix),
                c"\"".as_ptr(),
            );
        }
        is_previous_hex = PrintAsStringLiteralTo(cur, os) as i32 == kHexEscape as i32;
        // Remember if any characters required hex escaping.
        if is_previous_hex {
            print_format = kHexEscape;
        }
    }
    op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr());
    print_format
}

pub unsafe fn PrintCharsAsStringTo_i32(begin: *const i32, len: usize, os: *mut ostream) -> CharFormat {
    let quote_prefix = GetCharWidthPrefix_i32(0);
    op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, quote_prefix), c"\"".as_ptr());
    let mut is_previous_hex: bool = false;
    let mut print_format: CharFormat = kAsIs;
    for index in 0..len {
        let cur = *begin.add(index);
        if is_previous_hex && IsXDigit_i32(cur) {
            // Previous character is of '\x..' form and this character can be
            // interpreted as another hexadecimal digit in its number. Break string to
            // disambiguate.
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c"\" ".as_ptr()), quote_prefix),
                c"\"".as_ptr(),
            );
        }
        is_previous_hex = PrintAsStringLiteralTo_i32(cur, os) as i32 == kHexEscape as i32;
        // Remember if any characters required hex escaping.
        if is_previous_hex {
            print_format = kHexEscape;
        }
    }
    op_shl_char_traits_i8_i8_ptr(os, c"\"".as_ptr());
    print_format
}

// Prints a (const) char/wchar_t array of 'len' elements, starting at address
// 'begin'.  CharType must be either char or wchar_t.
pub unsafe fn UniversalPrintCharArray_u16(begin: *const u16, len: usize, os: *mut ostream) {
    // The code
    //   const char kFoo[] = "foo";
    // generates an array of 4, not 3, elements, with the last one being '\0'.
    //
    // Therefore when printing a char array, we don't print the last element if
    // it's '\0', such that the output matches the string literal as it's
    // written in the source code.
    if len > 0 && *begin.add(len.wrapping_sub(1)) == 0 {
        PrintCharsAsStringTo_u16(begin, len.wrapping_sub(1), os);
        return;
    }
    // If, however, the last element in the array is not '\0', e.g.
    //    const char kFoo[] = { 'f', 'o', 'o' };
    // we must print the entire array.  We also print a message to indicate
    // that the array is not NUL-terminated.
    PrintCharsAsStringTo_u16(begin, len, os);
    op_shl_char_traits_i8_i8_ptr(os, c" (no terminating NUL)".as_ptr());
}

pub unsafe fn UniversalPrintCharArray_u32(begin: *const u32, len: usize, os: *mut ostream) {
    // The code
    //   const char kFoo[] = "foo";
    // generates an array of 4, not 3, elements, with the last one being '\0'.
    //
    // Therefore when printing a char array, we don't print the last element if
    // it's '\0', such that the output matches the string literal as it's
    // written in the source code.
    if len > 0 && *begin.add(len.wrapping_sub(1)) == 0 {
        PrintCharsAsStringTo_u32(begin, len.wrapping_sub(1), os);
        return;
    }
    // If, however, the last element in the array is not '\0', e.g.
    //    const char kFoo[] = { 'f', 'o', 'o' };
    // we must print the entire array.  We also print a message to indicate
    // that the array is not NUL-terminated.
    PrintCharsAsStringTo_u32(begin, len, os);
    op_shl_char_traits_i8_i8_ptr(os, c" (no terminating NUL)".as_ptr());
}

pub unsafe fn UniversalPrintCharArray_u8(begin: *const u8, len: usize, os: *mut ostream) {
    // The code
    //   const char kFoo[] = "foo";
    // generates an array of 4, not 3, elements, with the last one being '\0'.
    //
    // Therefore when printing a char array, we don't print the last element if
    // it's '\0', such that the output matches the string literal as it's
    // written in the source code.
    if len > 0 && *begin.add(len.wrapping_sub(1)) == 0 {
        PrintCharsAsStringTo_u8(begin, len.wrapping_sub(1), os);
        return;
    }
    // If, however, the last element in the array is not '\0', e.g.
    //    const char kFoo[] = { 'f', 'o', 'o' };
    // we must print the entire array.  We also print a message to indicate
    // that the array is not NUL-terminated.
    PrintCharsAsStringTo_u8(begin, len, os);
    op_shl_char_traits_i8_i8_ptr(os, c" (no terminating NUL)".as_ptr());
}

pub unsafe fn UniversalPrintCharArray_i8(begin: *const i8, len: usize, os: *mut ostream) {
    // The code
    //   const char kFoo[] = "foo";
    // generates an array of 4, not 3, elements, with the last one being '\0'.
    //
    // Therefore when printing a char array, we don't print the last element if
    // it's '\0', such that the output matches the string literal as it's
    // written in the source code.
    if len > 0 && *begin.add(len.wrapping_sub(1)) == 0 {
        PrintCharsAsStringTo_i8(begin, len.wrapping_sub(1), os);
        return;
    }
    // If, however, the last element in the array is not '\0', e.g.
    //    const char kFoo[] = { 'f', 'o', 'o' };
    // we must print the entire array.  We also print a message to indicate
    // that the array is not NUL-terminated.
    PrintCharsAsStringTo_i8(begin, len, os);
    op_shl_char_traits_i8_i8_ptr(os, c" (no terminating NUL)".as_ptr());
}

pub unsafe fn UniversalPrintCharArray_i32(begin: *const i32, len: usize, os: *mut ostream) {
    // The code
    //   const char kFoo[] = "foo";
    // generates an array of 4, not 3, elements, with the last one being '\0'.
    //
    // Therefore when printing a char array, we don't print the last element if
    // it's '\0', such that the output matches the string literal as it's
    // written in the source code.
    if len > 0 && *begin.add(len.wrapping_sub(1)) == 0 {
        PrintCharsAsStringTo_i32(begin, len.wrapping_sub(1), os);
        return;
    }
    // If, however, the last element in the array is not '\0', e.g.
    //    const char kFoo[] = { 'f', 'o', 'o' };
    // we must print the entire array.  We also print a message to indicate
    // that the array is not NUL-terminated.
    PrintCharsAsStringTo_i32(begin, len, os);
    op_shl_char_traits_i8_i8_ptr(os, c" (no terminating NUL)".as_ptr());
}

// Prints a (const) char array of 'len' elements, starting at address 'begin'.
pub unsafe fn UniversalPrintArray(begin: *const i8, len: usize, os: *mut ostream) {
    UniversalPrintCharArray_i8(begin, len, os);
}

// Prints a (const) char8_t array of 'len' elements, starting at address
// 'begin'.
pub unsafe fn UniversalPrintArray_u8_ptr(begin: *const u8, len: usize, os: *mut ostream) {
    UniversalPrintCharArray_u8(begin, len, os);
}

// Prints a (const) char16_t array of 'len' elements, starting at address
// 'begin'.
pub unsafe fn UniversalPrintArray_u16_ptr(begin: *const u16, len: usize, os: *mut ostream) {
    UniversalPrintCharArray_u16(begin, len, os);
}

// Prints a (const) char32_t array of 'len' elements, starting at address
// 'begin'.
pub unsafe fn UniversalPrintArray_u32_ptr(begin: *const u32, len: usize, os: *mut ostream) {
    UniversalPrintCharArray_u32(begin, len, os);
}

// Prints a (const) wchar_t array of 'len' elements, starting at address
// 'begin'.
pub unsafe fn UniversalPrintArray_i32_ptr(begin: *const i32, len: usize, os: *mut ostream) {
    UniversalPrintCharArray_i32(begin, len, os);
}

pub unsafe fn GetLength_u16(s: *const u16) -> usize { char_traits_u16::length(s) }

pub unsafe fn GetLength_u32(s: *const u32) -> usize { char_traits_u32::length(s) }

pub unsafe fn GetLength_u8(s: *const u8) -> usize { char_traits_u8::length(s) }

pub unsafe fn GetLength_i8(s: *const i8) -> usize { char_traits_i8::__Cr_length_i8_ptr_e0c70(s) }

pub unsafe fn GetLength_i32(s: *const i32) -> usize { char_traits_i32::__Cr_length_i32_ptr_47f49(s) }

// Prints a null-terminated C-style string to the ostream.
pub unsafe fn PrintCStringTo_u16(s: *const u16, os: *mut ostream) {
    if s.is_null() {
        op_shl_char_traits_i8_i8_ptr(os, c"NULL".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(os, ImplicitCast__const_void_ptr(s as *const rt::c_void)),
            c" pointing to ".as_ptr(),
        );
        PrintCharsAsStringTo_u16(s, GetLength_u16(s), os);
    }
}

pub unsafe fn PrintCStringTo_u32(s: *const u32, os: *mut ostream) {
    if s.is_null() {
        op_shl_char_traits_i8_i8_ptr(os, c"NULL".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(os, ImplicitCast__const_void_ptr(s as *const rt::c_void)),
            c" pointing to ".as_ptr(),
        );
        PrintCharsAsStringTo_u32(s, GetLength_u32(s), os);
    }
}

pub unsafe fn PrintCStringTo_u8(s: *const u8, os: *mut ostream) {
    if s.is_null() {
        op_shl_char_traits_i8_i8_ptr(os, c"NULL".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(os, ImplicitCast__const_void_ptr(s as *const rt::c_void)),
            c" pointing to ".as_ptr(),
        );
        PrintCharsAsStringTo_u8(s, GetLength_u8(s), os);
    }
}

pub unsafe fn PrintCStringTo_i8(s: *const i8, os: *mut ostream) {
    if s.is_null() {
        op_shl_char_traits_i8_i8_ptr(os, c"NULL".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(os, ImplicitCast__const_void_ptr(s as *const rt::c_void)),
            c" pointing to ".as_ptr(),
        );
        PrintCharsAsStringTo_i8(s, GetLength_i8(s), os);
    }
}

pub unsafe fn PrintCStringTo_i32(s: *const i32, os: *mut ostream) {
    if s.is_null() {
        op_shl_char_traits_i8_i8_ptr(os, c"NULL".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(os, ImplicitCast__const_void_ptr(s as *const rt::c_void)),
            c" pointing to ".as_ptr(),
        );
        PrintCharsAsStringTo_i32(s, GetLength_i32(s), os);
    }
}

pub unsafe fn PrintTo_i8_ptr(s: *const i8, os: *mut ostream) { PrintCStringTo_i8(s, os); }

pub unsafe fn PrintTo_u8_ptr(s: *const u8, os: *mut ostream) { PrintCStringTo_u8(s, os); }

pub unsafe fn PrintTo_u16_ptr(s: *const u16, os: *mut ostream) { PrintCStringTo_u16(s, os); }

pub unsafe fn PrintTo_u32_ptr(s: *const u32, os: *mut ostream) { PrintCStringTo_u32(s, os); }

pub unsafe fn PrintTo_i32_ptr(s: *const i32, os: *mut ostream) { PrintCStringTo_i32(s, os); }

pub unsafe fn ContainsUnprintableControlCodes(str_: *const i8, length: usize) -> bool {
    let mut s = str_ as *const u8;
    for _ in 0..length {
        let ch = *s;
        s = s.add(1);
        if iscntrl(ch as i32) != 0 {
            match ch {
                b'\t' | b'\n' | b'\r' => {}
                _ => return true,
            }
        }
    }
    false
}

pub unsafe fn IsUTF8TrailByte(t: u8) -> bool { 0x80 <= t && t <= 0xbf }

pub unsafe fn IsValidUTF8(str_: *const i8, length: usize) -> bool {
    let s = str_ as *const u8;
    let mut i: usize = 0;
    while i < length {
        let lead = *s.add(i);
        i = i.wrapping_add(1);
        if lead <= 0x7f {
            continue;
        }
        if lead < 0xc2 {
            return false;
        } else if lead <= 0xdf && i.wrapping_add(1) <= length && IsUTF8TrailByte(*s.add(i)) {
            i = i.wrapping_add(1);
        } else if 0xe0 <= lead
            && lead <= 0xef
            && i.wrapping_add(2) <= length
            && IsUTF8TrailByte(*s.add(i))
            && IsUTF8TrailByte(*s.add(i.wrapping_add(1)))
            && (lead != 0xe0 || *s.add(i) >= 0xa0)
            && (lead != 0xed || *s.add(i) < 0xa0)
        {
            i = i.wrapping_add(2);
        } else if 0xf0 <= lead
            && lead <= 0xf4
            && i.wrapping_add(3) <= length
            && IsUTF8TrailByte(*s.add(i))
            && IsUTF8TrailByte(*s.add(i.wrapping_add(1)))
            && IsUTF8TrailByte(*s.add(i.wrapping_add(2)))
            && (lead != 0xf0 || *s.add(i) >= 0x90)
            && (lead != 0xf4 || *s.add(i) < 0x90)
        {
            i = i.wrapping_add(3);
        } else {
            return false;
        }
    }
    true
}

pub unsafe fn ConditionalPrintAsText(str_: *const i8, length: usize, os: *mut ostream) {
    if !ContainsUnprintableControlCodes(str_, length) && IsValidUTF8(str_, length) {
        op_shl_char_traits_i8_i8_ptr(
            crate::lib::__ostream::basic_ostream::op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr(os, c"\n    As Text: \"".as_ptr()),
                string_view::new_i8_ptr_usize(str_, length),
            ),
            c"\"".as_ptr(),
        );
    }
}

pub unsafe fn PrintStringTo(s: string_view, os: *mut ostream) {
    if PrintCharsAsStringTo_i8(s.__Cr_data_const_6cc5d(), s.__Cr_size_const_ed89c(), os) as i32 == kHexEscape as i32 {
        if *FLAGS_gtest_print_utf8.p() {
            ConditionalPrintAsText(s.__Cr_data_const_6cc5d(), s.__Cr_size_const_ed89c(), os);
        }
    }
}

pub unsafe fn PrintU8StringTo(s: u8string_view, os: *mut ostream) { PrintCharsAsStringTo_u8(s.data(), s.size(), os); }

pub unsafe fn PrintU16StringTo(s: u16string_view, os: *mut ostream) {
    PrintCharsAsStringTo_u16(s.data(), s.size(), os);
}

pub unsafe fn PrintU32StringTo(s: u32string_view, os: *mut ostream) {
    PrintCharsAsStringTo_u32(s.data(), s.size(), os);
}

pub unsafe fn PrintWideStringTo(s: wstring_view, os: *mut ostream) {
    PrintCharsAsStringTo_i32(s.__Cr_data_const_8f326(), s.__Cr_size_const_926c0(), os);
}
