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
use crate::include::v8_internal::StrongRootAllocator;
use crate::include::v8_platform::Task;
use crate::lib::list::{
    ListBasicBlockProfilerData, ListElementOfImplCorpusType, ListImpI32, ListImpZoneIntAllocator, __list_imp,
    __list_node, __list_node_base, list,
};
use crate::lib::memory::{
    AllocationGuardI32RecyclingZoneAllocator, AllocationGuardI32ZoneAllocator, AllocationGuardJumpTablePatcher,
    AllocationGuardJumpTableRunner, AllocationGuardTask, AllocationGuardUsizeListNode, __construct_at_list_node,
    __construct_at_with_2_args_2, allocator, allocator_traits, default_delete, unique_ptr,
};
use crate::lib::tuple::{TupleElementOfImplCorpusTypeVariantList, TupleI8Variant, TupleU8ListU8};
use crate::lib::utility::PairTask;
use crate::lib::variant::VariantVariant;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::time::TimeTicks;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::StrongRootAllocatorUsize;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};
use crate::test_::unittests::copies::lib::memory::__construct_at_i32_ptr;
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant,
    TupleI8, TupleStringBasicStringCopyableAny, TupleU8ElementOfImplCorpusType,
};
use crate::test_::unittests::wasm::jump_table_assembler_unittest::{JumpTablePatcher, JumpTableRunner};
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::ThreadWithNewIsolate;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use rt::{Place as _, Ptr, Text as _};

impl __list_node<i32> {
    #[inline]
    pub unsafe fn new_i32(__prev: Ptr<__list_node_base<i32>>, __next: Ptr<__list_node_base<i32>>) -> Self {
        Self { base: __list_node_base::new(__prev, __next), __value: 0 }
    }
}

impl ListImpI32 {
    #[inline]
    pub unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<i32>>,
        __next: Ptr<__list_node_base<i32>>,
        __args: Ptr<i32>,
    ) -> Ptr<__list_node<i32>> {
        rt::object!(guard = AllocationGuardI32RecyclingZoneAllocator::construct_2(self.__node_alloc, 1));
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr(guard.__get(), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<RecyclingZoneAllocator<__list_node<i32>>>::construct_with_arg::<
            _,
            Ptr<i32>,
            _,
            _,
            0,
            0,
            false,
        >(self.__node_alloc.p(), guard.__get().__get_value(), *__args);
        guard.__release_ptr()
    }

    #[inline]
    pub unsafe fn __delete_node(&self, __node: Ptr<__list_node<i32>>) {
        // For the same reason as above, we use the allocator's destroy() method for the value_type,
        // but not for the node itself.
        allocator_traits::<RecyclingZoneAllocator<__list_node<i32>>>::deallocate(self.__node_alloc.p(), __node, 1);
    }
}

impl ListImpZoneIntAllocator {
    #[inline]
    pub unsafe fn __create_node_i32(
        &self,
        __prev: Ptr<__list_node_base<i32>>,
        __next: Ptr<__list_node_base<i32>>,
        __args: Ptr<i32>,
    ) -> Ptr<__list_node<i32>> {
        rt::local!(guard = AllocationGuardI32ZoneAllocator::construct_2(self.__node_alloc, 1));
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr(guard.__get(), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<ZoneAllocator<__list_node<i32>>>::construct_with_arg::<_, Ptr<i32>, _, _, 0, 0, false>(
            self.__node_alloc.p(),
            guard.__get().__get_value(),
            *__args,
        );
        guard.__release_ptr()
    }
}

impl __list_imp<PairTask, allocator<PairTask>> {
    #[inline]
    pub unsafe fn __create_node_time_ticks(
        &self,
        __prev: Ptr<__list_node_base<PairTask>>,
        __next: Ptr<__list_node_base<PairTask>>,
        __args: Ptr<unique_ptr<Task, default_delete<Task>>>,
        __args_2: Ptr<TimeTicks>,
    ) -> Ptr<__list_node<PairTask>> {
        rt::object!(
            guard =
                AllocationGuardTask::construct(allocator::<__list_node<PairTask>> { _empty: 0, _of: PhantomData }, 1)
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_with_2_args_2(guard.__get(), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<allocator<__list_node<PairTask>>>::construct_with_2_args::<
            _,
            unique_ptr<Task, default_delete<Task>>,
            TimeTicks,
            _,
            _,
            _,
        >(
            allocator::<__list_node<PairTask>> { _empty: 0, _of: PhantomData },
            guard.__get().__get_value(),
            __args,
            __args_2,
        );
        guard.__release_ptr()
    }
}

impl __list_imp<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn __create_node(
        &self,
        __prev: Ptr<__list_node_base<usize>>,
        __next: Ptr<__list_node_base<usize>>,
        __args: Ptr<usize>,
    ) -> Ptr<__list_node<usize>> {
        rt::object!(
            guard = AllocationGuardUsizeListNode::construct(
                StrongRootAllocator::<__list_node<usize>> { _empty: 0, _of: PhantomData },
                1
            )
        );
        // Begin the lifetime of the node itself. Note that this doesn't begin the lifetime of the value
        // held inside the node, since we need to use the allocator's construct() method for that.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_list_node(guard.__get(), __prev, __next);
        // Now construct the value_type using the allocator's construct() method.
        allocator_traits::<StrongRootAllocator<__list_node<usize>>>::construct_with_arg::<_, usize, _, _, 0, 0, false>(
            StrongRootAllocator::<__list_node<usize>> { _empty: 0, _of: PhantomData },
            guard.__get().__get_value(),
            *__args,
        );
        guard.__release_ptr()
    }

    #[inline]
    pub unsafe fn construct_from_usize(&self, __a: Ptr<StrongRootAllocatorUsize>) {
        self.__end.construct();
        self.m().__size = 0;
        _ = StrongRootAllocator::<__list_node<usize>>::from_usize(__a);
    }
}

impl __list_imp<JumpTablePatcher, allocator<JumpTablePatcher>> {
    #[inline]
    pub unsafe fn __create_node_usize_ref(
        &self,
        __prev: Ptr<__list_node_base<JumpTablePatcher>>,
        __next: Ptr<__list_node_base<JumpTablePatcher>>,
        __args: Ptr<Ptr<Isolate>>,
        __args_2: Ptr<usize>,
        __args_3: Ptr<i32>,
        __args_4: Ptr<usize>,
        __args_5: Ptr<usize>,
        __args_6: Ptr<Ptr<Mutex>>,
    ) -> Ptr<__list_node<JumpTablePatcher>> {
        rt::object!(
            guard = AllocationGuardJumpTablePatcher::construct(
                allocator::<__list_node<JumpTablePatcher>> { _empty: 0, _of: PhantomData },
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
        allocator_traits::construct_2(
            allocator::<__list_node<JumpTablePatcher>> { _empty: 0, _of: PhantomData },
            guard.__get().__get_value(),
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
            *__args_5,
            *__args_6,
        );
        guard.__release_ptr()
    }
}

impl __list_imp<JumpTableRunner, allocator<JumpTableRunner>> {
    #[inline]
    pub unsafe fn __create_node_usize(
        &self,
        __prev: Ptr<__list_node_base<JumpTableRunner>>,
        __next: Ptr<__list_node_base<JumpTableRunner>>,
        __args: Ptr<Ptr<Isolate>>,
        __args_2: Ptr<usize>,
        __args_3: Ptr<i32>,
    ) -> Ptr<__list_node<JumpTableRunner>> {
        rt::object!(
            guard = AllocationGuardJumpTableRunner::construct(
                allocator::<__list_node<JumpTableRunner>> { _empty: 0, _of: PhantomData },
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
        allocator_traits::construct_with_3_args_allocator_ref(
            allocator::<__list_node<JumpTableRunner>> { _empty: 0, _of: PhantomData },
            guard.__get().__get_value(),
            *__args,
            *__args_2,
            *__args_3,
        );
        guard.__release_ptr()
    }
}

impl list<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn construct_with_usize(&self, __a: Ptr<StrongRootAllocatorUsize>) {
        __list_imp::<usize, StrongRootAllocatorUsize>::construct_from_usize(self, __a);
    }
}

impl ListBasicBlockProfilerData {
    #[inline]
    pub unsafe fn back(&self) -> Ptr<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"list:840: libc++ Hardening assertion !empty() failed: list::back called on empty list\n".as_ptr()
                    as *mut i8
            )
        );
        self.__end.__prev.__as_node().__get_value()
    }
}

impl rt::Destroy for list<CopyableAny, allocator<CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<CopyableAny, allocator<CopyableAny>>) {
        list::<CopyableAny, allocator<CopyableAny>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for list<ElementOfImplCorpusType, allocator<usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<ElementOfImplCorpusType, allocator<usize>>) {
        list::<ElementOfImplCorpusType, allocator<usize>>::destroy::<allocator<__list_node<usize>>>(&*this)
    }
}

impl rt::Destroy for list<i32, allocator<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<i32, allocator<i32>>) { list::<i32, allocator<i32>>::destroy::<()>(&*this) }
}

impl rt::Destroy for list<TupleI8, allocator<TupleI8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<TupleI8, allocator<TupleI8>>) {
        list::<TupleI8, allocator<TupleI8>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for ListElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut ListElementOfImplCorpusType) { ListElementOfImplCorpusType::destroy::<()>(&*this) }
}

impl rt::Destroy for list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>) {
        list::<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for list<TupleU8ListU8, allocator<TupleU8ListU8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<TupleU8ListU8, allocator<TupleU8ListU8>>) {
        list::<TupleU8ListU8, allocator<TupleU8ListU8>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    ) {
        list::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for list<TupleI8Variant, allocator<TupleI8Variant>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<TupleI8Variant, allocator<TupleI8Variant>>) {
        list::<TupleI8Variant, allocator<TupleI8Variant>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    ) {
        list::<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>::destroy::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    ) {
        list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::destroy::<()>(
            &*this,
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
        list::<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>) {
        list::<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for list<VariantVariant, allocator<VariantVariant>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<VariantVariant, allocator<VariantVariant>>) {
        list::<VariantVariant, allocator<VariantVariant>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for list<usize, StrongRootAllocatorUsize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<usize, StrongRootAllocatorUsize>) {
        list::<usize, StrongRootAllocatorUsize>::destroy::<StrongRootAllocator<__list_node<usize>>>(&*this)
    }
}

impl rt::Destroy for list<JumpTablePatcher, allocator<JumpTablePatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<JumpTablePatcher, allocator<JumpTablePatcher>>) {
        list::<JumpTablePatcher, allocator<JumpTablePatcher>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for list<JumpTableRunner, allocator<JumpTableRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<JumpTableRunner, allocator<JumpTableRunner>>) {
        list::<JumpTableRunner, allocator<JumpTableRunner>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for list<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut list<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>) {
        list::<ThreadWithNewIsolate, allocator<ThreadWithNewIsolate>>::destroy::<()>(&*this)
    }
}

impl list<PairTask, allocator<PairTask>> {
    pub unsafe fn emplace_back_time_ticks(
        &self,
        __args: Ptr<unique_ptr<Task, default_delete<Task>>>,
        __args_2: Ptr<TimeTicks>,
    ) -> Ptr<PairTask> {
        let node = self.__create_node_time_ticks(
            /* prev = */ Ptr::null(),
            /* next = */ Ptr::null(),
            __args,
            __args_2,
        );
        let nl = node.__as_link();
        self.__link_nodes_at_back(nl, nl);
        self.m().__size = self.__size.wrapping_add(1);
        node.__get_value()
    }
}

impl list<JumpTablePatcher, allocator<JumpTablePatcher>> {
    pub unsafe fn emplace_back_usize_ref(
        &self,
        __args: Ptr<Ptr<Isolate>>,
        __args_2: Ptr<usize>,
        __args_3: Ptr<i32>,
        __args_4: Ptr<usize>,
        __args_5: Ptr<usize>,
        __args_6: Ptr<Ptr<Mutex>>,
    ) -> Ptr<JumpTablePatcher> {
        let node = self.__create_node_usize_ref(
            /* prev = */ Ptr::null(),
            /* next = */ Ptr::null(),
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
        );
        let nl = node.__as_link();
        self.__link_nodes_at_back(nl, nl);
        self.m().__size = self.__size.wrapping_add(1);
        node.__get_value()
    }
}
