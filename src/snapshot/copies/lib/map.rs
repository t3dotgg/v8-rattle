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

use crate::lib::map::{MapI32String, MapIteratorI32String, MapRootIndex};
use crate::lib::memory::__static_fancy_pointer_cast;
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::tree::{TreeI32String, TreeNodeI32String, TreeRootIndex};
use crate::lib::utility::pair;

impl MapRootIndex {
    #[inline]
    pub unsafe fn destroy_root_index(this: *mut Self) { TreeRootIndex::destroy_root_index(&raw mut (*this).__tree); }
}

impl MapI32String {
    #[inline]
    pub unsafe fn at(this: *mut Self, __arg: *mut *const i8) -> *mut i32 {
        let __child = TreeI32String::__find_equal_mut_2(&raw mut (*this).__tree, __arg).second;
        if (*__child).is_null() {
            __throw_out_of_range_2(c"map::at:  key not found".as_ptr());
        }
        &raw mut (*TreeNodeI32String::__get_value(__static_fancy_pointer_cast::<_, TreeNodeI32String>(*__child))).second
    }

    #[inline]
    pub unsafe fn emplace_str(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut i32,
    ) -> pair<MapIteratorI32String, bool> {
        pair::<MapIteratorI32String, bool>::from_pair(TreeI32String::__emplace_unique_i32(
            &raw mut (*this).__tree,
            __args,
            __args_2,
        ))
    }
}
