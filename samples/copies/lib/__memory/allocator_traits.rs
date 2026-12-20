// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h

use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__tree::__tree_node_1f21;
use crate::lib::__utility::pair::pair;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::samples::copies::lib::__memory::construct_at::{
    __construct_at_414c, __construct_at_DefaultPlatform_42f1, __destroy_at_DefaultPlatform,
};

impl allocator_traits<allocator<DefaultPlatform>> {
    #[inline]
    pub unsafe fn construct_DefaultPlatform_0(p1: allocator<DefaultPlatform>, __p: *mut DefaultPlatform) {
        __construct_at_DefaultPlatform_42f1(__p);
    }

    #[inline]
    pub unsafe fn destroy_DefaultPlatform_0(p1: allocator<DefaultPlatform>, __p: *mut DefaultPlatform) {
        __destroy_at_DefaultPlatform(__p);
    }
}

impl allocator_traits<allocator<__tree_node_1f21>> {
    #[inline]
    pub unsafe fn construct_fec4(
        p1: allocator<__tree_node_1f21>,
        __p: *mut pair<string, string>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const string>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_414c(__p, __args, __args_4, __args_5);
    }
}
