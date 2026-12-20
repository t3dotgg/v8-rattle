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
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeStringConst, TreeStringBasicStringString, __tree_iterator};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_9, tuple_1};
use crate::lib::utility::PIECEWISE_CONSTRUCT_STATIC;
use crate::opaque::__value_type;

impl MapStringBasicStringString {
    pub unsafe fn index_copy_string_basic_string_string_2(this: *mut Self, __k: *const string) -> *mut string {
        &raw mut (*__tree_iterator::<__value_type<string, string>, *mut TreeNodeStringConst>::arrow(
            &TreeStringBasicStringString::__emplace_unique_string_tuple_string_basic_string(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const string, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}
