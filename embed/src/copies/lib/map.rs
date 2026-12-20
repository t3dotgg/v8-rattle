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
// What libv8.so has in another form than src/copies/lib/map.rs, or alone.

use super::*;

impl MultimapTask {
    #[inline]
    pub unsafe fn erase_f64(this: *mut Self, __p: MapIteratorTask) -> MapIteratorTask {
        MapIteratorTask::from___value_type(TreeTask::erase_f64(
            &raw mut (*this).__tree,
            __tree_const_iterator::<ValueTypeTask, *mut __tree_node<ValueTypeTask, PairF64Const>>::from___tree_iterator(
                __p.__i,
            ),
        ))
    }
}
