// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use crate::lib::map::{LazySynthThreeWayComparatorPair, MapValueCompareI8CharTraitsI32Void};
use crate::lib::memory::{UniquePtrStringValueTypeTreeNodeI32, __static_fancy_pointer_cast, allocator, allocator_traits};
use crate::lib::tree::{
    TreeEmplaceUniqueClosureI32String, TreeEmplaceUniqueClosureI32String_2, TreeI32String, TreeIteratorI32String,
    TreeNodeRootIndex, TreeRootIndex, TreeTreeDeleterRootIndex, __tree_end_node, __tree_node, __tree_node_base,
    __tree_node_destructor,
};
use crate::lib::utility::{PairStringBasicStringConstI32, pair};
use crate::opaque::ValueTypeI32String;
use crate::src::snapshot::copies::lib::utility::__try_key_extraction;

impl __tree_node_destructor<allocator<TreeNodeRootIndex>> {
    #[inline]
    pub unsafe fn call_u32(this: *mut Self, __p: *mut TreeNodeRootIndex) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<TreeNodeRootIndex>>::destroy_u32(
                *(*this).__na,
                TreeNodeRootIndex::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<TreeNodeRootIndex>>::deallocate::<TreeNodeRootIndex>((*this).__na, __p, 1);
        }
    }
}

impl TreeTreeDeleterRootIndex {
    #[inline]
    pub unsafe fn call_root_index(this: *mut Self, __ptr: *mut TreeNodeRootIndex) {
        if __ptr.is_null() {
            return;
        }
        Self::call_root_index(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeRootIndex>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<TreeNodeRootIndex>>::destroy_u32(
            *(*this).__alloc,
            TreeNodeRootIndex::__get_value(__ptr),
        );
        allocator_traits::<allocator<TreeNodeRootIndex>>::deallocate::<TreeNodeRootIndex>((*this).__alloc, __ptr, 1);
        Self::call_root_index(this, __static_fancy_pointer_cast::<__tree_node_base, TreeNodeRootIndex>(right));
    }
}

impl TreeRootIndex {
    #[inline]
    pub unsafe fn destroy_root_index(this: *mut Self) {
        Self::destroy_with_nd_root_index(this, Self::__root::<TreeNodeRootIndex>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_root_index(this: *mut Self, __nd: *mut TreeNodeRootIndex) {
        TreeTreeDeleterRootIndex::call_root_index(
            &mut TreeTreeDeleterRootIndex::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeRootIndex>),
            __nd,
        );
    }
}

impl TreeI32String {
    #[inline]
    pub unsafe fn __emplace_unique_str(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut i32,
    ) -> pair<TreeIteratorI32String, bool> {
        __try_key_extraction(
            TreeEmplaceUniqueClosureI32String { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureI32String_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }
}

impl TreeEmplaceUniqueClosureI32String_2 {
    #[inline]
    pub unsafe fn call_str(
        this: *const Self,
        __args2: *mut *const i8,
        __args2_2: *mut i32,
    ) -> pair<TreeIteratorI32String, bool> {
        rt::scoped!(
            UniquePtrStringValueTypeTreeNodeI32,
            h = TreeI32String::__construct_node_move::<*const i8, *mut *const i8>((*this).this_, __args2, __args2_2)
        );
        let pair { first: __parent, second: __child } = TreeI32String::__find_equal_mut_10::<
            PairStringBasicStringConstI32,
            LazySynthThreeWayComparatorPair<MapValueCompareI8CharTraitsI32Void, PairStringBasicStringConstI32>,
        >(
            (*this).this_,
            __tree_node::<ValueTypeI32String, PairStringBasicStringConstI32>::__get_value(
                UniquePtrStringValueTypeTreeNodeI32::arrow(&raw const h),
            ),
        );
        let mut r = __static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<ValueTypeI32String, PairStringBasicStringConstI32>,
        >(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            TreeI32String::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<
                    __tree_node<ValueTypeI32String, PairStringBasicStringConstI32>,
                    __tree_node_base,
                >(UniquePtrStringValueTypeTreeNodeI32::get(&raw const h)),
            );
            r = UniquePtrStringValueTypeTreeNodeI32::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorI32String::with_p(r), inserted)
    }
}
