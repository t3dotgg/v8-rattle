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

use std::marker::PhantomData;
use crate::lib::list::{__list_imp, __list_node, __list_node_base, list};
use crate::lib::memory::{
    AllocationGuardBlock, __construct_at_with_2_args_4, __destroy_at_list_node, allocator, allocator_traits,
};
use crate::lib::optional::{OptionalMoveBaseTypePtr, optional};
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::types::Type;
use crate::src::torque::utils::Stack;
use rt::{Place as _, Ptr, Text as _};

impl __list_imp<Block, allocator<Block>> {
    #[inline]
    pub unsafe fn __create_node_usize(
        &self,
        __prev: Ptr<__list_node_base<Block>>,
        __next: Ptr<__list_node_base<Block>>,
        __args: Ptr<Ptr<ControlFlowGraph>>,
        __args_2: Ptr<usize>,
        __args_3: Ptr<optional<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>>,
        __args_4: Ptr<bool>,
    ) -> Ptr<__list_node<Block>> {
        rt::local!(guard, AllocationGuardBlock);
        guard.construct_block(allocator::<__list_node<Block>> { _empty: 0, _of: PhantomData }, 1);
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_with_2_args_4::<__list_node<Block>, _, _, _, _>(guard.__get(), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<Block>>>::construct_0::<
            Block,
            usize,
            optional<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>,
            Ptr<bool>,
            ControlFlowGraph,
            usize,
            optional<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>,
            bool,
            ControlFlowGraph,
        >(
            allocator::<__list_node<Block>> { _empty: 0, _of: PhantomData },
            guard.__get().__get_value(),
            *__args,
            *__args_2,
            __args_3,
            __args_4,
        );
        guard.__release_ptr()
    }

    #[inline]
    pub unsafe fn __delete_node_block(&self, __node: Ptr<__list_node<Block>>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<allocator<__list_node<Block>>>::destroy::<Block, allocator<__list_node<Block>>, ()>(
            allocator::<__list_node<Block>> { _empty: 0, _of: PhantomData },
            __node.__get_value(),
        );
        __destroy_at_list_node(__node);
        allocator_traits::deallocate_2(self.__end.p().cast(), __node, 1);
    }

    pub unsafe fn destroy_block(&self) { self.clear_block(); }

    pub unsafe fn clear_block(&self) {
        if !self.empty() {
            let mut f = self.__end.__next;
            let l: Ptr<__list_node_base<Block>> = self.__end_as_link();
            Self::__unlink_nodes(f, l.__prev);
            self.m().__size = 0;
            while f != l {
                let np: Ptr<__list_node<Block>> = f.__as_node();
                f = f.__next;
                self.__delete_node_block(np);
            }
        }
    }
}

impl rt::Destroy for __list_imp<Block, allocator<Block>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __list_imp<Block, allocator<Block>>) {
        __list_imp::<Block, allocator<Block>>::destroy_block(&*this)
    }
}

impl list<Block, allocator<Block>> {
    #[inline]
    pub unsafe fn destroy_block(&self) { __list_imp::<Block, allocator<Block>>::destroy_block(self); }

    #[inline]
    pub unsafe fn clear_block(&self) { __list_imp::<Block, allocator<Block>>::clear_block(self); }

    pub unsafe fn emplace_back_usize(
        &self,
        __args: Ptr<Ptr<ControlFlowGraph>>,
        __args_2: Ptr<usize>,
        __args_3: Ptr<optional<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>>,
        __args_4: Ptr<bool>,
    ) -> Ptr<Block> {
        let node: Ptr<__list_node<Block>> = self.__create_node_usize(
            /* prev = */ Ptr::null(),
            /* next = */ Ptr::null(),
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
        let nl: Ptr<__list_node_base<Block>> = node.__as_link();
        self.__link_nodes_at_back(nl, nl);
        self.m().__size = self.__size.wrapping_add(1);
        node.__get_value()
    }
}

impl rt::Destroy for list<Block, allocator<Block>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<Block, allocator<Block>>) {
        list::<Block, allocator<Block>>::destroy_block(&*this)
    }
}
