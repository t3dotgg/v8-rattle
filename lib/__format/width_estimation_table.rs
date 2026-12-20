// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// UNICODE, INC. LICENSE AGREEMENT - DATA FILES AND SOFTWARE
//
// See Terms of Use <https://www.unicode.org/copyright.html>
// for definitions of Unicode Inc.'s Data Files and Software.
//
// NOTICE TO USER: Carefully read the following legal agreement.
// BY DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING UNICODE INC.'S
// DATA FILES ("DATA FILES"), AND/OR SOFTWARE ("SOFTWARE"),
// YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
// TERMS AND CONDITIONS OF THIS AGREEMENT.
// IF YOU DO NOT AGREE, DO NOT DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE
// THE DATA FILES OR SOFTWARE.
//
// COPYRIGHT AND PERMISSION NOTICE
//
// Copyright (c) 1991-2022 Unicode, Inc. All rights reserved.
// Distributed under the Terms of Use in https://www.unicode.org/copyright.html.
//
// Permission is hereby granted, free of charge, to any person obtaining
// a copy of the Unicode data files and any associated documentation
// (the "Data Files") or Unicode software and any associated documentation
// (the "Software") to deal in the Data Files or Software
// without restriction, including without limitation the rights to use,
// copy, modify, merge, publish, distribute, and/or sell copies of
// the Data Files or Software, and to permit persons to whom the Data Files
// or Software are furnished to do so, provided that either
// (a) this copyright and permission notice appear with all copies
// of the Data Files or Software, or
// (b) this copyright and permission notice appear in associated
// Documentation.
//
// THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF
// ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
// WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
// NONINFRINGEMENT OF THIRD PARTY RIGHTS.
// IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS
// NOTICE BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL
// DAMAGES, OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE,
// DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
// TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
// PERFORMANCE OF THE DATA FILES OR SOFTWARE.
//
// Except as contained in this notice, the name of a copyright holder
// shall not be used in advertising or otherwise to promote the sale,
// use or other dealings in these Data Files or Software without prior
// written authorization of the copyright holder.
//
// From third_party/libc++/src/include/__format/width_estimation_table.h

use crate::lib::__iterator::access::{__Cr_begin_T_23_2e67b, __Cr_end_T_28_45b61};
use crate::test_::shared::copies::lib::__algorithm::upper_bound::upper_bound_const_u32_ptr_u32;

/// The entries of the characters with an estimated width of 2.
///
/// Contains the entries for [format.string.std]/12
///  -  Any code point with the East_Asian_Width="W" or East_Asian_Width="F"
///     Derived Extracted Property as described by UAX #44
/// - U+4DC0 - U+4DFF (Yijing Hexagram Symbols)
/// - U+1F300 - U+1F5FF (Miscellaneous Symbols and Pictographs)
/// - U+1F900 - U+1F9FF (Supplemental Symbols and Pictographs)
///
/// The data is generated from
/// - https://www.unicode.org/Public/UCD/latest/ucd/EastAsianWidth.txt
/// - The "overrides" in [format.string.std]/12
///
/// The format of EastAsianWidth.txt is two fields separated by a semicolon.
/// Field 0: Unicode code point value or range of code point values
/// Field 1: East_Asian_Width property, consisting of one of the following values:
///         "A", "F", "H", "N", "Na", "W"
///  - All code points, assigned or unassigned, that are not listed
///      explicitly are given the value "N".
///  - The unassigned code points in the following blocks default to "W":
///         CJK Unified Ideographs Extension A: U+3400..U+4DBF
///         CJK Unified Ideographs:             U+4E00..U+9FFF
///         CJK Compatibility Ideographs:       U+F900..U+FAFF
///  - All undesignated code points in Planes 2 and 3, whether inside or
///      outside of allocated blocks, default to "W":
///         Plane 2:                            U+20000..U+2FFFD
///         Plane 3:                            U+30000..U+3FFFD
///
/// The table is similar to the table
///  __extended_grapheme_custer_property_boundary::__entries
/// which explains the details of these classes. The only difference is this
/// table lacks a property, thus having more bits available for the size.
///
/// The maximum code point that has an estimated width of 2 is U+3FFFD. This
/// value can be encoded in 18 bits. Thus the upper 3 bits of the code point
/// are always 0. These 3 bits are used to enlarge the offset range. This
/// optimization reduces the table in Unicode 15 from 184 to 104 entries,
/// saving 320 bytes.
///
/// The data has 2 values:
/// - bits [0, 13] The size of the range, allowing 16384 elements.
/// - bits [14, 31] The lower bound code point of the range. The upper bound of
///   the range is lower bound + size.
pub static __entries: rt::Const<[u32; 110]> = rt::Const::new([
    0x0440005f, 0x08c68001, 0x08ca4001, 0x08fa4003, 0x08fc0000, 0x08fcc000, 0x097f4001, 0x09850001, 0x098c0007,
    0x0992000b, 0x099fc000, 0x09a28005, 0x09a4c000, 0x09a84000, 0x09aa8001, 0x09af4001, 0x09b10001, 0x09b38000,
    0x09b50000, 0x09ba8000, 0x09bc8001, 0x09bd4000, 0x09be8000, 0x09bf4000, 0x09c14000, 0x09c28001, 0x09ca0000,
    0x09d30000, 0x09d38000, 0x09d4c002, 0x09d5c000, 0x09e54002, 0x09ec0000, 0x09efc000, 0x0ac6c001, 0x0ad40000,
    0x0ad54000, 0x0ba00019, 0x0ba6c058, 0x0bc000d5, 0x0bfc004e, 0x0c104055, 0x0c264066, 0x0c41402a, 0x0c4c405d,
    0x0c640055, 0x0c7bc02f, 0x0c880027, 0x0c943fff, 0x1c94323c, 0x29240036, 0x2a58001c, 0x2b002ba3, 0x3e4001ff,
    0x3f840009, 0x3f8c0022, 0x3f950012, 0x3f9a0003, 0x3fc0405f, 0x3ff80006, 0x5bf80004, 0x5bfc0001, 0x5c0017f7,
    0x620004d5, 0x633fc009, 0x6bfc0003, 0x6bfd4006, 0x6bff4001, 0x6c000122, 0x6c4c8000, 0x6c540002, 0x6c554000,
    0x6c590003, 0x6c5c018b, 0x74c00056, 0x74d80016, 0x7c010000, 0x7c33c000, 0x7c638000, 0x7c644009, 0x7c800002,
    0x7c84002b, 0x7c900008, 0x7c940001, 0x7c980005, 0x7cc0034f, 0x7da00045, 0x7db30000, 0x7db40002, 0x7db54002,
    0x7db70003, 0x7dbac001, 0x7dbd0008, 0x7df8000b, 0x7dfc0000, 0x7e4000ff, 0x7e9c000c, 0x7ea00009, 0x7ea3c037,
    0x7eb3800e, 0x7eb7c00a, 0x7ebc0008, 0x80003fff, 0x90003fff, 0xa0003fff, 0xb0003ffd, 0xc0003fff, 0xd0003fff,
    0xe0003fff, 0xf0003ffd,
]);

/// The upper bound entry of EastAsianWidth.txt.
///
/// Values greater than this value may have more than 18 significant bits.
/// They always have a width of 1. This property makes it possible to store
/// the table in its compact form.
pub const __table_upper_bound: u32 = 0x0003fffd;

#[inline]
pub unsafe fn __estimated_width(__code_point: u32) -> i32 {
    // Since __table_upper_bound contains the unshifted range do the
    // comparison without shifting.
    if __code_point > __table_upper_bound {
        return 1;
    }
    // When the code-point is less than the first element in the table
    // the lookup is quite expensive. Since quite some scripts are in
    // that range, it makes sense to validate that first.
    // The std_format_spec_string_unicode benchmark gives a measurable
    // improvement.
    if __code_point < (*__entries.p())[0] >> 14 {
        return 1;
    }
    let mut i: isize = rt::ptr_diff(
        upper_bound_const_u32_ptr_u32(
            __Cr_begin_T_23_2e67b::<u32, 110>(__entries.p()),
            __Cr_end_T_28_45b61::<u32, 110>(__entries.p()),
            &((__code_point << 14) | 0x3fff),
        ),
        __entries.p() as *const u32,
    );
    if i == 0 {
        return 1;
    }
    i = i.wrapping_sub(1);
    let upper_bound = (*(__entries.p() as *const u32).offset(i) >> 14)
        .wrapping_add(*(__entries.p() as *const u32).offset(i) & 0x3fff);
    1i32.wrapping_add((__code_point <= upper_bound) as i32)
}
