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

use crate::lib::map::LazySynthThreeWayComparatorBoolUsizePairPair;
use crate::lib::memory::{__static_fancy_pointer_cast, allocator, unique_ptr_2};
use crate::lib::tree::{
    TreeBoolUsizePair, TreeIteratorBool, TreeNodeBoolUsizePair, __tree_node_base, __tree_node_destructor,
};
use crate::lib::utility::pair;
use crate::src::builtins::copies::lib::utility::__try_key_extraction;

impl TreeBoolUsizePair {
    #[inline]
    pub unsafe fn __emplace_unique_usize_pair_value_type(
        this: *mut Self,
        __args: *mut pair<pair<usize, usize>, bool>,
    ) -> pair<TreeIteratorBool, bool> {
        __try_key_extraction(
            move |__key: *const pair<usize, usize>,
                  __args2: *mut pair<pair<usize, usize>, bool>|
                  -> pair<TreeIteratorBool, bool> {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_6::<pair<usize, usize>>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeBoolUsizePair>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeBoolUsizePair, __tree_node_destructor<allocator<TreeNodeBoolUsizePair>>>, h = Self::__construct_node_pair_move::<*mut pair<pair<usize, usize>, bool>>(this, __args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeBoolUsizePair, __tree_node_base>(<unique_ptr_2<
                            TreeNodeBoolUsizePair,
                            __tree_node_destructor<allocator<TreeNodeBoolUsizePair>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeBoolUsizePair, __tree_node_destructor<allocator<TreeNodeBoolUsizePair>>>>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorBool, bool>::with_u1(TreeIteratorBool::with_p(r), inserted)
            },
            move |__args2: *mut pair<pair<usize, usize>, bool>| -> pair<TreeIteratorBool, bool> {
                rt::scoped!(unique_ptr_2<TreeNodeBoolUsizePair, __tree_node_destructor<allocator<TreeNodeBoolUsizePair>>>, h = Self::__construct_node_pair_move::<*mut pair<pair<usize, usize>, bool>>(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    pair<pair<usize, usize>, bool>,
                    LazySynthThreeWayComparatorBoolUsizePairPair,
                    (),
                >(
                    this,
                    TreeNodeBoolUsizePair::__get_value(<unique_ptr_2<
                        TreeNodeBoolUsizePair,
                        __tree_node_destructor<allocator<TreeNodeBoolUsizePair>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeBoolUsizePair>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeBoolUsizePair, __tree_node_base>(<unique_ptr_2<
                            TreeNodeBoolUsizePair,
                            __tree_node_destructor<allocator<TreeNodeBoolUsizePair>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeBoolUsizePair, __tree_node_destructor<allocator<TreeNodeBoolUsizePair>>>>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorBool, bool>::with_u1(TreeIteratorBool::with_p(r), inserted)
            },
            __args,
        )
    }
}
