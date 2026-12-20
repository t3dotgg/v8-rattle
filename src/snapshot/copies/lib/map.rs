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

use crate::lib::list::list;
use crate::lib::map::{MapI32String, MapIteratorI32String, MapRootIndex};
use crate::lib::memory::{__static_fancy_pointer_cast, allocator};
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::string::string;
use crate::lib::tree::{TreeI32String, TreeNodeI32String, TreeRootIndex, __tree_iterator, __tree_node, __tree_node_base};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_9, tuple_1};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, PairU32ConstRootIndex, pair};
use crate::opaque::{ValueTypeRootIndex, __value_type};
use crate::src::roots::roots::RootIndex;

impl MapRootIndex {
    #[inline]
    pub unsafe fn destroy_root_index(this: *mut Self) { TreeRootIndex::destroy_root_index(&raw mut (*this).__tree); }

    pub unsafe fn index_copy_root_index(
        this: *mut Self,
        __k: *const u32,
    ) -> *mut list<RootIndex, allocator<RootIndex>> {
        &raw mut (*__tree_iterator::<ValueTypeRootIndex, *mut __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>::arrow(&TreeRootIndex::__emplace_unique_u32_tuple(&raw mut (*this).__tree, PIECEWISE_CONSTRUCT_STATIC.p(), &mut forward_as_tuple_9::<*const u32, tuple_1<*const u32>>(__k), &mut forward_as_tuple()).first)).second
    }
}

impl MapI32String {
    #[inline]
    pub unsafe fn at(this: *mut Self, __arg: *mut *const i8) -> *mut i32 {
        let __child = TreeI32String::__find_equal_mut_6::<*const i8>(&raw mut (*this).__tree, __arg).second;
        if (*__child).is_null() {
            __throw_out_of_range_2(c"map::at:  key not found".as_ptr());
        }
        &raw mut (*TreeNodeI32String::__get_value(__static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32String>(
            *__child,
        )))
        .second
    }

    #[inline]
    pub unsafe fn emplace_i32(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut i32,
    ) -> pair<MapIteratorI32String, bool> {
        pair::<MapIteratorI32String, bool>::from_pair::<
            __tree_iterator<__value_type<string, i32>, *mut TreeNodeI32String>,
        >(TreeI32String::__emplace_unique_i32_i8(&raw mut (*this).__tree, __args, __args_2))
    }

    #[inline]
    pub unsafe fn insert_pair(this: *mut Self, __p: *mut pair<*const i8, i32>) -> pair<MapIteratorI32String, bool> {
        pair::<MapIteratorI32String, bool>::from_pair::<
            __tree_iterator<__value_type<string, i32>, *mut TreeNodeI32String>,
        >(TreeI32String::__emplace_unique_string_value_type_i32_str(&raw mut (*this).__tree, __p))
    }
}
