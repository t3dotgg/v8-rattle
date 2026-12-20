// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple

use crate::lib::tuple::{TupleImplIsizeUsize, TupleIsizeUsize, __tuple_leaf};

impl __tuple_leaf<0, usize> {
    #[inline]
    pub unsafe fn new_usize() -> Self { Self { __value: 0 } }
}

impl TupleImplIsizeUsize {
    #[inline]
    pub unsafe fn new_usize() -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, usize>::new_usize(),
            base___tuple_leaf_: __tuple_leaf::<1, isize>::new_5(),
            base___tuple_leaf__: __tuple_leaf::<2, isize>::new_5(),
        }
    }
}

impl TupleIsizeUsize {
    // [tuple.cnstr]

    /// tuple() constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new_usize() -> Self { Self { __base: TupleImplIsizeUsize::new_usize() } }
}
