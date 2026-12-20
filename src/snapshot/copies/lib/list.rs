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

use crate::imports::__libcpp_verbose_abort;
use crate::lib::list::{__list_node, __list_node_base, list};
use crate::lib::memory::allocator;
use crate::src::roots::roots::RootIndex;

impl __list_node<RootIndex> {
    #[inline]
    pub unsafe fn new_root_index(
        __prev: *mut __list_node_base<RootIndex>,
        __next: *mut __list_node_base<RootIndex>,
    ) -> Self {
        Self { base: __list_node_base::<RootIndex>::new(__prev, __next), __value: RootIndex::UndefinedValue }
    }
}

impl list<RootIndex, allocator<RootIndex>> {
    #[inline]
    pub unsafe fn front(this: *const Self) -> *const RootIndex {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:832: libc++ Hardening assertion !empty() failed: list::front called on empty list\n".as_ptr()
            )
        );
        __list_node::<RootIndex>::__get_value(__list_node_base::<RootIndex>::__as_node((*this).base.__end.__next))
    }
}
