// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/string_view

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::string_view::basic_string_view;

impl basic_string_view<i8, char_traits_i8> {
    #[inline]
    pub unsafe fn copy(self, __s: *mut i8, __n: usize, __pos: usize) -> usize {
        if __pos > self.size() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"string_view::copy".as_ptr());
        }
        let rlen = __n.min(self.size().wrapping_sub(__pos));
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_78697(__s, self.data().add(__pos), rlen);
        rlen
    }
}
