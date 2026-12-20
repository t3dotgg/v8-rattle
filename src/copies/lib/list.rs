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
use crate::lib::list::{
    ListBFEntry, ListControlEquivalenceBracket, ListImpBFEntry, ListImpBytecodeLabel, ListImpControlEquivalenceBracket,
    ListImpEntryBuilder, ListImpLookaround, ListImpU32, ListLookaround, ListU32, __list_const_iterator,
    __list_iterator, __list_node, __list_node_base, ne_list_const_iterator,
};
use crate::lib::memory::{
    AllocationGuardBytecodeLabel, AllocationGuardControlEquivalenceBracket, AllocationGuardEntryBuilder,
    AllocationGuardLookaround, AllocationGuardU32ListNodeZoneAllocator, AllocatorTraitsBytecodeLabel,
    AllocatorTraitsControlEquivalenceBracket, AllocatorTraitsEntryBuilder, AllocatorTraitsLookaround,
    AllocatorTraitsU32ListNode, __construct_at_ptr_ptr, __destroy_at, allocator,
};
use crate::lib::vector::VectorEntryValue;
use crate::src::compiler::control_equivalence::ControlEquivalenceBracket;
use crate::src::copies::lib::memory::{__construct_at_lookaround, __construct_at_u32___list_node_base_ptr_ref};
use crate::src::interpreter::bytecode_label::BytecodeLabel;
use crate::src::regexp::experimental::experimental_compiler::BFEntry;
use crate::src::regexp::regexp_ast::Lookaround;
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilderEntryBuilder;
use crate::src::zone::zone_allocator::ZoneAllocator;

impl __list_node<u32> {
    #[inline]
    pub unsafe fn new_u32(__prev: *mut __list_node_base<u32>, __next: *mut __list_node_base<u32>) -> Self {
        Self { base: __list_node_base::<u32>::new(__prev, __next), __value: 0 }
    }
}

impl __list_node<*mut Lookaround> {
    #[inline]
    pub unsafe fn new_lookaround(
        __prev: *mut __list_node_base<*mut Lookaround>,
        __next: *mut __list_node_base<*mut Lookaround>,
    ) -> Self {
        Self {
            base: __list_node_base::<*mut Lookaround>::new(__prev, __next),
            __value: std::ptr::null_mut::<Lookaround>(),
        }
    }
}

impl ListImpU32 {
    #[inline]
    pub unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<u32>,
        __next: *mut __list_node_base<u32>,
        __args: *mut u32,
    ) -> *mut __list_node<u32> {
        rt::local!(guard = AllocationGuardU32ListNodeZoneAllocator::construct((*this).__node_alloc, 1));
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_u32___list_node_base_ptr_ref(
            AllocationGuardU32ListNodeZoneAllocator::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        AllocatorTraitsU32ListNode::construct_ref_3::<*mut ZoneAllocator<__list_node<u32>>, u32>(
            &raw mut (*this).__node_alloc,
            __list_node::<u32>::__get_value(AllocationGuardU32ListNodeZoneAllocator::__get(guard)),
            *__args,
        );
        AllocationGuardU32ListNodeZoneAllocator::__release_ptr(guard)
    }
}

impl ListImpControlEquivalenceBracket {
    #[inline]
    pub unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<ControlEquivalenceBracket>,
        __next: *mut __list_node_base<ControlEquivalenceBracket>,
        __args: *const ControlEquivalenceBracket,
    ) -> *mut __list_node<ControlEquivalenceBracket> {
        rt::local!(guard = AllocationGuardControlEquivalenceBracket::construct((*this).__node_alloc, 1));
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ptr_ptr::<
            __list_node<ControlEquivalenceBracket>,
            *mut __list_node_base<ControlEquivalenceBracket>,
            *mut __list_node_base<ControlEquivalenceBracket>,
        >(AllocationGuardControlEquivalenceBracket::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        AllocatorTraitsControlEquivalenceBracket::construct_ref_6::<
            *mut ZoneAllocator<__list_node<ControlEquivalenceBracket>>,
            ControlEquivalenceBracket,
        >(
            &raw mut (*this).__node_alloc,
            __list_node::<ControlEquivalenceBracket>::__get_value(AllocationGuardControlEquivalenceBracket::__get(
                guard,
            )),
            __args,
        );
        AllocationGuardControlEquivalenceBracket::__release_ptr(guard)
    }
}

impl ListImpBytecodeLabel {
    #[inline]
    pub unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<BytecodeLabel>,
        __next: *mut __list_node_base<BytecodeLabel>,
        __args: *mut BytecodeLabel,
    ) -> *mut __list_node<BytecodeLabel> {
        rt::local!(guard = AllocationGuardBytecodeLabel::construct((*this).__node_alloc, 1));
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ptr_ptr::<
            __list_node<BytecodeLabel>,
            *mut __list_node_base<BytecodeLabel>,
            *mut __list_node_base<BytecodeLabel>,
        >(AllocationGuardBytecodeLabel::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        AllocatorTraitsBytecodeLabel::construct_ref_3::<*mut ZoneAllocator<__list_node<BytecodeLabel>>, BytecodeLabel>(
            &raw mut (*this).__node_alloc,
            __list_node::<BytecodeLabel>::__get_value(AllocationGuardBytecodeLabel::__get(guard)),
            *__args,
        );
        AllocationGuardBytecodeLabel::__release_ptr(guard)
    }
}

impl ListImpLookaround {
    #[inline]
    pub unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<*mut Lookaround>,
        __next: *mut __list_node_base<*mut Lookaround>,
        __args: *const *mut Lookaround,
    ) -> *mut __list_node<*mut Lookaround> {
        rt::local!(guard = AllocationGuardLookaround::construct((*this).__node_alloc, 1));
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_lookaround(AllocationGuardLookaround::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        AllocatorTraitsLookaround::construct_ref_3::<*mut ZoneAllocator<__list_node<*mut Lookaround>>, *mut Lookaround>(
            &raw mut (*this).__node_alloc,
            __list_node::<*mut Lookaround>::__get_value(AllocationGuardLookaround::__get(guard)),
            *__args,
        );
        AllocationGuardLookaround::__release_ptr(guard)
    }
}

impl ListImpEntryBuilder {
    #[inline]
    pub unsafe fn __create_node_entry_builder(
        this: *mut Self,
        __prev: *mut __list_node_base<DebugSideTableBuilderEntryBuilder>,
        __next: *mut __list_node_base<DebugSideTableBuilderEntryBuilder>,
        __args: *const i32,
        __args_4: *mut i32,
        __args_5: *mut VectorEntryValue,
    ) -> *mut __list_node<DebugSideTableBuilderEntryBuilder> {
        rt::object!(
            guard = AllocationGuardEntryBuilder::construct_allocator(
                allocator::<__list_node<DebugSideTableBuilderEntryBuilder>> {
                    _empty: 0,
                    _of: std::marker::PhantomData
                },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ptr_ptr::<
            __list_node<DebugSideTableBuilderEntryBuilder>,
            *mut __list_node_base<DebugSideTableBuilderEntryBuilder>,
            *mut __list_node_base<DebugSideTableBuilderEntryBuilder>,
        >(AllocationGuardEntryBuilder::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        AllocatorTraitsEntryBuilder::construct_allocator_ref_14::<
            DebugSideTableBuilderEntryBuilder,
            i32,
            i32,
            *mut VectorEntryValue,
            *const i32,
            i32,
            VectorEntryValue,
        >(
            allocator::<__list_node<DebugSideTableBuilderEntryBuilder>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<DebugSideTableBuilderEntryBuilder>::__get_value(AllocationGuardEntryBuilder::__get(guard)),
            *__args,
            *__args_4,
            __args_5,
        );
        AllocationGuardEntryBuilder::__release_ptr(guard)
    }
}

impl ListImpBFEntry {
    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<BFEntry>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        __destroy_at::<__list_node<BFEntry>, (), (), 0>(__node);
    }
}

impl ListControlEquivalenceBracket {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size }

    /// Link in nodes [__f, __l] just prior to __p
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base<ControlEquivalenceBracket>,
        __f: *mut __list_node_base<ControlEquivalenceBracket>,
        __l: *mut __list_node_base<ControlEquivalenceBracket>,
    ) {
        (*(*__p).__prev).__next = __f;
        (*__f).__prev = (*__p).__prev;
        (*__p).__prev = __l;
        (*__l).__next = __p;
    }

    pub unsafe fn erase(
        this: *mut Self,
        __p: __list_const_iterator<ControlEquivalenceBracket>,
    ) -> __list_iterator<ControlEquivalenceBracket> {
        rt::check!(ne_list_const_iterator::<ControlEquivalenceBracket>(__p, __list_const_iterator::<ControlEquivalenceBracket>::from___list_iterator(Self::end(this))), __libcpp_verbose_abort(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr;
        let r = (*n).__next;
        ListImpControlEquivalenceBracket::__unlink_nodes(n, n);
        (*this).base.__size = (*this).base.__size.wrapping_sub(1);
        __list_iterator::new(r)
    }

    pub unsafe fn splice(this: *mut Self, __p: __list_const_iterator<ControlEquivalenceBracket>, __c: *mut Self) {
        rt::check!(this != __c, __libcpp_verbose_abort(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end.__next;
            let l = (*__c).base.__end.__prev;
            ListImpControlEquivalenceBracket::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr, f, l);
            (*this).base.__size = (*this).base.__size.wrapping_add((*__c).base.__size);
            (*__c).base.__size = 0;
        }
    }
}

impl ListU32 {
    pub unsafe fn push_back_u32(this: *mut Self, __x: *mut u32) {
        let node = ListImpU32::__create_node(
            this as *mut ListImpU32,
            /* prev = */ std::ptr::null_mut::<__list_node_base<u32>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<u32>>(),
            __x,
        );
        let nl = __list_node::<u32>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
    }
}

impl ListBFEntry {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:1394: libc++ Hardening assertion !empty() failed: list::pop_front() called with empty list\n"
                    .as_ptr()
            )
        );
        let n = (*this).base.__end.__next;
        ListImpBFEntry::__unlink_nodes(n, n);
        (*this).base.__size = (*this).base.__size.wrapping_sub(1);
        ListImpBFEntry::__delete_node(this as *mut ListImpBFEntry, __list_node_base::<BFEntry>::__as_node(n));
    }
}

impl ListLookaround {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:1394: libc++ Hardening assertion !empty() failed: list::pop_front() called with empty list\n"
                    .as_ptr()
            )
        );
        let n = (*this).base.__end.__next;
        ListImpLookaround::__unlink_nodes(n, n);
        (*this).base.__size = (*this).base.__size.wrapping_sub(1);
    }
}
