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

use crate::lib::map::{MapBoolUsizePair, __map_iterator};
use crate::lib::tree::{TreeBoolUsizePair, TreeIteratorBool};
use crate::lib::utility::pair;

impl MapBoolUsizePair {
    #[inline]
    pub unsafe fn insert_pair(
        this: *mut Self,
        __p: *mut pair<pair<usize, usize>, bool>,
    ) -> pair<__map_iterator<TreeIteratorBool>, bool> {
        pair::<__map_iterator<TreeIteratorBool>, bool>::from_pair::<TreeIteratorBool>(
            TreeBoolUsizePair::__emplace_unique_usize_pair_value_type(&raw mut (*this).__tree, __p),
        )
    }
}
