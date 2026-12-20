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

use crate::imports::__libcpp_verbose_abort;
use crate::lib::list::{ListImpRootIndex, ListRootIndex, __list_node, __list_node_base};
use crate::lib::memory::{AllocationGuardRootIndex, AllocatorTraitsRootIndex, allocator};
use crate::src::roots::roots::RootIndex;
use crate::src::snapshot::copies::lib::memory::__construct_at_root_index;

impl __list_node<RootIndex> {
    #[inline]
    pub unsafe fn new_root_index(
        __prev: *mut __list_node_base<RootIndex>,
        __next: *mut __list_node_base<RootIndex>,
    ) -> Self {
        Self { base: __list_node_base::<RootIndex>::new(__prev, __next), __value: RootIndex::UndefinedValue }
    }
}

impl ListImpRootIndex {
    #[inline]
    pub unsafe fn __create_node_root_index(
        this: *mut Self,
        __prev: *mut __list_node_base<RootIndex>,
        __next: *mut __list_node_base<RootIndex>,
        __args: *const RootIndex,
    ) -> *mut __list_node<RootIndex> {
        rt::object!(
            guard = AllocationGuardRootIndex::construct_allocator(
                allocator::<__list_node<RootIndex>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_root_index(AllocationGuardRootIndex::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        AllocatorTraitsRootIndex::construct_ref_3::<allocator<__list_node<RootIndex>>, RootIndex>(
            allocator::<__list_node<RootIndex>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<RootIndex>::__get_value(AllocationGuardRootIndex::__get(guard)),
            *__args,
        );
        AllocationGuardRootIndex::__release_ptr(guard)
    }
}

impl ListRootIndex {
    #[inline]
    pub unsafe fn front_const(this: *const Self) -> *const RootIndex {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:832: libc++ Hardening assertion !empty() failed: list::front called on empty list\n".as_ptr()
            )
        );
        __list_node::<RootIndex>::__get_value(__list_node_base::<RootIndex>::__as_node((*this).base.__end.__next))
    }

    pub unsafe fn push_back_root_index(this: *mut Self, __x: *const RootIndex) {
        let node = ListImpRootIndex::__create_node_root_index(
            this as *mut ListImpRootIndex,
            /* prev = */ std::ptr::null_mut::<__list_node_base<RootIndex>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<RootIndex>>(),
            __x,
        );
        let nl = __list_node::<RootIndex>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
    }
}
