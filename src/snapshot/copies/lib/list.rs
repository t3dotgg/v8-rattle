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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__memory::allocation_guard::__allocation_guard_31cd;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits_ac24;
use crate::lib::list::{__list_imp_RootIndex_allocator_RootIndex, __list_node, __list_node_base, list_RootIndex};
use crate::src::roots::roots::RootIndex;
use crate::src::snapshot::copies::lib::__memory::construct_at::__construct_at_4b85;

impl __list_node<RootIndex> {
    #[inline]
    pub unsafe fn new___list_node_base_RootIndex_void_ptr_ptr(
        __prev: *mut __list_node_base<RootIndex>,
        __next: *mut __list_node_base<RootIndex>,
    ) -> Self {
        Self { base: __list_node_base::<RootIndex>::new(__prev, __next), __value_: 0 }
    }
}

impl __list_imp_RootIndex_allocator_RootIndex {
    #[inline]
    pub unsafe fn __create_node_RootIndex_ref(
        this: *mut Self,
        __prev: *mut __list_node_base<RootIndex>,
        __next: *mut __list_node_base<RootIndex>,
        __args: *const RootIndex,
    ) -> *mut __list_node<RootIndex> {
        rt::local!(guard, __allocation_guard_31cd);
        __allocation_guard_31cd::__Cr_ctor_T_usize_52_5bc55(
            guard,
            allocator::<__list_node<RootIndex>> { _empty: 0, _of: std::marker::PhantomData },
            1,
        );
        let _guard = rt::guard(guard);
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_4b85(__allocation_guard_31cd::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits_ac24::__Cr_construct_T_T_T_361_17111::<allocator<__list_node<RootIndex>>, RootIndex>(
            allocator::<__list_node<RootIndex>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<RootIndex>::__get_value(__allocation_guard_31cd::__get(guard)),
            *__args,
        );
        __allocation_guard_31cd::__release_ptr(guard)
    }
}

impl list_RootIndex {
    #[inline]
    pub unsafe fn front_const(this: *const Self) -> *const RootIndex {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"list:832: libc++ Hardening assertion !empty() failed: list::front called on empty list\n".as_ptr()
            )
        );
        __list_node::<RootIndex>::__get_value(__list_node_base::<RootIndex>::__as_node((*this).base.__end_.__next_))
    }

    pub unsafe fn push_back_RootIndex_ref(this: *mut Self, __x: *const RootIndex) {
        let node = __list_imp_RootIndex_allocator_RootIndex::__create_node_RootIndex_ref(
            this as *mut __list_imp_RootIndex_allocator_RootIndex,
            /* prev = */ std::ptr::null_mut::<__list_node_base<RootIndex>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<RootIndex>>(),
            __x,
        );
        let nl = __list_node::<RootIndex>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size_ = (*this).base.__size_.wrapping_add(1);
    }
}
