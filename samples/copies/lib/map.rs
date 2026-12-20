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

use crate::lib::map::{LazySynthThreeWayComparatorStringConst, MapStringBasicStringString};
use crate::lib::memory::UniquePtrStringValueTypeString;
use crate::lib::string::string;
use crate::lib::tree::{TreeStringBasicStringString, __tree_iterator};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_with_arg, tuple_1};
use crate::lib::utility::PIECEWISE_CONSTRUCT_STATIC;

impl MapStringBasicStringString {
    pub unsafe fn index_copy_string_basic_string_basic_string_2(this: *mut Self, __k: *const string) -> *mut string {
        &raw mut (*__tree_iterator::arrow(
            &TreeStringBasicStringString::__emplace_unique_tuple::<
                _,
                _,
                (),
                (),
                UniquePtrStringValueTypeString,
                *const string,
                LazySynthThreeWayComparatorStringConst,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}
