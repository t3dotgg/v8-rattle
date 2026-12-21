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

use crate::lib::map::UserCounters;
use crate::lib::string::string;
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_2};
use crate::lib::utility::PIECEWISE_CONSTRUCT_STATIC;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use rt::{Place as _, Ptr, Text as _};

impl UserCounters {
    pub unsafe fn index_counter(&self, __k: Ptr<string>) -> Ptr<Counter> {
        self.__tree
            .__emplace_unique_string_move(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}
