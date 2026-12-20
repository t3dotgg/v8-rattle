//===---------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ostream/basic_ostream.h

use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::__ostream::put_character_sequence::__Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_5677b;
use crate::lib::string_view::string_view;

pub unsafe fn op_shl_i8_char_traits_i8(__os: *mut ostream, __sv: string_view) -> *mut ostream {
    __Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_5677b(
        __os,
        __sv.__Cr_data_const_9698f(),
        __sv.__Cr_size_const_0a016(),
    )
}
