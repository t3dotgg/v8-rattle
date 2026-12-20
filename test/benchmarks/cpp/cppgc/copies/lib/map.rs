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

use crate::lib::__tree::{__tree_b5b3, __tree_iterator_d769};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::map::UserCounters;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;

impl UserCounters {
    pub unsafe fn __Cr_op_index_string_ref_222e3(this: *mut Self, __k: *mut basic_string<i8>) -> *mut Counter {
        &raw mut (*__tree_iterator_d769::__Cr_op_arrow_const_e5f95(
            &__tree_b5b3::__emplace_unique_c2bb(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}
