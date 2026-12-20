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

use crate::lib::list::{ListConstIteratorI8, ListNodeBaseI8, ListNodeI8, ListU16};
use crate::lib::memory::PointerTraitsI8PairPtr;
use crate::lib::utility::pair;

impl ListConstIteratorI8 {
    #[inline]
    pub unsafe fn arrow(self) -> *const pair<i8, *const i8> {
        PointerTraitsI8PairPtr::pointer_to(ListNodeI8::__get_value(ListNodeBaseI8::__as_node(self.__ptr)))
    }
}

impl rt::Destroy for ListU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListU16) { ListU16::destroy_2(this) }
}
