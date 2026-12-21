// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/sstream

use crate::copies::lib::istream::istream;
use crate::imports::basic_istringstream_vtt;
use crate::lib::ios::{ios, ios_base};
use crate::lib::string::string;
use crate::src::copies::lib::sstream::istringstream;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

impl istringstream {
    #[inline]
    pub unsafe fn construct(&self, __s: Ptr<string>, __wch: u32) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();
        self.construct_base(basic_istringstream_vtt.p().cast(), __s, __wch);
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>, __s: Ptr<string>, __wch: u32) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.p().cast::<istream>().construct_base(vtt.add(1), self.__sb.p().cast());
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.__sb.construct_with_value(__s, __wch | ios_base::IN);
    }
}
