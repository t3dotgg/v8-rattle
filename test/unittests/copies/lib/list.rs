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
use crate::include::v8_internal::StrongRootAllocator;
use crate::lib::list::{
    ListBasicBlockProfilerData, ListCopyableAny, ListElementOfImplCorpusTypeAllocator,
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType, ListElementOfImplCorpusTypeTupleAllocatorU8,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListI32Allocator, ListI32RecyclingZoneAllocator,
    ListI8TupleAllocator, ListI8VariantTupleAllocator, ListImpElementOfImplCorpusTypeAllocator, ListImpI32Allocator,
    ListImpI32RecyclingZoneAllocator, ListImpJumpTablePatcher, ListImpJumpTableRunner, ListImpTask,
    ListImpThreadWithNewIsolate, ListImpVariant, ListImpZoneIntAllocator, ListJumpTablePatcher, ListJumpTableRunner,
    ListNodeBaseTask, ListNodeTask, ListString, ListTask, ListThreadWithNewIsolate, ListU8TupleAllocator,
    ListU8TupleListTupleAllocator, ListVariant, ListZoneIntAllocator, __list_const_iterator, __list_imp,
    __list_iterator, __list_node, __list_node_base, list, ne_list_const_iterator,
};
use crate::lib::memory::{
    AllocationGuardElementOfImplCorpusTypeListNodeAllocator, AllocationGuardI32ListNodeAllocator,
    AllocationGuardI32ListNodeRecyclingZoneAllocator, AllocationGuardI32ListNodeZoneAllocator,
    AllocationGuardJumpTablePatcher, AllocationGuardJumpTableRunner, AllocationGuardTask,
    AllocationGuardUsizeListNodeStrongRootAllocator, AllocatorTraitsElementOfImplCorpusTypeListNode,
    AllocatorTraitsI32ListNodeI32ListNodeAllocator, AllocatorTraitsI32ListNodeI32ListNodeRecyclingZoneAllocator,
    AllocatorTraitsI32ListNodeI32ListNodeZoneAllocator, AllocatorTraitsJumpTablePatcher,
    AllocatorTraitsJumpTableRunner, AllocatorTraitsThreadWithNewIsolate,
    AllocatorTraitsTupleVariantTupleListTupleVariantListNode, AllocatorTraitsUsizeListNode,
    AllocatorTraitsVariantTupleListTupleVariantTupleListNode, UniquePtrBasicBlockProfilerData, UniquePtrTask,
    __construct_at_list_node_base_ptr_ref, __construct_at_ptr_ptr, __destroy_at, allocator, allocator_traits,
    pointer_traits,
};
use crate::lib::tuple::TupleBoolElementOfImplCorpusType;
use crate::lib::utility::pair;
use crate::lib::variant::VariantTupleListTupleVariantTupleListTuple;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::time::TimeTicks;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::StrongRootAllocatorUsize;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};
use crate::test_::unittests::copies::lib::memory::__construct_at_i32___list_node_ptr;
use crate::test_::unittests::wasm::jump_table_assembler_unittest::{JumpTablePatcher, JumpTableRunner};
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::ThreadWithNewIsolate;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;

impl __list_node<i32> {
    #[inline]
    pub unsafe fn new_i32(__prev: *mut __list_node_base<i32>, __next: *mut __list_node_base<i32>) -> Self {
        Self { base: __list_node_base::<i32>::new(__prev, __next), __value: 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListImpTuple {
    pub __end: __list_node_base<VariantTupleListTupleVariantTupleListTuple>,
    pub __size: usize,
}

impl ListImpTuple {
    #[inline]
    pub unsafe fn __end_as_link(
        this: *const Self,
    ) -> *mut __list_node_base<VariantTupleListTupleVariantTupleListTuple> {
        pointer_traits::<*mut __list_node_base<VariantTupleListTupleVariantTupleListTuple>>::pointer_to(
            &raw const (*this).__end as *mut __list_node_base<VariantTupleListTupleVariantTupleListTuple>,
        )
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__size == 0 }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator<VariantTupleListTupleVariantTupleListTuple> {
        __list_iterator::<VariantTupleListTupleVariantTupleListTuple>::new((*this).__end.__next)
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator<VariantTupleListTupleVariantTupleListTuple> {
        __list_const_iterator::<VariantTupleListTupleVariantTupleListTuple>::new((*this).__end.__next)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator<VariantTupleListTupleVariantTupleListTuple> {
        __list_iterator::<VariantTupleListTupleVariantTupleListTuple>::new(Self::__end_as_link(this))
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator<VariantTupleListTupleVariantTupleListTuple> {
        __list_const_iterator::<VariantTupleListTupleVariantTupleListTuple>::new(Self::__end_as_link(this))
    }

    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<VariantTupleListTupleVariantTupleListTuple>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        AllocatorTraitsTupleVariantTupleListTupleVariantListNode::destroy::<
            VariantTupleListTupleVariantTupleListTuple,
            (),
            (),
            0,
        >(
            allocator::<__list_node<VariantTupleListTupleVariantTupleListTuple>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            __list_node::<VariantTupleListTupleVariantTupleListTuple>::__get_value(__node),
        );
        __destroy_at::<__list_node<VariantTupleListTupleVariantTupleListTuple>, (), (), 0>(__node);
        AllocatorTraitsTupleVariantTupleListTupleVariantListNode::deallocate::<
            __list_node<VariantTupleListTupleVariantTupleListTuple>,
        >(
            &raw mut (*this).__end as *mut allocator<__list_node<VariantTupleListTupleVariantTupleListTuple>>, __node, 1
        );
    }

    /// Unlink nodes [__f, __l]
    #[inline]
    pub unsafe fn __unlink_nodes(
        __f: *mut __list_node_base<VariantTupleListTupleVariantTupleListTuple>,
        __l: *mut __list_node_base<VariantTupleListTupleVariantTupleListTuple>,
    ) {
        (*(*__f).__prev).__next = (*__l).__next;
        (*(*__l).__next).__prev = (*__f).__prev;
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __list_node_base::<VariantTupleListTupleVariantTupleListTuple>::construct(&raw mut (*this).__end);
        (*this).__size = 0;
    }

    #[inline]
    pub unsafe fn construct_from_tuple(
        this: *mut Self,
        __a: allocator<__list_node<VariantTupleListTupleVariantTupleListTuple>>,
    ) {
        __list_node_base::<VariantTupleListTupleVariantTupleListTuple>::construct(&raw mut (*this).__end);
        (*this).__size = 0;
    }

    pub unsafe fn destroy(this: *mut Self) { Self::clear(this); }

    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end.__next;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev);
            (*this).__size = 0;
            while f != l {
                let np = __list_node_base::<VariantTupleListTupleVariantTupleListTuple>::__as_node(f);
                f = (*f).__next;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl ListImpElementOfImplCorpusTypeAllocator {
    #[inline]
    pub unsafe fn __create_node_element_of_impl_corpus_type(
        this: *mut Self,
        __prev: *mut __list_node_base<usize>,
        __next: *mut __list_node_base<usize>,
        __args: *const ElementOfImplCorpusType,
    ) -> *mut __list_node<usize> {
        rt::object!(
            guard = AllocationGuardElementOfImplCorpusTypeListNodeAllocator::construct_allocator(
                allocator::<__list_node<usize>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_list_node_base_ptr_ref(
            AllocationGuardElementOfImplCorpusTypeListNodeAllocator::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        AllocatorTraitsElementOfImplCorpusTypeListNode::construct_ref_3::<
            allocator<__list_node<usize>>,
            ElementOfImplCorpusType,
        >(
            allocator::<__list_node<usize>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<usize>::__get_value(AllocationGuardElementOfImplCorpusTypeListNodeAllocator::__get(guard)),
            *__args,
        );
        AllocationGuardElementOfImplCorpusTypeListNodeAllocator::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __create_node_element_of_impl_corpus_type_move(
        this: *mut Self,
        __prev: *mut __list_node_base<usize>,
        __next: *mut __list_node_base<usize>,
        __args: *mut ElementOfImplCorpusType,
    ) -> *mut __list_node<usize> {
        rt::object!(
            guard = AllocationGuardElementOfImplCorpusTypeListNodeAllocator::construct_allocator(
                allocator::<__list_node<usize>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_list_node_base_ptr_ref(
            AllocationGuardElementOfImplCorpusTypeListNodeAllocator::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        AllocatorTraitsElementOfImplCorpusTypeListNode::construct_ref_3::<
            allocator<__list_node<usize>>,
            ElementOfImplCorpusType,
        >(
            allocator::<__list_node<usize>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<usize>::__get_value(AllocationGuardElementOfImplCorpusTypeListNodeAllocator::__get(guard)),
            *__args,
        );
        AllocationGuardElementOfImplCorpusTypeListNodeAllocator::__release_ptr(guard)
    }
}

impl ListImpI32Allocator {
    #[inline]
    pub unsafe fn __create_node_i32(
        this: *mut Self,
        __prev: *mut __list_node_base<i32>,
        __next: *mut __list_node_base<i32>,
        __args: *const i32,
    ) -> *mut __list_node<i32> {
        rt::object!(
            guard = AllocationGuardI32ListNodeAllocator::construct_allocator(
                allocator::<__list_node<i32>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32___list_node_ptr(AllocationGuardI32ListNodeAllocator::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        AllocatorTraitsI32ListNodeI32ListNodeAllocator::construct_ref_3::<allocator<__list_node<i32>>, i32>(
            allocator::<__list_node<i32>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<i32>::__get_value(AllocationGuardI32ListNodeAllocator::__get(guard)),
            *__args,
        );
        AllocationGuardI32ListNodeAllocator::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __create_node_i32_move(
        this: *mut Self,
        __prev: *mut __list_node_base<i32>,
        __next: *mut __list_node_base<i32>,
        __args: *mut i32,
    ) -> *mut __list_node<i32> {
        rt::object!(
            guard = AllocationGuardI32ListNodeAllocator::construct_allocator(
                allocator::<__list_node<i32>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32___list_node_ptr(AllocationGuardI32ListNodeAllocator::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        AllocatorTraitsI32ListNodeI32ListNodeAllocator::construct_ref_3::<allocator<__list_node<i32>>, i32>(
            allocator::<__list_node<i32>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<i32>::__get_value(AllocationGuardI32ListNodeAllocator::__get(guard)),
            *__args,
        );
        AllocationGuardI32ListNodeAllocator::__release_ptr(guard)
    }
}

impl ListImpI32RecyclingZoneAllocator {
    #[inline]
    pub unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<i32>,
        __next: *mut __list_node_base<i32>,
        __args: *const i32,
    ) -> *mut __list_node<i32> {
        rt::object!(guard = AllocationGuardI32ListNodeRecyclingZoneAllocator::construct((*this).__node_alloc, 1));
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32___list_node_ptr(
            AllocationGuardI32ListNodeRecyclingZoneAllocator::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        AllocatorTraitsI32ListNodeI32ListNodeRecyclingZoneAllocator::construct_ref_3::<
            *mut RecyclingZoneAllocator<__list_node<i32>>,
            i32,
        >(
            &raw mut (*this).__node_alloc,
            __list_node::<i32>::__get_value(AllocationGuardI32ListNodeRecyclingZoneAllocator::__get(guard)),
            *__args,
        );
        AllocationGuardI32ListNodeRecyclingZoneAllocator::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<i32>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        AllocatorTraitsI32ListNodeI32ListNodeRecyclingZoneAllocator::deallocate::<__list_node<i32>>(
            &raw mut (*this).__node_alloc,
            __node,
            1,
        );
    }
}

impl ListImpZoneIntAllocator {
    #[inline]
    pub unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<i32>,
        __next: *mut __list_node_base<i32>,
        __args: *const i32,
    ) -> *mut __list_node<i32> {
        rt::local!(guard = AllocationGuardI32ListNodeZoneAllocator::construct((*this).__node_alloc, 1));
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32___list_node_ptr(AllocationGuardI32ListNodeZoneAllocator::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        AllocatorTraitsI32ListNodeI32ListNodeZoneAllocator::construct_ref_3::<*mut ZoneAllocator<__list_node<i32>>, i32>(
            &raw mut (*this).__node_alloc,
            __list_node::<i32>::__get_value(AllocationGuardI32ListNodeZoneAllocator::__get(guard)),
            *__args,
        );
        AllocationGuardI32ListNodeZoneAllocator::__release_ptr(guard)
    }
}

impl ListImpTask {
    #[inline]
    pub unsafe fn __create_node_task(
        this: *mut Self,
        __prev: *mut ListNodeBaseTask,
        __next: *mut ListNodeBaseTask,
        __args: *mut UniquePtrTask,
        __args_4: *mut TimeTicks,
    ) -> *mut ListNodeTask {
        rt::object!(
            guard = AllocationGuardTask::construct_allocator(
                allocator::<ListNodeTask> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ptr_ptr::<ListNodeTask, *mut ListNodeBaseTask, *mut ListNodeBaseTask>(
            AllocationGuardTask::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<ListNodeTask>>::construct::<
            allocator<ListNodeTask>,
            pair<UniquePtrTask, TimeTicks>,
            *mut UniquePtrTask,
            *mut TimeTicks,
            UniquePtrTask,
            TimeTicks,
        >(
            allocator::<ListNodeTask> { _empty: 0, _of: std::marker::PhantomData },
            ListNodeTask::__get_value(AllocationGuardTask::__get(guard)),
            __args,
            __args_4,
        );
        AllocationGuardTask::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node_task(this: *mut Self, __node: *mut ListNodeTask) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<allocator<ListNodeTask>>::destroy_pair_4::<UniquePtrTask, TimeTicks>(
            allocator::<ListNodeTask> { _empty: 0, _of: std::marker::PhantomData },
            ListNodeTask::__get_value(__node),
        );
        __destroy_at::<ListNodeTask, (), (), 0>(__node);
        allocator_traits::<allocator<ListNodeTask>>::deallocate::<ListNodeTask>(
            &raw mut (*this).__end as *mut allocator<ListNodeTask>,
            __node,
            1,
        );
    }
}

impl __list_imp<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn __create_node_usize(
        this: *mut Self,
        __prev: *mut __list_node_base<usize>,
        __next: *mut __list_node_base<usize>,
        __args: *mut usize,
    ) -> *mut __list_node<usize> {
        rt::object!(
            guard = AllocationGuardUsizeListNodeStrongRootAllocator::construct_usize(
                StrongRootAllocator::<__list_node<usize>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_list_node_base_ptr_ref(
            AllocationGuardUsizeListNodeStrongRootAllocator::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        AllocatorTraitsUsizeListNode::construct_ref_3::<StrongRootAllocator<__list_node<usize>>, usize>(
            StrongRootAllocator::<__list_node<usize>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<usize>::__get_value(AllocationGuardUsizeListNodeStrongRootAllocator::__get(guard)),
            *__args,
        );
        AllocationGuardUsizeListNodeStrongRootAllocator::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node_usize(this: *mut Self, __node: *mut __list_node<usize>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        AllocatorTraitsUsizeListNode::deallocate_strong_root_allocator_ref(
            &raw mut (*this).__end as *mut StrongRootAllocator<__list_node<usize>>,
            __node,
            1,
        );
    }

    #[inline]
    pub unsafe fn construct_from_usize(this: *mut Self, __a: *const StrongRootAllocatorUsize) {
        __list_node_base::<usize>::construct(&raw mut (*this).__end);
        (*this).__size = 0;
        _ = StrongRootAllocator::<__list_node<usize>>::from_usize(__a);
    }

    pub unsafe fn destroy_usize(this: *mut Self) { Self::clear_usize(this); }

    pub unsafe fn clear_usize(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end.__next;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev);
            (*this).__size = 0;
            while f != l {
                let np = __list_node_base::<usize>::__as_node(f);
                f = (*f).__next;
                Self::__delete_node_usize(this, np);
            }
        }
    }
}

impl ListImpJumpTablePatcher {
    #[inline]
    pub unsafe fn __create_node_jump_table_patcher(
        this: *mut Self,
        __prev: *mut __list_node_base<JumpTablePatcher>,
        __next: *mut __list_node_base<JumpTablePatcher>,
        __args: *mut *mut Isolate,
        __args_4: *mut usize,
        __args_5: *mut i32,
        __args_6: *mut usize,
        __args_7: *mut usize,
        __args_8: *mut *mut Mutex,
    ) -> *mut __list_node<JumpTablePatcher> {
        rt::object!(
            guard = AllocationGuardJumpTablePatcher::construct_allocator(
                allocator::<__list_node<JumpTablePatcher>> { _empty: 0, _of: std::marker::PhantomData },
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
            __list_node<JumpTablePatcher>,
            *mut __list_node_base<JumpTablePatcher>,
            *mut __list_node_base<JumpTablePatcher>,
        >(AllocationGuardJumpTablePatcher::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        AllocatorTraitsJumpTablePatcher::construct_2::<
            JumpTablePatcher,
            *mut Isolate,
            usize,
            i32,
            usize,
            usize,
            *mut Mutex,
            *mut usize,
            *mut i32,
            *mut usize,
            *mut usize,
        >(
            allocator::<__list_node<JumpTablePatcher>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<JumpTablePatcher>::__get_value(AllocationGuardJumpTablePatcher::__get(guard)),
            *__args,
            *__args_4,
            *__args_5,
            *__args_6,
            *__args_7,
            *__args_8,
        );
        AllocationGuardJumpTablePatcher::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node_jump_table_patcher(this: *mut Self, __node: *mut __list_node<JumpTablePatcher>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        AllocatorTraitsJumpTablePatcher::destroy_jump_table_patcher(
            allocator::<__list_node<JumpTablePatcher>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<JumpTablePatcher>::__get_value(__node),
        );
        __destroy_at::<__list_node<JumpTablePatcher>, (), (), 0>(__node);
        AllocatorTraitsJumpTablePatcher::deallocate::<__list_node<JumpTablePatcher>>(
            &raw mut (*this).__end as *mut allocator<__list_node<JumpTablePatcher>>,
            __node,
            1,
        );
    }
}

impl ListImpJumpTableRunner {
    #[inline]
    pub unsafe fn __create_node_jump_table_runner(
        this: *mut Self,
        __prev: *mut __list_node_base<JumpTableRunner>,
        __next: *mut __list_node_base<JumpTableRunner>,
        __args: *mut *mut Isolate,
        __args_4: *mut usize,
        __args_5: *mut i32,
    ) -> *mut __list_node<JumpTableRunner> {
        rt::object!(
            guard = AllocationGuardJumpTableRunner::construct_allocator(
                allocator::<__list_node<JumpTableRunner>> { _empty: 0, _of: std::marker::PhantomData },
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
            __list_node<JumpTableRunner>,
            *mut __list_node_base<JumpTableRunner>,
            *mut __list_node_base<JumpTableRunner>,
        >(AllocationGuardJumpTableRunner::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        AllocatorTraitsJumpTableRunner::construct_ref_8::<
            allocator<__list_node<JumpTableRunner>>,
            JumpTableRunner,
            *mut Isolate,
            usize,
            i32,
            *mut Isolate,
            usize,
            *mut i32,
        >(
            allocator::<__list_node<JumpTableRunner>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<JumpTableRunner>::__get_value(AllocationGuardJumpTableRunner::__get(guard)),
            *__args,
            *__args_4,
            *__args_5,
        );
        AllocationGuardJumpTableRunner::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node_jump_table_runner(this: *mut Self, __node: *mut __list_node<JumpTableRunner>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        AllocatorTraitsJumpTableRunner::destroy_jump_table_runner(
            allocator::<__list_node<JumpTableRunner>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<JumpTableRunner>::__get_value(__node),
        );
        __destroy_at::<__list_node<JumpTableRunner>, (), (), 0>(__node);
        AllocatorTraitsJumpTableRunner::deallocate::<__list_node<JumpTableRunner>>(
            &raw mut (*this).__end as *mut allocator<__list_node<JumpTableRunner>>,
            __node,
            1,
        );
    }
}

impl ListImpVariant {
    #[inline]
    pub unsafe fn __delete_node_tuple(this: *mut Self, __node: *mut __list_node<TupleBoolElementOfImplCorpusType>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        AllocatorTraitsVariantTupleListTupleVariantTupleListNode::destroy_tuple_variant_tuple_list_tuple_variant_tuple(
            allocator::<__list_node<TupleBoolElementOfImplCorpusType>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<TupleBoolElementOfImplCorpusType>::__get_value(__node),
        );
        __destroy_at::<__list_node<TupleBoolElementOfImplCorpusType>, (), (), 0>(__node);
        AllocatorTraitsVariantTupleListTupleVariantTupleListNode::deallocate::<
            __list_node<TupleBoolElementOfImplCorpusType>,
        >(&raw mut (*this).__end as *mut allocator<__list_node<TupleBoolElementOfImplCorpusType>>, __node, 1);
    }
}

impl ListImpThreadWithNewIsolate {
    #[inline]
    pub unsafe fn __delete_node_thread_with_new_isolate(
        this: *mut Self,
        __node: *mut __list_node<ThreadWithNewIsolate>,
    ) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        AllocatorTraitsThreadWithNewIsolate::destroy_thread_with_new_isolate(
            allocator::<__list_node<ThreadWithNewIsolate>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<ThreadWithNewIsolate>::__get_value(__node),
        );
        __destroy_at::<__list_node<ThreadWithNewIsolate>, (), (), 0>(__node);
        AllocatorTraitsThreadWithNewIsolate::deallocate::<__list_node<ThreadWithNewIsolate>>(
            &raw mut (*this).__end as *mut allocator<__list_node<ThreadWithNewIsolate>>,
            __node,
            1,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListTuple {
    pub base: ListImpTuple,
}

impl ListTuple {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ListImpTuple::destroy(this as *mut ListImpTuple); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) { ListImpTuple::construct(this as *mut ListImpTuple); }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).base.__size }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { ListImpTuple::empty(this as *const ListImpTuple) }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __list_iterator<VariantTupleListTupleVariantTupleListTuple> {
        ListImpTuple::begin(this as *mut ListImpTuple)
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __list_const_iterator<VariantTupleListTupleVariantTupleListTuple> {
        ListImpTuple::begin_const(this as *const ListImpTuple)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __list_iterator<VariantTupleListTupleVariantTupleListTuple> {
        ListImpTuple::end(this as *mut ListImpTuple)
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __list_const_iterator<VariantTupleListTupleVariantTupleListTuple> {
        ListImpTuple::end_const(this as *const ListImpTuple)
    }

    /// Link in nodes [__f, __l] just prior to __p
    #[inline]
    pub unsafe fn __link_nodes(
        __p: *mut __list_node_base<VariantTupleListTupleVariantTupleListTuple>,
        __f: *mut __list_node_base<VariantTupleListTupleVariantTupleListTuple>,
        __l: *mut __list_node_base<VariantTupleListTupleVariantTupleListTuple>,
    ) {
        (*(*__p).__prev).__next = __f;
        (*__f).__prev = (*__p).__prev;
        (*__p).__prev = __l;
        (*__l).__next = __p;
    }

    /// Link in nodes [__f, __l] at the back of the list
    #[inline]
    pub unsafe fn __link_nodes_at_back(
        this: *mut Self,
        __f: *mut __list_node_base<VariantTupleListTupleVariantTupleListTuple>,
        __l: *mut __list_node_base<VariantTupleListTupleVariantTupleListTuple>,
    ) {
        (*__l).__next = ListImpTuple::__end_as_link(this as *const ListImpTuple);
        (*__f).__prev = (*this).base.__end.__prev;
        (*(*__f).__prev).__next = __f;
        (*this).base.__end.__prev = __l;
    }

    pub unsafe fn construct_copy(this: *mut Self, __c: *const Self) {
        ListImpTuple::construct_from_tuple(
            this as *mut ListImpTuple,
            AllocatorTraitsTupleVariantTupleListTupleVariantListNode::select_on_container_copy_construction(
                allocator::<__list_node<VariantTupleListTupleVariantTupleListTuple>> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while ne_list_const_iterator::<VariantTupleListTupleVariantTupleListTuple>(i, e) {
            Self::push_back(this, i.deref());
            __list_const_iterator::<VariantTupleListTupleVariantTupleListTuple>::inc(&raw mut i);
        }
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __c: *mut Self) {
        ListImpTuple::construct_from_tuple(
            this as *mut ListImpTuple,
            *(&raw mut (*__c).base.__end as *mut allocator<__list_node<VariantTupleListTupleVariantTupleListTuple>>),
        );
        Self::splice(
            this,
            __list_const_iterator::<VariantTupleListTupleVariantTupleListTuple>::from___list_iterator(Self::end(this)),
            __c,
        );
    }

    pub unsafe fn push_back(this: *mut Self, __x: *const VariantTupleListTupleVariantTupleListTuple) {
        let node = ListImpTuple::__create_node::<*const VariantTupleListTupleVariantTupleListTuple>(
            this as *mut ListImpTuple,
            /* prev = */ std::ptr::null_mut::<__list_node_base<VariantTupleListTupleVariantTupleListTuple>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<VariantTupleListTupleVariantTupleListTuple>>(),
            __x,
        );
        let nl = __list_node::<VariantTupleListTupleVariantTupleListTuple>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
    }

    pub unsafe fn push_back_move(this: *mut Self, __x: *mut VariantTupleListTupleVariantTupleListTuple) {
        let node = ListImpTuple::__create_node::<*mut VariantTupleListTupleVariantTupleListTuple>(
            this as *mut ListImpTuple,
            /* prev = */ std::ptr::null_mut::<__list_node_base<VariantTupleListTupleVariantTupleListTuple>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<VariantTupleListTupleVariantTupleListTuple>>(),
            __x,
        );
        let nl = __list_node::<VariantTupleListTupleVariantTupleListTuple>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
    }

    pub unsafe fn insert(
        this: *mut Self,
        __p: __list_const_iterator<VariantTupleListTupleVariantTupleListTuple>,
        __x: *mut VariantTupleListTupleVariantTupleListTuple,
    ) -> __list_iterator<VariantTupleListTupleVariantTupleListTuple> {
        let node = ListImpTuple::__create_node::<*mut VariantTupleListTupleVariantTupleListTuple>(
            this as *mut ListImpTuple,
            /* prev = */ std::ptr::null_mut::<__list_node_base<VariantTupleListTupleVariantTupleListTuple>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<VariantTupleListTupleVariantTupleListTuple>>(),
            __x,
        );
        let nl = __list_node::<VariantTupleListTupleVariantTupleListTuple>::__as_link(node);
        Self::__link_nodes(__p.__ptr, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
        __list_iterator::new(nl)
    }

    pub unsafe fn erase(
        this: *mut Self,
        __p: __list_const_iterator<VariantTupleListTupleVariantTupleListTuple>,
    ) -> __list_iterator<VariantTupleListTupleVariantTupleListTuple> {
        rt::check!(ne_list_const_iterator::<VariantTupleListTupleVariantTupleListTuple>(__p, __list_const_iterator::<VariantTupleListTupleVariantTupleListTuple>::from___list_iterator(Self::end(this))), __libcpp_verbose_abort(c"%s".as_ptr(), c"list:1412: libc++ Hardening assertion __p != end() failed: list::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let n = __p.__ptr;
        let r = (*n).__next;
        ListImpTuple::__unlink_nodes(n, n);
        (*this).base.__size = (*this).base.__size.wrapping_sub(1);
        ListImpTuple::__delete_node(
            this as *mut ListImpTuple,
            __list_node_base::<VariantTupleListTupleVariantTupleListTuple>::__as_node(n),
        );
        __list_iterator::new(r)
    }

    pub unsafe fn splice(
        this: *mut Self,
        __p: __list_const_iterator<VariantTupleListTupleVariantTupleListTuple>,
        __c: *mut Self,
    ) {
        rt::check!(this != __c, __libcpp_verbose_abort(c"%s".as_ptr(), c"list:1500: libc++ Hardening assertion this != std::addressof(__c) failed: list::splice(iterator, list) called with this == &list\n".as_ptr()));
        if !Self::empty(__c) {
            let f = (*__c).base.__end.__next;
            let l = (*__c).base.__end.__prev;
            ListImpTuple::__unlink_nodes(f, l);
            Self::__link_nodes(__p.__ptr, f, l);
            (*this).base.__size = (*this).base.__size.wrapping_add((*__c).base.__size);
            (*__c).base.__size = 0;
        }
    }
}

impl list<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) {
        __list_imp::<usize, StrongRootAllocatorUsize>::destroy_usize(
            this as *mut __list_imp<usize, StrongRootAllocatorUsize>,
        );
    }

    #[inline]
    pub unsafe fn construct_with_a(this: *mut Self, __a: *const StrongRootAllocatorUsize) {
        __list_imp::<usize, StrongRootAllocatorUsize>::construct_from_usize(
            this as *mut __list_imp<usize, StrongRootAllocatorUsize>,
            __a,
        );
    }
}

impl ListBasicBlockProfilerData {
    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const UniquePtrBasicBlockProfilerData {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:840: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
            )
        );
        __list_node::<UniquePtrBasicBlockProfilerData>::__get_value(
            __list_node_base::<UniquePtrBasicBlockProfilerData>::__as_node((*this).base.__end.__prev),
        )
    }
}

impl rt::Destroy for ListCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListCopyableAny) { ListCopyableAny::destroy_2(this) }
}

impl rt::Destroy for ListElementOfImplCorpusTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListElementOfImplCorpusTypeAllocator) {
        ListElementOfImplCorpusTypeAllocator::destroy(this)
    }
}

impl rt::Destroy for ListI32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListI32Allocator) { ListI32Allocator::destroy(this) }
}

impl rt::Destroy for ListI32RecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListI32RecyclingZoneAllocator) { ListI32RecyclingZoneAllocator::destroy_2(this) }
}

impl rt::Destroy for ListZoneIntAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListZoneIntAllocator) { ListZoneIntAllocator::destroy(this) }
}

impl rt::Destroy for ListI8TupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListI8TupleAllocator) { ListI8TupleAllocator::destroy(this) }
}

impl rt::Destroy for ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType) {
        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType::destroy(this)
    }
}

impl rt::Destroy for ListElementOfImplCorpusTypeTupleAllocatorU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListElementOfImplCorpusTypeTupleAllocatorU8) {
        ListElementOfImplCorpusTypeTupleAllocatorU8::destroy(this)
    }
}

impl rt::Destroy for ListU8TupleListTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListU8TupleListTupleAllocator) { ListU8TupleListTupleAllocator::destroy_2(this) }
}

impl rt::Destroy for ListString {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListString) { ListString::destroy_2(this) }
}

impl rt::Destroy for ListI8VariantTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListI8VariantTupleAllocator) { ListI8VariantTupleAllocator::destroy(this) }
}

impl rt::Destroy for ListElementOfImplCorpusTypeTupleVariantTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListElementOfImplCorpusTypeTupleVariantTupleAllocator) {
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for ListVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListVariant) { ListVariant::destroy_2(this) }
}

impl rt::Destroy for ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator) {
        ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for ListU8TupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListU8TupleAllocator) { ListU8TupleAllocator::destroy(this) }
}

impl rt::Destroy for ListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListTuple) { ListTuple::destroy(this) }
}

impl rt::Destroy for list<usize, StrongRootAllocatorUsize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<usize, StrongRootAllocatorUsize>) {
        list::<usize, StrongRootAllocatorUsize>::destroy_usize(this)
    }
}

impl rt::Destroy for ListJumpTablePatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListJumpTablePatcher) { ListJumpTablePatcher::destroy_2(this) }
}

impl rt::Destroy for ListJumpTableRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListJumpTableRunner) { ListJumpTableRunner::destroy_2(this) }
}

impl rt::Destroy for ListThreadWithNewIsolate {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListThreadWithNewIsolate) { ListThreadWithNewIsolate::destroy_2(this) }
}

impl ListElementOfImplCorpusTypeAllocator {
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, __c: *const Self) {
        ListImpElementOfImplCorpusTypeAllocator::construct_from___list_node(
            this as *mut ListImpElementOfImplCorpusTypeAllocator,
            AllocatorTraitsElementOfImplCorpusTypeListNode::select_on_container_copy_construction(allocator::<
                __list_node<usize>,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while ne_list_const_iterator::<ElementOfImplCorpusType>(i, e) {
            Self::push_back_element_of_impl_corpus_type(this, i.deref());
            __list_const_iterator::<ElementOfImplCorpusType>::inc(&raw mut i);
        }
    }

    pub unsafe fn push_back_element_of_impl_corpus_type(this: *mut Self, __x: *const ElementOfImplCorpusType) {
        let node = ListImpElementOfImplCorpusTypeAllocator::__create_node_element_of_impl_corpus_type(
            this as *mut ListImpElementOfImplCorpusTypeAllocator,
            /* prev = */ std::ptr::null_mut::<__list_node_base<usize>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<usize>>(),
            __x,
        );
        let nl = __list_node::<usize>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
    }

    pub unsafe fn push_back_move_element_of_impl_corpus_type(this: *mut Self, __x: *mut ElementOfImplCorpusType) {
        let node = ListImpElementOfImplCorpusTypeAllocator::__create_node_element_of_impl_corpus_type_move(
            this as *mut ListImpElementOfImplCorpusTypeAllocator,
            /* prev = */ std::ptr::null_mut::<__list_node_base<usize>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<usize>>(),
            __x,
        );
        let nl = __list_node::<usize>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
    }

    pub unsafe fn insert_element_of_impl_corpus_type(
        this: *mut Self,
        __p: __list_const_iterator<ElementOfImplCorpusType>,
        __x: *mut ElementOfImplCorpusType,
    ) -> __list_iterator<ElementOfImplCorpusType> {
        let node = ListImpElementOfImplCorpusTypeAllocator::__create_node_element_of_impl_corpus_type_move(
            this as *mut ListImpElementOfImplCorpusTypeAllocator,
            /* prev = */ std::ptr::null_mut::<__list_node_base<usize>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<usize>>(),
            __x,
        );
        let nl = __list_node::<usize>::__as_link(node);
        Self::__link_nodes(__p.__ptr, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
        __list_iterator::new(nl)
    }
}

impl ListI32Allocator {
    pub unsafe fn construct_copy_i32(this: *mut Self, __c: *const Self) {
        ListImpI32Allocator::construct_from___list_node(
            this as *mut ListImpI32Allocator,
            AllocatorTraitsI32ListNodeI32ListNodeAllocator::select_on_container_copy_construction(allocator::<
                __list_node<i32>,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
        let mut i = Self::begin_const(__c);
        let e = Self::end_const(__c);
        while ne_list_const_iterator::<i32>(i, e) {
            Self::push_back_i32(this, i.deref());
            __list_const_iterator::<i32>::inc(&raw mut i);
        }
    }

    pub unsafe fn push_back_i32(this: *mut Self, __x: *const i32) {
        let node = ListImpI32Allocator::__create_node_i32(
            this as *mut ListImpI32Allocator,
            /* prev = */ std::ptr::null_mut::<__list_node_base<i32>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<i32>>(),
            __x,
        );
        let nl = __list_node::<i32>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
    }

    pub unsafe fn push_back_move_i32(this: *mut Self, __x: *mut i32) {
        let node = ListImpI32Allocator::__create_node_i32_move(
            this as *mut ListImpI32Allocator,
            /* prev = */ std::ptr::null_mut::<__list_node_base<i32>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<i32>>(),
            __x,
        );
        let nl = __list_node::<i32>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
    }

    pub unsafe fn insert_i32(this: *mut Self, __p: __list_const_iterator<i32>, __x: *mut i32) -> __list_iterator<i32> {
        let node = ListImpI32Allocator::__create_node_i32_move(
            this as *mut ListImpI32Allocator,
            /* prev = */ std::ptr::null_mut::<__list_node_base<i32>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<i32>>(),
            __x,
        );
        let nl = __list_node::<i32>::__as_link(node);
        Self::__link_nodes(__p.__ptr, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
        __list_iterator::new(nl)
    }
}

impl ListTask {
    pub unsafe fn emplace_back_task(
        this: *mut Self,
        __args: *mut UniquePtrTask,
        __args_2: *mut TimeTicks,
    ) -> *mut pair<UniquePtrTask, TimeTicks> {
        let node = ListImpTask::__create_node_task(
            this as *mut ListImpTask,
            /* prev = */ std::ptr::null_mut::<ListNodeBaseTask>(),
            /* next = */ std::ptr::null_mut::<ListNodeBaseTask>(),
            __args,
            __args_2,
        );
        let nl = ListNodeTask::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
        ListNodeTask::__get_value(node)
    }
}

impl ListJumpTablePatcher {
    pub unsafe fn emplace_back_isolate(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut usize,
        __args_3: *mut i32,
        __args_4: *mut usize,
        __args_5: *mut usize,
        __args_6: *mut *mut Mutex,
    ) -> *mut JumpTablePatcher {
        let node = ListImpJumpTablePatcher::__create_node_jump_table_patcher(
            this as *mut ListImpJumpTablePatcher,
            /* prev = */ std::ptr::null_mut::<__list_node_base<JumpTablePatcher>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<JumpTablePatcher>>(),
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
        );
        let nl = __list_node::<JumpTablePatcher>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
        __list_node::<JumpTablePatcher>::__get_value(node)
    }
}
