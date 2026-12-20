// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/list

use crate::lib::list::{__list_imp, __list_node, __list_node_base, list};
use crate::lib::memory::{AllocationGuardBlock, __construct_at_ptr_ptr_4, __destroy_at, allocator, allocator_traits};
use crate::lib::optional::{OptionalMoveBaseTypePtr, optional_2};
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::types::Type;
use crate::src::torque::utils::Stack;

impl __list_imp<Block, allocator<Block>> {
    #[inline]
    pub unsafe fn __create_node_bool(
        this: *mut Self,
        __prev: *mut __list_node_base<Block>,
        __next: *mut __list_node_base<Block>,
        __args: *mut *mut ControlFlowGraph,
        __args_2: *mut usize,
        __args_3: *mut optional_2<Stack<*const Type>, OptionalMoveBaseTypePtr>,
        __args_4: *mut bool,
    ) -> *mut __list_node<Block> {
        rt::local!(guard, AllocationGuardBlock);
        AllocationGuardBlock::construct_block(
            guard,
            allocator::<__list_node<Block>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ptr_ptr_4::<
            __list_node<Block>,
            *mut __list_node_base<Block>,
            *mut __list_node_base<Block>,
            *mut *mut __list_node_base<Block>,
            *mut *mut __list_node_base<Block>,
        >(AllocationGuardBlock::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<Block>>>::construct_0_allocator_move::<
            Block,
            ControlFlowGraph,
            usize,
            optional_2<Stack<*const Type>, OptionalMoveBaseTypePtr>,
            *mut bool,
            ControlFlowGraph,
            usize,
            optional_2<Stack<*const Type>, OptionalMoveBaseTypePtr>,
            *mut bool,
        >(
            allocator::<__list_node<Block>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<Block>::__get_value(AllocationGuardBlock::__get(guard)),
            *__args,
            *__args_2,
            __args_3,
            __args_4,
        );
        AllocationGuardBlock::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node_block(this: *mut Self, __node: *mut __list_node<Block>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<allocator<__list_node<Block>>>::destroy::<Block, (), (), 0>(
            allocator::<__list_node<Block>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<Block>::__get_value(__node),
        );
        __destroy_at::<__list_node<Block>, (), (), 0>(__node);
        allocator_traits::<allocator<__list_node<Block>>>::deallocate_allocator(
            &raw mut (*this).__end as *mut allocator<__list_node<Block>>,
            __node,
            1,
        );
    }

    pub unsafe fn destroy_block(this: *mut Self) { Self::clear_block(this); }

    pub unsafe fn clear_block(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end.__next;
            let l: *mut __list_node_base<Block> = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev);
            (*this).__size = 0;
            while f != l {
                let np: *mut __list_node<Block> = __list_node_base::<Block>::__as_node(f);
                f = (*f).__next;
                Self::__delete_node_block(this, np);
            }
        }
    }
}

impl rt::Destroy for __list_imp<Block, allocator<Block>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __list_imp<Block, allocator<Block>>) {
        __list_imp::<Block, allocator<Block>>::destroy_block(this)
    }
}

impl list<Block, allocator<Block>> {
    #[inline]
    pub unsafe fn destroy_block(this: *mut Self) {
        __list_imp::<Block, allocator<Block>>::destroy_block(this as *mut __list_imp<Block, allocator<Block>>);
    }

    #[inline]
    pub unsafe fn clear_block(this: *mut Self) {
        __list_imp::<Block, allocator<Block>>::clear_block(this as *mut __list_imp<Block, allocator<Block>>);
    }

    pub unsafe fn emplace_back_control_flow_graph(
        this: *mut Self,
        __args: *mut *mut ControlFlowGraph,
        __args_2: *mut usize,
        __args_3: *mut optional_2<Stack<*const Type>, OptionalMoveBaseTypePtr>,
        __args_4: *mut bool,
    ) -> *mut Block {
        let node: *mut __list_node<Block> = __list_imp::<Block, allocator<Block>>::__create_node_bool(
            this as *mut __list_imp<Block, allocator<Block>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<Block>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<Block>>(),
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
        let nl: *mut __list_node_base<Block> = __list_node::<Block>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
        __list_node::<Block>::__get_value(node)
    }
}

impl rt::Destroy for list<Block, allocator<Block>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<Block, allocator<Block>>) { list::<Block, allocator<Block>>::destroy_block(this) }
}
