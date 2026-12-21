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
use crate::lib::tuple::{forward_as_tuple_2, forward_as_tuple_with_arg};
use crate::lib::utility::PIECEWISE_CONSTRUCT_STATIC;
use rt::{Place as _, Ptr, Text as _};

impl MapStringBasicStringString {
    pub unsafe fn index_copy_string_basic_string_2(&self, __k: Ptr<string>) -> Ptr<string> {
        self.__tree
            .__emplace_unique_tuple_tuple(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}
