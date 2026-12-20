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

use crate::lib::__tree::{__tree_2d39, __tree_iterator_98de};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::map::{__map_iterator_5ad6, map_string_string};
use crate::lib::string::string;
use crate::lib::tuple::forward_as_tuple;
use crate::src::copies::lib::tuple::forward_as_tuple_string_ref;

impl __map_iterator_5ad6 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::__Cr_op_inc_cbe74(this);
        t
    }
}

impl map_string_string {
    pub unsafe fn __Cr_op_index_string_ref_b441d(this: *mut Self, __k: *const string) -> *mut string {
        &raw mut (*__tree_iterator_98de::__Cr_op_arrow_const_c5023(
            &__tree_2d39::__emplace_unique_4bf6(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}
