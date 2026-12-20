//===---------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ostream/basic_ostream.h

use crate::lib::ostream::{__put_character_sequence, basic_ostream};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::torque::copies::lib::ios::BASIC_IOS_TYPE_INFO;

pub static BASIC_OSTREAM_TYPE_INFO: rt::Const<rt::TypeInfo<rt::Bases<1>>> = rt::Const::new(rt::TypeInfo::with_bases(
    c"NSt4__Cr13basic_ostreamIcNS_11char_traitsIcEEEE",
    0,
    [rt::BaseInfo::virtual_at(BASIC_IOS_TYPE_INFO.p() as *const rt::TypeInfo, -24, true)],
));

pub unsafe fn print_string_view(
    __os: *mut basic_ostream,
    __sv: basic_string_view<i8, CharTraitsI8>,
) -> *mut basic_ostream {
    __put_character_sequence(__os, __sv.data(), __sv.size())
}
