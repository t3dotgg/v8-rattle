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

use crate::lib::list::{ListU16, __list_const_iterator, __list_node, __list_node_base};
use crate::lib::memory::pointer_traits;
use crate::lib::utility::pair;

impl __list_const_iterator<pair<i8, *const i8>> {
    #[inline]
    pub unsafe fn arrow(self) -> *const pair<i8, *const i8> {
        pointer_traits::<*const pair<i8, *const i8>>::pointer_to(__list_node::<pair<i8, *const i8>>::__get_value(
            __list_node_base::<pair<i8, *const i8>>::__as_node(self.__ptr),
        ))
    }
}

impl rt::Destroy for ListU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListU16) { ListU16::destroy_2(this) }
}
