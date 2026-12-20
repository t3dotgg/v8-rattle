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
use crate::include::v8_platform::Task;
use crate::lib::list::{
    ListBasicBlockProfilerData, ListElementOfImplCorpusType, ListI32, ListImpI32, ListZoneIntAllocator, __list_imp,
    __list_node, __list_node_base, list,
};
use crate::lib::memory::{
    AllocationGuardI32RecyclingZoneAllocator, AllocationGuardJumpTablePatcher, AllocationGuardJumpTableRunner,
    AllocationGuardTask, AllocationGuardUsizeListNode, __construct_at_list_node_base, __construct_at_ptr_ptr,
    __destroy_at, allocator, allocator_traits, default_delete, unique_ptr,
};
use crate::lib::tuple::{TupleElementOfImplCorpusTypeVariantList, TupleI8Variant, TupleU8ListU8};
use crate::lib::utility::PairTask;
use crate::lib::variant::VariantVariant;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::time::TimeTicks;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::StrongRootAllocatorUsize;
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
use crate::test_::unittests::copies::lib::memory::__construct_at_i32_list_node;
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant,
    TupleI8, TupleStringBasicStringCopyableAny, TupleU8ElementOfImplCorpusType,
};
use crate::test_::unittests::wasm::jump_table_assembler_unittest::{JumpTablePatcher, JumpTableRunner};
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::ThreadWithNewIsolate;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;

impl __list_node<i32> {
    #[inline]
    pub unsafe fn new_i32(__prev: *mut __list_node_base<i32>, __next: *mut __list_node_base<i32>) -> Self {
        Self { base: __list_node_base::<i32>::new(__prev, __next), __value: 0 }
    }
}

impl ListImpI32 {
    #[inline]
    pub unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<i32>,
        __next: *mut __list_node_base<i32>,
        __args: *const i32,
    ) -> *mut __list_node<i32> {
        rt::object!(guard = AllocationGuardI32RecyclingZoneAllocator::construct((*this).__node_alloc, 1));
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_list_node(AllocationGuardI32RecyclingZoneAllocator::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<RecyclingZoneAllocator<__list_node<i32>>>::construct_ref_3::<
            *mut RecyclingZoneAllocator<__list_node<i32>>,
            i32,
        >(
            &raw mut (*this).__node_alloc,
            __list_node::<i32>::__get_value(AllocationGuardI32RecyclingZoneAllocator::__get(guard)),
            *__args,
        );
        AllocationGuardI32RecyclingZoneAllocator::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<i32>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<RecyclingZoneAllocator<__list_node<i32>>>::deallocate::<__list_node<i32>>(
            &raw mut (*this).__node_alloc,
            __node,
            1,
        );
    }
}

impl __list_imp<PairTask, allocator<PairTask>> {
    #[inline]
    pub unsafe fn __create_node_task(
        this: *mut Self,
        __prev: *mut __list_node_base<PairTask>,
        __next: *mut __list_node_base<PairTask>,
        __args: *mut unique_ptr<Task, default_delete<Task>>,
        __args_2: *mut TimeTicks,
    ) -> *mut __list_node<PairTask> {
        rt::object!(
            guard = AllocationGuardTask::construct_allocator(
                allocator::<__list_node<PairTask>> { _empty: 0, _of: std::marker::PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_ptr_ptr::<__list_node<PairTask>, *mut __list_node_base<PairTask>, *mut __list_node_base<PairTask>>(
            AllocationGuardTask::__get(guard),
            __prev,
            __next,
        );
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<PairTask>>>::construct_ptr_ref::<
            allocator<__list_node<PairTask>>,
            PairTask,
            *mut unique_ptr<Task, default_delete<Task>>,
            *mut TimeTicks,
            unique_ptr<Task, default_delete<Task>>,
            TimeTicks,
        >(
            allocator::<__list_node<PairTask>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<PairTask>::__get_value(AllocationGuardTask::__get(guard)),
            __args,
            __args_2,
        );
        AllocationGuardTask::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node_task(this: *mut Self, __node: *mut __list_node<PairTask>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<allocator<__list_node<PairTask>>>::destroy_pair_2::<
            unique_ptr<Task, default_delete<Task>>,
            TimeTicks,
        >(
            allocator::<__list_node<PairTask>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<PairTask>::__get_value(__node),
        );
        __destroy_at::<__list_node<PairTask>, (), (), 0>(__node);
        allocator_traits::<allocator<__list_node<PairTask>>>::deallocate::<__list_node<PairTask>>(
            &raw mut (*this).__end as *mut allocator<__list_node<PairTask>>,
            __node,
            1,
        );
    }
}

impl __list_imp<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn __create_node(
        this: *mut Self,
        __prev: *mut __list_node_base<usize>,
        __next: *mut __list_node_base<usize>,
        __args: *mut usize,
    ) -> *mut __list_node<usize> {
        rt::object!(
            guard = AllocationGuardUsizeListNode::construct_usize(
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
        __construct_at_list_node_base(AllocationGuardUsizeListNode::__get(guard), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<StrongRootAllocator<__list_node<usize>>>::construct_ref_3::<
            StrongRootAllocator<__list_node<usize>>,
            usize,
        >(
            StrongRootAllocator::<__list_node<usize>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<usize>::__get_value(AllocationGuardUsizeListNode::__get(guard)),
            *__args,
        );
        AllocationGuardUsizeListNode::__release_ptr(guard)
    }

    #[inline]
    pub unsafe fn __delete_node(this: *mut Self, __node: *mut __list_node<usize>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<StrongRootAllocator<__list_node<usize>>>::deallocate_strong_root_allocator(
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

    pub unsafe fn destroy(this: *mut Self) { Self::clear(this); }

    pub unsafe fn clear(this: *mut Self) {
        if !Self::empty(this) {
            let mut f = (*this).__end.__next;
            let l = Self::__end_as_link(this);
            Self::__unlink_nodes(f, (*l).__prev);
            (*this).__size = 0;
            while f != l {
                let np = __list_node_base::<usize>::__as_node(f);
                f = (*f).__next;
                Self::__delete_node(this, np);
            }
        }
    }
}

impl __list_imp<JumpTablePatcher, allocator<JumpTablePatcher>> {
    #[inline]
    pub unsafe fn __create_node_usize(
        this: *mut Self,
        __prev: *mut __list_node_base<JumpTablePatcher>,
        __next: *mut __list_node_base<JumpTablePatcher>,
        __args: *mut *mut Isolate,
        __args_2: *mut usize,
        __args_3: *mut i32,
        __args_4: *mut usize,
        __args_5: *mut usize,
        __args_6: *mut *mut Mutex,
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
        allocator_traits::<allocator<__list_node<JumpTablePatcher>>>::construct_2::<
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
            *__args_2,
            *__args_3,
            *__args_4,
            *__args_5,
            *__args_6,
        );
        AllocationGuardJumpTablePatcher::__release_ptr(guard)
    }
}

impl __list_imp<JumpTableRunner, allocator<JumpTableRunner>> {
    #[inline]
    pub unsafe fn __create_node_jump_table_runner(
        this: *mut Self,
        __prev: *mut __list_node_base<JumpTableRunner>,
        __next: *mut __list_node_base<JumpTableRunner>,
        __args: *mut *mut Isolate,
        __args_2: *mut usize,
        __args_3: *mut i32,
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
        allocator_traits::<allocator<__list_node<JumpTableRunner>>>::construct_ref_7::<
            allocator<__list_node<JumpTableRunner>>,
            JumpTableRunner,
            *mut Isolate,
            usize,
            i32,
            *mut Isolate,
            usize,
            *mut i32,
            (),
            0,
        >(
            allocator::<__list_node<JumpTableRunner>> { _empty: 0, _of: std::marker::PhantomData },
            __list_node::<JumpTableRunner>::__get_value(AllocationGuardJumpTableRunner::__get(guard)),
            *__args,
            *__args_2,
            *__args_3,
        );
        AllocationGuardJumpTableRunner::__release_ptr(guard)
    }
}

impl __list_imp<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>> {
    #[inline]
    pub unsafe fn __delete_node_tuple(
        this: *mut Self,
        __node: *mut __list_node<TupleElementOfImplCorpusTypeVariantList>,
    ) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<allocator<__list_node<TupleElementOfImplCorpusTypeVariantList>>>::destroy_variant(
            allocator::<__list_node<TupleElementOfImplCorpusTypeVariantList>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            __list_node::<TupleElementOfImplCorpusTypeVariantList>::__get_value(__node),
        );
        __destroy_at::<__list_node<TupleElementOfImplCorpusTypeVariantList>, (), (), 0>(__node);
        allocator_traits::<allocator<__list_node<TupleElementOfImplCorpusTypeVariantList>>>::deallocate::<
            __list_node<TupleElementOfImplCorpusTypeVariantList>,
        >(
            &raw mut (*this).__end as *mut allocator<__list_node<TupleElementOfImplCorpusTypeVariantList>>, __node, 1
        );
    }
}

impl list<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __list_imp::<usize, StrongRootAllocatorUsize>::destroy(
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
    pub unsafe fn back(
        this: *const Self,
    ) -> *const unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>> {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:840: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
            )
        );
        __list_node::<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>::__get_value(
            __list_node_base::<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>::__as_node(
                (*this).base.__end.__prev,
            ),
        )
    }
}

impl rt::Destroy for list<CopyableAny, allocator<CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<CopyableAny, allocator<CopyableAny>>) {
        list::<CopyableAny, allocator<CopyableAny>>::destroy_2(this)
    }
}

impl rt::Destroy for list<ElementOfImplCorpusType, allocator<usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<ElementOfImplCorpusType, allocator<usize>>) {
        list::<ElementOfImplCorpusType, allocator<usize>>::destroy(this)
    }
}

impl rt::Destroy for list<i32, allocator<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<i32, allocator<i32>>) { list::<i32, allocator<i32>>::destroy(this) }
}

impl rt::Destroy for ListI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListI32) { ListI32::destroy_2(this) }
}

impl rt::Destroy for ListZoneIntAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListZoneIntAllocator) { ListZoneIntAllocator::destroy(this) }
}

impl rt::Destroy for list<TupleI8, allocator<TupleI8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<TupleI8, allocator<TupleI8>>) {
        list::<TupleI8, allocator<TupleI8>>::destroy(this)
    }
}

impl rt::Destroy for ListElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListElementOfImplCorpusType) { ListElementOfImplCorpusType::destroy(this) }
}

impl rt::Destroy for list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>) {
        list::<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>::destroy(this)
    }
}

impl rt::Destroy for list<TupleU8ListU8, allocator<TupleU8ListU8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<TupleU8ListU8, allocator<TupleU8ListU8>>) {
        list::<TupleU8ListU8, allocator<TupleU8ListU8>>::destroy_2(this)
    }
}

impl rt::Destroy for list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    ) {
        list::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::destroy_2(this)
    }
}

impl rt::Destroy for list<TupleI8Variant, allocator<TupleI8Variant>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<TupleI8Variant, allocator<TupleI8Variant>>) {
        list::<TupleI8Variant, allocator<TupleI8Variant>>::destroy(this)
    }
}

impl rt::Destroy for list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    ) {
        list::<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>::destroy(this)
    }
}

impl rt::Destroy for list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    ) {
        list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::destroy_2(
            this,
        )
    }
}

impl rt::Destroy
    for list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut list<
            TupleElementOfImplCorpusTypeVariantVariant,
            allocator<TupleElementOfImplCorpusTypeVariantVariant>,
        >,
    ) {
        list::<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>::destroy(this)
    }
}

impl rt::Destroy for list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>) {
        list::<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>::destroy(this)
    }
}

impl rt::Destroy for list<VariantVariant, allocator<VariantVariant>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<VariantVariant, allocator<VariantVariant>>) {
        list::<VariantVariant, allocator<VariantVariant>>::destroy_2(this)
    }
}

impl rt::Destroy for list<usize, StrongRootAllocatorUsize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<usize, StrongRootAllocatorUsize>) {
        list::<usize, StrongRootAllocatorUsize>::destroy(this)
    }
}

impl rt::Destroy for list<JumpTablePatcher, allocator<JumpTablePatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<JumpTablePatcher, allocator<JumpTablePatcher>>) {
        list::<JumpTablePatcher, allocator<JumpTablePatcher>>::destroy_2(this)
    }
}

impl rt::Destroy for list<JumpTableRunner, allocator<JumpTableRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<JumpTableRunner, allocator<JumpTableRunner>>) {
        list::<JumpTableRunner, allocator<JumpTableRunner>>::destroy_2(this)
    }
}

impl rt::Destroy for list<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>) {
        list::<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>::destroy_2(this)
    }
}

impl list<PairTask, allocator<PairTask>> {
    pub unsafe fn emplace_back_task(
        this: *mut Self,
        __args: *mut unique_ptr<Task, default_delete<Task>>,
        __args_2: *mut TimeTicks,
    ) -> *mut PairTask {
        let node = __list_imp::<PairTask, allocator<PairTask>>::__create_node_task(
            this as *mut __list_imp<PairTask, allocator<PairTask>>,
            /* prev = */ std::ptr::null_mut::<__list_node_base<PairTask>>(),
            /* next = */ std::ptr::null_mut::<__list_node_base<PairTask>>(),
            __args,
            __args_2,
        );
        let nl = __list_node::<PairTask>::__as_link(node);
        Self::__link_nodes_at_back(this, nl, nl);
        (*this).base.__size = (*this).base.__size.wrapping_add(1);
        __list_node::<PairTask>::__get_value(node)
    }
}

impl list<JumpTablePatcher, allocator<JumpTablePatcher>> {
    pub unsafe fn emplace_back_isolate(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut usize,
        __args_3: *mut i32,
        __args_4: *mut usize,
        __args_5: *mut usize,
        __args_6: *mut *mut Mutex,
    ) -> *mut JumpTablePatcher {
        let node = __list_imp::<JumpTablePatcher, allocator<JumpTablePatcher>>::__create_node_usize(
            this as *mut __list_imp<JumpTablePatcher, allocator<JumpTablePatcher>>,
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
