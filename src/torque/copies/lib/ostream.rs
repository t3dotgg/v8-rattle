//===---------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ostream/basic_ostream.h

use crate::lib::ostream::{__put_character_sequence, ostream};
use crate::lib::string_view::string_view;
use crate::src::torque::copies::lib::ios::IOS_TYPE_INFO;
use rt::{Place as _, Ptr, Text as _};

pub static OSTREAM_TYPE_INFO: rt::Const<rt::TypeInfo<rt::Bases<1>>> = rt::Const::new(rt::TypeInfo::with_bases(
    c"NSt4__Cr13basic_ostreamIcNS_11char_traitsIcEEEE",
    0,
    [rt::BaseInfo::virtual_at(IOS_TYPE_INFO.p().raw() as *const rt::TypeInfo, -24, true)],
));

pub unsafe fn print_string_view(__os: Ptr<ostream>, __sv: string_view) -> Ptr<ostream> {
    __put_character_sequence(__os, __sv.data(), __sv.size())
}
