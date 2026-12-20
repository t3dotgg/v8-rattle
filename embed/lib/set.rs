// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set
// What libv8.so has in another form than lib/set.rs, or alone.

use super::*;
use crate::lib::memory::DestroyAt;
use crate::src::base::growing_circular_queue::Allocate;

impl<_Key: Copy, _Compare: Copy> set<_Key, _Compare, allocator<_Key>, __tree<_Key, _Compare, allocator<_Key>>> {
    #[inline]
    pub unsafe fn insert_tree_const_iterator<T: Copy>(
        this: *mut Self,
        __p: __tree_const_iterator<_Key, *mut T>,
        __v: *mut _Key,
    ) -> __tree_const_iterator<_Key, *mut T>
    where
        unique_ptr_2<T, __tree_node_destructor<allocator<T>>>: rt::Destroy,
        __priority_tag_1:
            TryKeyExtractionImpl<_Key, *mut _Key, _Key, T, _Key, pair<__tree_iterator<_Key, *mut T>, bool>, _Key>,
        __tree<_Key, _Compare, allocator<_Key>>: FindEqualWithHint<_Key, T, _Key, ()>,
        allocator<T>: Allocate<T>,
        T: ConstructWithNa<allocator<T>, _Key, allocator<T>, _Key> + GetValue<_Key>,
    {
        __tree_const_iterator::from___tree_iterator(
            __tree::<_Key, _Compare, allocator<_Key>>::__emplace_hint_unique_move::<T>(
                &raw mut (*this).__tree,
                __p,
                __v,
            )
            .first,
        )
    }
}

impl<_Key: Copy> set<_Key, less<_Key>, allocator<_Key>, __tree<_Key, less<_Key>, allocator<_Key>>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        *mut _Key: DestroyAt<(), 0>,
    {
        __tree::<_Key, less<_Key>, allocator<_Key>>::destroy(&raw mut (*this).__tree);
    }
}
