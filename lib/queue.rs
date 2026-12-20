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

use crate::include::v8_maybe::Destroy;
use crate::include::v8_platform::{IdleTask, Task};
use crate::lib::algorithm::{SiftUpRarityStateEntry, push_heap};
use crate::lib::deque::{deque, swap};
use crate::lib::functional::less;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{ConstructAt, __allocator_destructor, allocator, default_delete, unique_ptr, unique_ptr_2};
use crate::lib::split_buffer::{SplitBufferAllocator, SplitBufferConstructTransaction, __split_buffer};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::maglev::maglev_known_node_aspects::{Begin, End};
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
use crate::src::wasm::function_compiler::WasmCompilationUnit;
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
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queue<_Tp, _Container> {
    pub c: _Container,
    pub _of: std::marker::PhantomData<_Tp>,
}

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
pub type QueuePendingAssessment =
    queue<pair<*const PendingAssessment, i32>, ZoneDeque<pair<*const PendingAssessment, i32>>>;

pub type QueueUsize = queue<pair<usize, usize>, deque<pair<usize, usize>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type QueueFn = queue<
    pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    deque<pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
>;

pub type QueueIdleTask =
    queue<unique_ptr<IdleTask, default_delete<IdleTask>>, deque<unique_ptr<IdleTask, default_delete<IdleTask>>>>;

impl<T: Copy> queue<unique_ptr<T, default_delete<T>>, deque<unique_ptr<T, default_delete<T>>>> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Delete<(), (), ()>,
    {
        deque::<unique_ptr<T, default_delete<T>>>::destroy_2::<64, 64>(&raw mut (*this).c);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut unique_ptr<T, default_delete<T>>)
    where
        SplitBufferConstructTransaction<
            *mut unique_ptr<T, default_delete<T>>,
            allocator<*mut unique_ptr<T, default_delete<T>>>,
            SplitBufferAllocator<*mut unique_ptr<T, default_delete<T>>>,
        >: rt::Destroy,
        SplitBufferAllocator<*mut unique_ptr<T, default_delete<T>>>: rt::Destroy,
        unique_ptr_2<
            *mut unique_ptr<T, default_delete<T>>,
            __allocator_destructor<allocator<unique_ptr<T, default_delete<T>>>>,
            unique_ptr<T, default_delete<T>>,
        >: rt::Destroy,
    {
        deque::<unique_ptr<T, default_delete<T>>>::push_back::<64>(&raw mut (*this).c, __v);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn pop(this: *mut Self)
    where
        T: Delete<(), (), ()>,
    {
        deque::<unique_ptr<T, default_delete<T>>>::pop_front_2::<64>(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __q: *mut Self) { swap::<T>(&raw mut (*this).c, &raw mut (*__q).c); }
}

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

impl<_Tp: Copy> queue<_Tp, deque<_Tp>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque::<_Tp>::new(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque::<_Tp>::empty(&raw const (*this).c) }

    #[inline]
    pub unsafe fn front<const N: usize>(this: *mut Self) -> *mut _Tp { deque::<_Tp>::front::<N>(&raw mut (*this).c) }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_move<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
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
    pub unsafe fn empty(this: *const Self) -> bool {
        DequeRecyclingZoneAllocator::<_Tp>::empty(&raw const (*this).c as *const DequeRecyclingZoneAllocator<_Tp>)
    }

    #[inline]
    pub unsafe fn push<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        DequeRecyclingZoneAllocator::<_Tp>::push_back::<N>(
            &raw mut (*this).c as *mut DequeRecyclingZoneAllocator<_Tp>,
            __v,
        );
    }

    #[inline]
    pub unsafe fn pop<const N: usize>(this: *mut Self) {
        DequeRecyclingZoneAllocator::<_Tp>::pop_front::<N>(&raw mut (*this).c as *mut DequeRecyclingZoneAllocator<_Tp>);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> queue<*mut T, ZoneDeque<*mut T>> {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut T {
        DequeRecyclingZoneAllocator::<*mut T>::front::<64>(
            &raw mut (*this).c as *mut DequeRecyclingZoneAllocator<*mut T>,
        )
    }

    #[inline]
    pub unsafe fn push_copy(this: *mut Self, __v: *const *mut T)
    where
        SplitBufferConstructTransaction<
            *mut *mut T,
            RecyclingZoneAllocator<*mut *mut T>,
            SplitBufferRecyclingZoneAllocator<*mut *mut T>,
        >: rt::Destroy,
        unique_ptr_2<*mut *mut T, __allocator_destructor<RecyclingZoneAllocator<*mut T>>, *mut T>: rt::Destroy,
    {
        DequeRecyclingZoneAllocator::<*mut T>::push_back_copy::<64>(
            &raw mut (*this).c as *mut DequeRecyclingZoneAllocator<*mut T>,
            __v,
        );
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
        deque::<pair<usize, usize>>::emplace_back_2::<T, _Args0>(&raw mut (*this).c, __args, __args_2)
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
    priority_queue<RarityStateEntry, vector<RarityStateEntry, allocator<RarityStateEntry>>, less<RarityStateEntry>>;

impl<_Tp: Copy, _Compare: Copy> priority_queue<_Tp, vector<_Tp, allocator<_Tp>>, _Compare> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<_Tp, allocator<_Tp>>::destroy(&raw mut (*this).c); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { c: vector::<_Tp, allocator<_Tp>>::new(), comp: rt::zeroed::<_Compare>(), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_move(this: *mut Self, __v: _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        __wrap_iter<*mut _Tp>: SiftUpRarityStateEntry<_Compare>,
    {
        vector::<_Tp, allocator<_Tp>>::push_back_move(&raw mut (*this).c, __v);
        push_heap::<__wrap_iter<*mut _Tp>, _Compare>(
            vector::<_Tp, allocator<_Tp>>::begin_mut(&raw mut (*this).c),
            vector::<_Tp, allocator<_Tp>>::end_mut(&raw mut (*this).c),
            (*this).comp,
        );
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
    priority_queue<*mut InliningTree, vector<*mut InliningTree, allocator<*mut InliningTree>>, TreeNodeOrdering>;

#[cfg(feature = "v8")]
pub type PriorityQueueDelayedEntry =
    priority_queue<DelayedEntry, vector<DelayedEntry, allocator<DelayedEntry>>, DelayedEntryCompare>;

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
        T: PopHeap<_Compare>,
        _Container: Begin<*mut _Container, T> + End<*mut _Container, T> + PopBack,
    {
        <T as PopHeap<_Compare>>::pop_heap(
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
        *mut _Tp: ConstructAt<usize, WasmCompilationUnit, *mut usize, *mut WasmCompilationUnit>,
        __wrap_iter<*mut _Tp>: SiftUpRarityStateEntry<less<_Tp>>,
    {
        vector::<_Tp, allocator<_Tp>>::emplace_back::<usize, WasmCompilationUnit, *mut usize, *mut WasmCompilationUnit>(
            &raw mut (*this).c,
            __args,
            __args_2,
        );
        push_heap::<__wrap_iter<*mut _Tp>, less<_Tp>>(
            vector::<_Tp, allocator<_Tp>>::begin_mut(&raw mut (*this).c),
            vector::<_Tp, allocator<_Tp>>::end_mut(&raw mut (*this).c),
            (*this).comp,
        );
    }
}

pub trait Empty: Sized {
    unsafe fn empty(this: *const Self) -> bool;
}

pub trait Front<_Tp>: Sized {
    unsafe fn front(this: *const Self) -> *const _Tp;
}

pub trait PopBack: Sized {
    unsafe fn pop_back(this: *mut Self);
}

pub trait PopHeap<_Compare>: Sized {
    unsafe fn pop_heap(__first: Self, __last: Self, __comp: _Compare);
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/queue.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
