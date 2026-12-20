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

use crate::include::v8_context::Context;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::map::LazySynthThreeWayComparatorU16;
use crate::lib::memory::{__static_fancy_pointer_cast, allocator, allocator_traits};
use crate::lib::tree::{
    TreeConstIteratorI32ValueTypeContext, TreeContextGlobalVector, TreeIteratorContextGlobalVector, TreeModuleU16,
    TreeNodeContext, __tree_end_node, __tree_node, __tree_node_base,
};
use crate::lib::type_traits::__as_transparent;
use crate::lib::utility::{PairU16VectorConst, pair};
use crate::lib::vector::{VectorContextGlobalAllocator, VectorU16Allocator};
use crate::opaque::ValueTypeModuleU16;

impl TreeModuleU16 {
    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_mut_u16(
        this: *mut Self,
        __v: *const VectorU16Allocator,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd = Self::__root::<__tree_node<ValueTypeModuleU16, PairU16VectorConst>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent::<VectorU16Allocator, Global<Module>>(*Self::value_comp(this));
        let comp = LazySynthThreeWayComparatorU16::new(&raw const transparent);
        loop {
            let comp_res = LazySynthThreeWayComparatorU16::call_u16(
                &raw const comp,
                __v,
                __tree_node::<ValueTypeModuleU16, PairU16VectorConst>::__get_value(nd),
            );
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeModuleU16, PairU16VectorConst>,
                            __tree_end_node,
                        >(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeModuleU16, PairU16VectorConst>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeModuleU16, PairU16VectorConst>,
                            __tree_end_node,
                        >(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeModuleU16, PairU16VectorConst>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<ValueTypeModuleU16, PairU16VectorConst>, __tree_end_node>(
                        nd,
                    ),
                    node_ptr,
                );
            }
        }
    }
}

impl TreeContextGlobalVector {
    pub unsafe fn erase_i32(
        this: *mut Self,
        __p: TreeConstIteratorI32ValueTypeContext,
    ) -> TreeIteratorContextGlobalVector {
        let np = TreeConstIteratorI32ValueTypeContext::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer::<TreeNodeContext>(this, np);
        let na = Self::__node_alloc::<allocator<TreeNodeContext>>(this);
        allocator_traits::<allocator<TreeNodeContext>>::destroy_pair::<i32, Global<Context>>(
            *na,
            TreeConstIteratorI32ValueTypeContext::deref::<pair<i32, VectorContextGlobalAllocator>>(&raw const __p)
                as *mut pair<i32, VectorContextGlobalAllocator>,
        );
        allocator_traits::<allocator<TreeNodeContext>>::deallocate::<TreeNodeContext>(na, np, 1);
        r
    }
}
