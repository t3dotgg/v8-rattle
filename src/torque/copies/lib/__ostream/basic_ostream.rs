//===---------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ostream/basic_ostream.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__ostream::put_character_sequence::__Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_5677b;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::torque::copies::lib::ios::ios_TYPE_INFO;

pub static ostream_TYPE_INFO: rt::Const<rt::TypeInfo<rt::Bases<1>>> = rt::Const::new(rt::TypeInfo::with_bases(
    c"NSt4__Cr13basic_ostreamIcNS_11char_traitsIcEEEE",
    0,
    [rt::BaseInfo::virtual_at(ios_TYPE_INFO.p() as *const rt::TypeInfo, -24, true)],
));

pub unsafe fn op_shl_i8_char_traits_i8(
    __os: *mut ostream,
    __sv: basic_string_view<i8, char_traits_i8>,
) -> *mut ostream {
    __Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_5677b(__os, __sv.data(), __sv.size())
}
