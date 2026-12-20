// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::lib::map::MapStringBasicStringString;
use crate::lib::memory::UniquePtrStringValueTypeTreeNodeStringBasicString;
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeIteratorStringBasicStringConst, TreeStringBasicStringString, __tree_node};
use crate::lib::tuple::{forward_as_tuple_10, forward_as_tuple_2, tuple_5};
use crate::lib::utility::{
    PIECEWISE_CONSTRUCT_STATIC, PairStringBasicStringConstStringBasicStringConst, piecewise_construct_t,
};
use crate::opaque::ValueTypeStringBasicStringConst;

impl MapStringBasicStringString {
    pub unsafe fn index_string_basic_string(this: *mut Self, __k: *const basic_string<i8>) -> *mut basic_string<i8> {
        &raw mut (*TreeIteratorStringBasicStringConst::arrow(
            &TreeStringBasicStringString::__emplace_unique_piecewise_construct_t_tuple_3::<
                *const piecewise_construct_t,
                *const basic_string<i8>,
                *mut tuple_5,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                tuple_5,
                (),
                (),
                UniquePtrStringValueTypeTreeNodeStringBasicString,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_10::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple_2(),
            )
            .first,
        ))
        .second
    }
}
