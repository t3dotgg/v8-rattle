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

use std::marker::PhantomData;
use crate::include::v8_platform::{IdleTask, Task};
use crate::lib::algorithm::{PopHeapRarityStateEntry, SiftUpRarityStateEntry, pop_heap, push_heap};
use crate::lib::deque::{deque, swap};
use crate::lib::functional::less;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    ConstructAtChunkSourceChunk, DestroyAt, __allocator_destructor, allocator, default_delete, unique_ptr, unique_ptr_2,
};
use crate::lib::split_buffer::{SplitBufferAllocator, SplitBufferConstructTransaction, __split_buffer};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::iterator::New;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::RarityStateEntry;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::lib::deque::DequeRecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::lib::split_buffer::SplitBufferRecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::{DelayedEntry, DelayedEntryCompare};
#[cfg(feature = "v8")]
use crate::src::logging::metrics::DelayedEventBase;
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::{InliningTree, TreeNodeOrdering};
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::{BigUnit, NonblockingPriorityUnit};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::DeserializationUnit;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneDeque;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queue<_Tp, _Container> {
    pub c: _Container,
    pub _of: PhantomData<_Tp>,
}

impl<_Tp: Copy> queue<_Tp, deque<_Tp>> {
    #[inline]
    pub unsafe fn destroy_2<const N: usize, const M: isize>(&self) { self.c.destroy::<N, M>(); }

    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(&self)
    where
        Ptr<_Tp>: DestroyAt<()>,
    {
        self.c.destroy_2::<N, M>();
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.c.empty() }

    #[inline]
    pub unsafe fn front<const N: usize>(&self) -> Ptr<_Tp> { self.c.front::<N>() }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_move<const N: usize>(&self, __v: Ptr<_Tp>)
    where
        SplitBufferConstructTransaction<Ptr<_Tp>, allocator<Ptr<_Tp>>, SplitBufferAllocator<Ptr<_Tp>>>: rt::Destroy,
        SplitBufferAllocator<Ptr<_Tp>>: rt::Destroy,
        unique_ptr_2<Ptr<_Tp>, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        Ptr<Ptr<_Tp>>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<Ptr<_Tp>>, 0, 0, false>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false>,
    {
        self.c.push_back_move::<N>(__v);
    }

    #[inline]
    pub unsafe fn pop_2<const N: usize>(&self) { self.c.pop_front_2::<N>(); }

    #[inline]
    pub unsafe fn pop<const N: usize>(&self)
    where
        Ptr<_Tp>: DestroyAt<()>,
    {
        self.c.pop_front::<N>();
    }
}

#[cfg(feature = "v8")]
pub type QueuePendingAssessment =
    queue<pair<Ptr<PendingAssessment>, i32>, ZoneDeque<pair<Ptr<PendingAssessment>, i32>>>;

#[cfg(feature = "v8")]
impl<_Tp: Copy> queue<_Tp, ZoneDeque<_Tp>> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(&self) { self.c.destroy::<N, M>(); }

    #[inline]
    pub unsafe fn with_move(__c: Ptr<ZoneDeque<_Tp>>) -> Self { Self { c: ZoneDeque::new_move(__c), _of: PhantomData } }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.c.empty() }
}

pub type QueueUsize = queue<pair<usize, usize>, deque<pair<usize, usize>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type QueueFn = queue<
    pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>,
    deque<pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>>,
>;

pub type QueueIdleTask =
    queue<unique_ptr<IdleTask, default_delete<IdleTask>>, deque<unique_ptr<IdleTask, default_delete<IdleTask>>>>;

pub type QueueTask = queue<unique_ptr<Task, default_delete<Task>>, deque<unique_ptr<Task, default_delete<Task>>>>;

#[cfg(feature = "v8")]
pub type QueueDelayedEventBase = queue<
    unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>,
    deque<unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>>,
>;

#[cfg(feature = "v8")]
pub type QueueDeserializationUnit = queue<
    vector<DeserializationUnit, allocator<DeserializationUnit>>,
    deque<vector<DeserializationUnit, allocator<DeserializationUnit>>>,
>;

#[cfg(feature = "v8")]
impl<T: Copy> queue<Ptr<T>, ZoneDeque<Ptr<T>>> {
    #[inline]
    pub unsafe fn front(&self) -> Ptr<Ptr<T>> { self.c.front::<64>() }

    #[inline]
    pub unsafe fn push_copy(&self, __v: Ptr<Ptr<T>>)
    where
        SplitBufferConstructTransaction<
            Ptr<Ptr<T>>,
            RecyclingZoneAllocator<Ptr<Ptr<T>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<Ptr<T>>>,
        >: rt::Destroy,
        unique_ptr_2<Ptr<Ptr<T>>, __allocator_destructor<RecyclingZoneAllocator<Ptr<T>>>, Ptr<T>>: rt::Destroy,
        Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<Ptr<T>>, 0, 0, false>,
    {
        DequeRecyclingZoneAllocator::<Ptr<T>>::push_back_copy::<64>(&self.c, __v);
    }

    #[inline]
    pub unsafe fn pop(&self) { self.c.pop_front::<64>(); }
}

impl<T: Copy> queue<unique_ptr<T, default_delete<T>>, deque<unique_ptr<T, default_delete<T>>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push(&self, __v: Ptr<unique_ptr<T, default_delete<T>>>)
    where
        SplitBufferConstructTransaction<
            Ptr<unique_ptr<T, default_delete<T>>>,
            allocator<Ptr<unique_ptr<T, default_delete<T>>>>,
            SplitBufferAllocator<Ptr<unique_ptr<T, default_delete<T>>>>,
        >: rt::Destroy,
        SplitBufferAllocator<Ptr<unique_ptr<T, default_delete<T>>>>: rt::Destroy,
        unique_ptr_2<
            Ptr<unique_ptr<T, default_delete<T>>>,
            __allocator_destructor<allocator<unique_ptr<T, default_delete<T>>>>,
            unique_ptr<T, default_delete<T>>,
        >: rt::Destroy,
        Ptr<unique_ptr<T, default_delete<T>>>: ConstructAtChunkSourceChunk<
                Ptr<unique_ptr<T, default_delete<T>>>,
                unique_ptr<T, default_delete<T>>,
                0,
                0,
                false,
            >,
    {
        deque::<unique_ptr<T, default_delete<T>>>::push_back::<64>(&self.c, __v);
    }

    #[inline]
    pub unsafe fn swap(&self, __q: Ptr<Self>) { swap(self.c.p(), __q.c.p()); }
}

impl QueueUsize {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace<_Args0: Copy, T: Copy>(&self, __args: Ptr<T>, __args_2: Ptr<usize>) -> Ptr<pair<usize, usize>>
    where
        pair<usize, usize>: New<T, usize, _Args0, Ptr<usize>>,
    {
        self.c.emplace_back_usize::<_Args0, _>(__args, __args_2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct priority_queue<_Tp, _Container, _Compare> {
    pub c: _Container,
    pub comp: _Compare,
    pub _of: PhantomData<_Tp>,
}

#[cfg(feature = "redline")]
pub type PriorityQueueRarityStateEntry =
    priority_queue<RarityStateEntry, vector<RarityStateEntry, allocator<RarityStateEntry>>, less<RarityStateEntry>>;

impl<_Tp: Copy, _Compare: Copy> priority_queue<_Tp, vector<_Tp, allocator<_Tp>>, _Compare> {
    #[inline]
    pub unsafe fn destroy(&self) { self.c.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self { Self { c: vector::new(), comp: rt::zeroed::<_Compare>(), _of: PhantomData } }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.c.empty() }

    #[inline]
    pub unsafe fn top(&self) -> Ptr<_Tp> { self.c.front() }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_move(&self, __v: _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false>,
        __wrap_iter<Ptr<_Tp>>: SiftUpRarityStateEntry<_Compare>,
    {
        self.c.push_back_move(__v);
        push_heap(self.c.begin_mut(), self.c.end_mut(), self.comp);
    }

    #[inline]
    pub unsafe fn pop(&self)
    where
        __wrap_iter<Ptr<_Tp>>: PopHeapRarityStateEntry<_Compare>,
    {
        pop_heap(self.c.begin_mut(), self.c.end_mut(), self.comp);
        self.c.pop_back();
    }
}

#[cfg(feature = "v8")]
pub type PriorityQueueBigUnit = priority_queue<BigUnit, vector<BigUnit, allocator<BigUnit>>, less<BigUnit>>;

#[cfg(feature = "v8")]
pub type PriorityQueueNonblockingPriorityUnit = priority_queue<
    NonblockingPriorityUnit,
    vector<NonblockingPriorityUnit, allocator<NonblockingPriorityUnit>>,
    less<NonblockingPriorityUnit>,
>;

#[cfg(feature = "v8")]
pub type PriorityQueueInliningTree =
    priority_queue<Ptr<InliningTree>, vector<Ptr<InliningTree>, allocator<Ptr<InliningTree>>>, TreeNodeOrdering>;

#[cfg(feature = "v8")]
pub type PriorityQueueDelayedEntry =
    priority_queue<DelayedEntry, vector<DelayedEntry, allocator<DelayedEntry>>, DelayedEntryCompare>;

impl<_Tp: Copy> priority_queue<_Tp, vector<_Tp, allocator<_Tp>>, less<_Tp>> {
    #[inline]
    pub unsafe fn size(&self) -> usize { self.c.size() }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/queue.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
