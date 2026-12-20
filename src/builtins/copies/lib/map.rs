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

use crate::lib::__tree::__tree_4a9c;
use crate::lib::__utility::pair::{pair_0a8f, pair_const_pair_usize_usize_bool};
use crate::lib::map::map_pair_usize_usize_bool;

impl map_pair_usize_usize_bool {
    #[inline]
    pub unsafe fn insert_pair_pair_usize_usize_bool_0(
        this: *mut Self,
        __p: *mut pair_const_pair_usize_usize_bool,
    ) -> pair_0a8f {
        pair_0a8f::__Cr_new_T_185_7f1c3(__tree_4a9c::__emplace_unique_pair_pair_usize_usize_bool(
            &raw mut (*this).__tree_,
            __p,
        ))
    }
}
