// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/queue

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::algorithm::{PopHeap_2, SiftUp_3, push_heap};
use crate::lib::deque::{DequeUsize, deque, swap};
use crate::lib::functional::less;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    Construct, ConstructAt, Reset, UniquePtrIdleTask, UniquePtrTask, __allocator_destructor, allocator,
    allocator_traits, default_delete, unique_ptr, unique_ptr_2,
};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, SplitBufferPtrAllocator, __split_buffer};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::small_vector::{Begin, End};
use crate::src::zone::zone_containers::{Empty, Front, PopBack};
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::RarityStateEntry;
#[cfg(feature = "redline")]
use crate::lib::vector::VectorRarityStateEntry;
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::Block;
#[cfg(feature = "v8")]
use crate::lib::deque::DequeRecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::lib::memory::UniquePtrDelayedEventBase;
#[cfg(feature = "v8")]
use crate::lib::split_buffer::SplitBufferPtrRecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::lib::utility::PairFn_5;
#[cfg(feature = "v8")]
use crate::lib::vector::{
    VectorBigUnit, VectorDelayedEntry, VectorDeserializationUnit, VectorInliningTree, VectorNonblockingPriorityUnit,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::{DelayedEntry, DelayedEntryCompare};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::MaglevCallSiteInfo;
#[cfg(feature = "v8")]
use crate::src::wasm::function_compiler::WasmCompilationUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::{InliningTree, TreeNodeOrdering};
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::{BigUnit, NonblockingPriorityUnit};
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{ZoneDeque, ZoneDequePendingAssessment, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queue<_Tp, _Container> {
    pub c: _Container,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type QueueI32 = queue<i32, deque<i32>>;

impl<_Tp: Copy, _Container: Copy> queue<_Tp, _Container> {
    #[inline]
    pub unsafe fn destroy_2<const N: usize, const M: isize>(this: *mut Self)
    where
        _Container: Destroy<(), (), (), N, M, 0>,
    {
        <_Container as Destroy<(), (), (), N, M, 0>>::destroy(&raw mut (*this).c);
    }
}

#[cfg(feature = "v8")]
pub type QueuePendingAssessment = queue<pair<*const PendingAssessment, i32>, ZoneDequePendingAssessment>;

pub type QueueUsize = queue<pair<usize, usize>, DequeUsize>;

#[cfg(feature = "v8")]
pub type QueueFn = queue<PairFn_5, deque<PairFn_5>>;

pub type QueueIdleTask = queue<UniquePtrIdleTask, deque<UniquePtrIdleTask>>;

impl<T: Copy> queue<unique_ptr<T, default_delete<T>>, deque<unique_ptr<T, default_delete<T>>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        unique_ptr<T, default_delete<T>>: Reset<T, (), (), ()>,
    {
        deque::<unique_ptr<T, default_delete<T>>>::destroy_2::<64, 64>(&raw mut (*this).c);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_move(this: *mut Self, __v: *mut unique_ptr<T, default_delete<T>>)
    where
        SplitBufferConstructTransaction<
            *mut unique_ptr<T, default_delete<T>>,
            allocator<*mut unique_ptr<T, default_delete<T>>>,
            SplitBufferPtrAllocator<*mut unique_ptr<T, default_delete<T>>>,
        >: rt::Destroy,
        SplitBufferPtrAllocator<*mut unique_ptr<T, default_delete<T>>>: rt::Destroy,
        unique_ptr_2<
            *mut unique_ptr<T, default_delete<T>>,
            __allocator_destructor<allocator<unique_ptr<T, default_delete<T>>>>,
            unique_ptr<T, default_delete<T>>,
        >: rt::Destroy,
    {
        deque::<unique_ptr<T, default_delete<T>>>::push_back_move_move::<64>(&raw mut (*this).c, __v);
    }

    #[inline]
    pub unsafe fn pop_3(this: *mut Self)
    where
        unique_ptr<T, default_delete<T>>: Reset<T, (), (), ()>,
    {
        deque::<unique_ptr<T, default_delete<T>>>::pop_front_2::<64>(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __q: *mut Self) { swap::<T>(&raw mut (*this).c, &raw mut (*__q).c); }
}

pub type QueueTask = queue<UniquePtrTask, deque<UniquePtrTask>>;

#[cfg(feature = "v8")]
pub type QueueDelayedEventBase = queue<UniquePtrDelayedEventBase, deque<UniquePtrDelayedEventBase>>;

#[cfg(feature = "v8")]
pub type QueueDeserializationUnit = queue<VectorDeserializationUnit, deque<VectorDeserializationUnit>>;

#[cfg(feature = "v8")]
pub type QueueBasicBlock = queue<*mut BasicBlock, ZoneDeque<*mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type QueueNodePtrDeque = queue<*mut Node, deque<*mut Node>>;

#[cfg(feature = "v8")]
pub type QueueNodePtrZoneDeque = queue<*mut Node, ZoneDeque<*mut Node>>;

#[cfg(feature = "torque_base")]
pub type QueueBlock = queue<*mut Block, deque<*mut Block>>;

impl<_Tp: Copy> queue<_Tp, deque<_Tp>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque::<_Tp>::new(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque::<_Tp>::empty(&raw const (*this).c) }

    #[inline]
    pub unsafe fn front<const N: usize>(this: *mut Self) -> *mut _Tp { deque::<_Tp>::front::<N>(&raw mut (*this).c) }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_move_move_2<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferPtrAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferPtrAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        deque::<_Tp>::push_back_move::<N>(&raw mut (*this).c, __v);
    }

    #[inline]
    pub unsafe fn pop_2<const N: usize>(this: *mut Self) { deque::<_Tp>::pop_front::<N>(&raw mut (*this).c); }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> queue<_Tp, ZoneDeque<_Tp>> {
    #[inline]
    pub unsafe fn with_c(__c: *mut ZoneDeque<_Tp>) -> Self {
        Self { c: ZoneDeque::<_Tp>::new_move(__c), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn empty_2(this: *const Self) -> bool {
        DequeRecyclingZoneAllocator::<_Tp>::empty(&raw const (*this).c.base)
    }

    #[inline]
    pub unsafe fn push_move_move<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferPtrRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        DequeRecyclingZoneAllocator::<_Tp>::push_back_move::<N>(&raw mut (*this).c.base, __v);
    }

    #[inline]
    pub unsafe fn pop<const N: usize>(this: *mut Self) {
        DequeRecyclingZoneAllocator::<_Tp>::pop_front::<N>(&raw mut (*this).c.base);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> queue<*mut T, ZoneDeque<*mut T>> {
    #[inline]
    pub unsafe fn front_2(this: *mut Self) -> *mut *mut T {
        DequeRecyclingZoneAllocator::<*mut T>::front::<64>(&raw mut (*this).c.base)
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *const *mut T)
    where
        SplitBufferConstructTransaction<
            *mut *mut T,
            RecyclingZoneAllocator<*mut *mut T>,
            SplitBufferPtrRecyclingZoneAllocator<*mut *mut T>,
        >: rt::Destroy,
        unique_ptr_2<*mut *mut T, __allocator_destructor<RecyclingZoneAllocator<*mut T>>, *mut T>: rt::Destroy,
    {
        DequeRecyclingZoneAllocator::<*mut T>::push_back::<64>(&raw mut (*this).c.base, __v);
    }
}

impl QueueUsize {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace<T: Copy, _Args0: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut usize,
    ) -> *mut pair<usize, usize>
    where
        *mut pair<usize, usize>: ConstructAt<T, usize, _Args0, *mut usize>,
    {
        DequeUsize::emplace_back_2::<T, _Args0>(&raw mut (*this).c, __args, __args_2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct priority_queue<_Tp, _Container, _Compare> {
    pub c: _Container,
    pub comp: _Compare,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[cfg(feature = "redline")]
pub type PriorityQueueRarityStateEntry =
    priority_queue<RarityStateEntry, VectorRarityStateEntry, less<RarityStateEntry>>;

impl<_Tp: Copy, _Compare: Copy> priority_queue<_Tp, vector<_Tp, allocator<_Tp>>, _Compare> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<_Tp, allocator<_Tp>>::destroy(&raw mut (*this).c); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { c: vector::<_Tp, allocator<_Tp>>::new(), comp: rt::zeroed::<_Compare>(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn push_move(this: *mut Self, __v: _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        __wrap_iter<*mut _Tp>: SiftUp_3<_Compare>,
    {
        vector::<_Tp, allocator<_Tp>>::push_back_move_move(&raw mut (*this).c, __v);
        push_heap::<__wrap_iter<*mut _Tp>, _Compare>(
            vector::<_Tp, allocator<_Tp>>::begin(&raw mut (*this).c),
            vector::<_Tp, allocator<_Tp>>::end(&raw mut (*this).c),
            (*this).comp,
        );
    }
}

#[cfg(feature = "v8")]
pub type PriorityQueueMaglevCallSiteInfo =
    priority_queue<*mut MaglevCallSiteInfo, ZoneVector<*mut MaglevCallSiteInfo>, MaglevCallSiteInfoCompare>;

#[cfg(feature = "v8")]
pub type PriorityQueueBigUnit = priority_queue<BigUnit, VectorBigUnit, less<BigUnit>>;

#[cfg(feature = "v8")]
pub type PriorityQueueNonblockingPriorityUnit =
    priority_queue<NonblockingPriorityUnit, VectorNonblockingPriorityUnit, less<NonblockingPriorityUnit>>;

#[cfg(feature = "v8")]
pub type PriorityQueueInliningTree = priority_queue<*mut InliningTree, VectorInliningTree, TreeNodeOrdering>;

#[cfg(feature = "v8")]
pub type PriorityQueueDelayedEntry = priority_queue<DelayedEntry, VectorDelayedEntry, DelayedEntryCompare>;

impl<_Tp: Copy, _Container: Copy, _Compare: Copy> priority_queue<_Tp, _Container, _Compare> {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool
    where
        _Container: Empty,
    {
        <_Container as Empty>::empty(&raw const (*this).c)
    }

    #[inline]
    pub unsafe fn top(this: *const Self) -> *const _Tp
    where
        _Container: Front<_Tp>,
    {
        <_Container as Front<_Tp>>::front(&raw const (*this).c)
    }

    #[inline]
    pub unsafe fn pop<T: Copy>(this: *mut Self)
    where
        T: PopHeap_2<_Compare>,
        _Container: Begin<*mut _Container, T> + End<*mut _Container, T> + PopBack,
    {
        <T as PopHeap_2<_Compare>>::pop_heap(
            <_Container as Begin<*mut _Container, T>>::begin(&raw mut (*this).c),
            <_Container as End<*mut _Container, T>>::end(&raw mut (*this).c),
            (*this).comp,
        );
        <_Container as PopBack>::pop_back(&raw mut (*this).c);
    }
}

impl<_Tp: Copy> priority_queue<_Tp, vector<_Tp, allocator<_Tp>>, less<_Tp>> {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { vector::<_Tp, allocator<_Tp>>::size(&raw const (*this).c) }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: usize, __args_2: WasmCompilationUnit)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator_traits<allocator<_Tp>>:
            Construct<allocator<_Tp>, _Tp, usize, WasmCompilationUnit, *mut usize, *mut WasmCompilationUnit>,
        __wrap_iter<*mut _Tp>: SiftUp_3<less<_Tp>>,
    {
        vector::<_Tp, allocator<_Tp>>::emplace_back::<usize, WasmCompilationUnit, *mut usize, *mut WasmCompilationUnit>(
            &raw mut (*this).c,
            __args,
            __args_2,
        );
        push_heap::<__wrap_iter<*mut _Tp>, less<_Tp>>(
            vector::<_Tp, allocator<_Tp>>::begin(&raw mut (*this).c),
            vector::<_Tp, allocator<_Tp>>::end(&raw mut (*this).c),
            (*this).comp,
        );
    }
}
