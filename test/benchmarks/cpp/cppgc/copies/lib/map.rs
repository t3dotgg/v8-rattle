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
use crate::lib::tree::{TreeCounter, TreeNodeCounter, __tree_iterator};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_move, tuple_1_2};
use crate::lib::utility::PIECEWISE_CONSTRUCT_STATIC;
use crate::opaque::__value_type;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;

impl UserCounters {
    pub unsafe fn index_counter(this: *mut Self, __k: *mut string) -> *mut Counter {
        &raw mut (*__tree_iterator::<__value_type<string, Counter>, *mut TreeNodeCounter>::arrow(
            &TreeCounter::__emplace_unique_string_move(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_move::<*mut string, tuple_1_2<*mut string>, string>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}
