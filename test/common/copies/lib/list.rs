// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/list

use crate::lib::list::{ListU16, __list_const_iterator};
use crate::lib::memory::pointer_traits;
use crate::lib::utility::pair;
use rt::{Place as _, Ptr, Text as _};

impl __list_const_iterator<pair<i8, Ptr<i8>>> {
    #[inline]
    pub unsafe fn arrow(self) -> Ptr<pair<i8, Ptr<i8>>> {
        pointer_traits::pointer_to(self.__ptr.__as_node().__get_value())
    }
}

rt::leads!(__list_const_iterator<pair<i8, Ptr<i8>>> => pair<i8, Ptr<i8>>, |this| this.arrow());

impl rt::Destroy for ListU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListU16) { ListU16::destroy::<()>(&*this) }
}
