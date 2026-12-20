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

use crate::lib::__tree::{__tree_2d39, __tree_iterator_af2b};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::map::map_string_string;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, forward_as_tuple};

impl map_string_string {
    pub unsafe fn __Cr_op_index_string_ref_b441d(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> *mut basic_string<i8> {
        &raw mut (*__tree_iterator_af2b::__Cr_op_arrow_const_e5f95(
            &__tree_2d39::__emplace_unique_4bf6(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}
