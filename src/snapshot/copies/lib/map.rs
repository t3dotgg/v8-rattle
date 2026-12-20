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

use crate::lib::iterator::reverse_iterator;
use crate::lib::map::{MapI32String, MapRootIndex, __map_const_iterator};
use crate::lib::memory::__static_fancy_pointer_cast;
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::tree::{
    TreeConstIteratorU32ValueTypeRootIndex, TreeI32String, TreeIteratorI32String, TreeRootIndex, __tree_node,
    __tree_node_base,
};
use crate::lib::utility::{PairStringBasicStringConstI32, PairStringValueTypeTreeIteratorMapIteratorI32};
use crate::opaque::ValueTypeI32String;

impl MapRootIndex {
    #[inline]
    pub unsafe fn destroy_root_index(this: *mut Self) { TreeRootIndex::destroy_root_index(&raw mut (*this).__tree); }

    #[inline]
    pub unsafe fn crbegin(
        this: *const Self,
    ) -> reverse_iterator<__map_const_iterator<TreeConstIteratorU32ValueTypeRootIndex>> {
        Self::rbegin_const(this)
    }
}

impl MapI32String {
    #[inline]
    pub unsafe fn at(this: *mut Self, __arg: *mut *const i8) -> *mut i32 {
        let __child = TreeI32String::__find_equal_mut_str(&raw mut (*this).__tree, __arg).second;
        if (*__child).is_null() {
            __throw_out_of_range_2(c"map::at:  key not found".as_ptr());
        }
        &raw mut (*__tree_node::<ValueTypeI32String, PairStringBasicStringConstI32>::__get_value(
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeI32String, PairStringBasicStringConstI32>,
            >(*__child),
        ))
        .second
    }

    #[inline]
    pub unsafe fn emplace_str(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut i32,
    ) -> PairStringValueTypeTreeIteratorMapIteratorI32 {
        PairStringValueTypeTreeIteratorMapIteratorI32::from_pair_move::<TreeIteratorI32String>(
            TreeI32String::__emplace_unique_str(&raw mut (*this).__tree, __args, __args_2),
        )
    }
}
