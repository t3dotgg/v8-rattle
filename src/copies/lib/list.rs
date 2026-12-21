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
use crate::imports::__libcpp_verbose_abort;
use crate::lib::list::{
    ListBFEntry, ListControlEquivalenceBracket, ListImpBFEntry, ListImpControlEquivalenceBracket, ListImpLookaround,
    ListImpU32, ListLookaround, ListU32, __list_const_iterator, __list_imp, __list_iterator, __list_node,
    __list_node_base, ne_list_const_iterator,
};
use crate::lib::memory::{
    AllocationGuardControlEquivalenceBracket, AllocationGuardEntryBuilder, AllocationGuardLookaround,
    AllocationGuardU32ListNode, __construct_at_with_2_args_2, __destroy_at_list_node, allocator, allocator_traits,
};
use crate::lib::vector::vector;
use crate::src::compiler::control_equivalence::ControlEquivalenceBracket;
use crate::src::copies::lib::memory::{__construct_at_lookaround, __construct_at_u32_list_node_base};
use crate::src::regexp::experimental::experimental_compiler::BFEntry;
use crate::src::regexp::regexp_ast::Lookaround;
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilderEntryBuilder;
use crate::src::wasm::wasm_debug::EntryValue;
use crate::src::zone::zone_allocator::ZoneAllocator;
use rt::{Place as _, Ptr, Text as _};

impl __list_node<u32> {
    #[inline]
    pub unsafe fn new_u32(__prev: Ptr<__list_node_base<u32>>, __next: Ptr<__list_node_base<u32>>) -> Self {
        Self { base: __list_node_base::new(__prev, __next), __value: 0 }
    }
}

impl __list_node<Ptr<Lookaround>> {
    #[inline]
    pub unsafe fn new_lookaround(
        __prev: Ptr<__list_node_base<Ptr<Lookaround>>>,
        __next: Ptr<__list_node_base<Ptr<Lookaround>>>,
    ) -> Self {
        Self { base: __list_node_base::new(__prev, __next), __value: Ptr::null() }
    }
}

impl ListImpU32 {
    #[inline]
    pub unsafe fn __create_node_u32(
        &self,
        __prev: Ptr<__list_node_base<u32>>,
        __next: Ptr<__list_node_base<u32>>,
        __args: Ptr<u32>,
    ) -> Ptr<__list_node<u32>> {
        rt::local!(guard = AllocationGuardU32ListNode::construct_2(self.__node_alloc, 1));
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_u32_list_node_base(guard.__get(), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<ZoneAllocator<__list_node<u32>>>::construct_with_arg::<_, u32, _, _, 0, 0, false>(
            self.__node_alloc.p(),
            guard.__get().__get_value(),
            *__args,
        );
        guard.__release_ptr()
    }
}

impl ListImpControlEquivalenceBracket {
    #[inline]
    pub unsafe fn __create_node_control_equivalence_bracket(
        &self,
        __prev: Ptr<__list_node_base<ControlEquivalenceBracket>>,
        __next: Ptr<__list_node_base<ControlEquivalenceBracket>>,
        __args: Ptr<ControlEquivalenceBracket>,
    ) -> Ptr<__list_node<ControlEquivalenceBracket>> {
        rt::local!(guard = AllocationGuardControlEquivalenceBracket::construct_2(self.__node_alloc, 1));
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_with_2_args_2(guard.__get(), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<ZoneAllocator<__list_node<ControlEquivalenceBracket>>>::construct_with_arg::<
            _,
            Ptr<ControlEquivalenceBracket>,
            _,
            _,
            0,
            0,
            false,
        >(self.__node_alloc.p(), guard.__get().__get_value(), __args);
        guard.__release_ptr()
    }
}

impl ListImpLookaround {
    #[inline]
    pub unsafe fn __create_node_lookaround(
        &self,
        __prev: Ptr<__list_node_base<Ptr<Lookaround>>>,
        __next: Ptr<__list_node_base<Ptr<Lookaround>>>,
        __args: Ptr<Ptr<Lookaround>>,
    ) -> Ptr<__list_node<Ptr<Lookaround>>> {
        rt::local!(guard = AllocationGuardLookaround::construct_2(self.__node_alloc, 1));
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_lookaround(guard.__get(), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<ZoneAllocator<__list_node<Ptr<Lookaround>>>>::construct_with_arg::<
            _,
            Ptr<Ptr<Lookaround>>,
            _,
            _,
            0,
            0,
            false,
        >(self.__node_alloc.p(), guard.__get().__get_value(), *__args);
        guard.__release_ptr()
    }
}

impl __list_imp<DebugSideTableBuilderEntryBuilder, allocator<DebugSideTableBuilderEntryBuilder>> {
    #[inline]
    pub unsafe fn __create_node_i32(
        &self,
        __prev: Ptr<__list_node_base<DebugSideTableBuilderEntryBuilder>>,
        __next: Ptr<__list_node_base<DebugSideTableBuilderEntryBuilder>>,
        __args: Ptr<i32>,
        __args_2: Ptr<i32>,
        __args_3: Ptr<vector<EntryValue, allocator<EntryValue>>>,
    ) -> Ptr<__list_node<DebugSideTableBuilderEntryBuilder>> {
        rt::object!(
            guard = AllocationGuardEntryBuilder::construct(
                allocator::<__list_node<DebugSideTableBuilderEntryBuilder>> { _empty: 0, _of: PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_with_2_args_2(guard.__get(), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<DebugSideTableBuilderEntryBuilder>>>::construct_with_3_args_allocator_ref_2::<DebugSideTableBuilderEntryBuilder, Ptr<i32>, i32, vector<EntryValue, allocator<EntryValue>>, i32, i32, Ptr<vector<EntryValue, allocator<EntryValue>>>>(allocator::<__list_node<DebugSideTableBuilderEntryBuilder>> { _empty: 0, _of: PhantomData }, guard.__get().__get_value(), *__args, *__args_2, __args_3);
        guard.__release_ptr()
    }
}

impl ListImpBFEntry {
    #[inline]
    pub unsafe fn __delete_node(&self, __node: Ptr<__list_node<BFEntry>>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        __destroy_at_list_node(__node);
    }
}

impl ListControlEquivalenceBracket {
    #[inline]
    pub unsafe fn size(&self) -> usize { self.__size }

    /// Link in nodes [__f, __l] just prior to __p
    #[inline]
    pub unsafe fn __link_nodes(
        __p: Ptr<__list_node_base<ControlEquivalenceBracket>>,
        __f: Ptr<__list_node_base<ControlEquivalenceBracket>>,
        __l: Ptr<__list_node_base<ControlEquivalenceBracket>>,
    ) {
        __p.__prev.m().__next = __f;
        __f.m().__prev = __p.__prev;
        __p.m().__prev = __l;
        __l.m().__next = __p;
    }

    pub unsafe fn push_back_control_equivalence_bracket(&self, __x: Ptr<ControlEquivalenceBracket>) {
        let node = ListImpControlEquivalenceBracket::__create_node_control_equivalence_bracket(
            self,
            /* prev = */ Ptr::null(),
            /* next = */ Ptr::null(),
            __x,
        );
        let nl = node.__as_link();
        self.__link_nodes_at_back(nl, nl);
        self.m().__size = self.__size.wrapping_add(1);
    }

    pub unsafe fn erase(
        &self,
        __p: __list_const_iterator<ControlEquivalenceBracket>,
    ) -> __list_iterator<ControlEquivalenceBracket> {
        rt::check!(ne_list_const_iterator(__p, __list_const_iterator::from___list_iterator(self.end())), __libcpp_verbose_abort(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr() as *mut i8));
        let n = __p.__ptr;
        let r = n.__next;
        ListImpControlEquivalenceBracket::__unlink_nodes(n, n);
        self.m().__size = self.__size.wrapping_sub(1);
        __list_iterator::new(r)
    }

    pub unsafe fn splice(&self, __p: __list_const_iterator<ControlEquivalenceBracket>, __c: Ptr<Self>) {
        rt::check!(self.p() != __c, __libcpp_verbose_abort(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr() as *mut i8));
        if !__c.empty() {
            let f = __c.__end.__next;
            let l = __c.__end.__prev;
            ListImpControlEquivalenceBracket::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr, f, l);
            self.m().__size = self.__size.wrapping_add(__c.__size);
            __c.m().__size = 0;
        }
    }
}

impl ListU32 {
    pub unsafe fn push_back_u32(&self, __x: Ptr<u32>) {
        let node =
            ListImpU32::__create_node_u32(self, /* prev = */ Ptr::null(), /* next = */ Ptr::null(), __x);
        let nl = node.__as_link();
        self.__link_nodes_at_back(nl, nl);
        self.m().__size = self.__size.wrapping_add(1);
    }
}

impl ListBFEntry {
    pub unsafe fn pop_front(&self) {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:1394: libc++ Hardening assertion !empty() failed: list::pop_front() called with empty list\n"
                    .as_ptr() as *mut i8
            )
        );
        let n = self.__end.__next;
        ListImpBFEntry::__unlink_nodes(n, n);
        self.m().__size = self.__size.wrapping_sub(1);
        ListImpBFEntry::__delete_node(self, n.__as_node());
    }
}

impl ListLookaround {
    pub unsafe fn pop_front(&self) {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:1394: libc++ Hardening assertion !empty() failed: list::pop_front() called with empty list\n"
                    .as_ptr() as *mut i8
            )
        );
        let n = self.__end.__next;
        ListImpLookaround::__unlink_nodes(n, n);
        self.m().__size = self.__size.wrapping_sub(1);
    }
}
