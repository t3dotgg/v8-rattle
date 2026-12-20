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
// What libv8.so has in another form than lib/queue.rs, or alone.

use super::*;
use crate::lib::memory::Call_2;
use crate::lib::utility::PairFn_3;
use crate::src::base::growing_circular_queue::Allocate;

pub type QueueFn = queue<
    PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    deque<PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
>;

impl<T: Copy> queue<unique_ptr<T, default_delete<T>>, deque<unique_ptr<T, default_delete<T>>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        default_delete<T>: Call_2<*mut T, (), (), ()>,
    {
        deque::destroy_2::<64, 64>(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self)
    where
        default_delete<T>: Call_2<*mut T, (), (), ()>,
    {
        deque::pop_front_2::<64>(&raw mut (*this).c);
    }
}

impl<_Tp: Copy> queue<_Tp, deque<_Tp>> {
    #[inline]
    pub unsafe fn push_move<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        deque::<_Tp>::push_back_move::<N>(&raw mut (*this).c, __v);
    }
}

impl<_Tp: Copy> queue<_Tp, ZoneDeque<_Tp>> {
    #[inline]
    pub unsafe fn push<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        RecyclingZoneAllocator<_Tp>: Allocate<_Tp>,
    {
        DequeRecyclingZoneAllocator::<_Tp>::push_back::<N>(
            &raw mut (*this).c as *mut DequeRecyclingZoneAllocator<_Tp>,
            __v,
        );
    }
}

impl<_Tp: Copy, _Compare: Copy> priority_queue<_Tp, vector<_Tp, allocator<_Tp>>, _Compare> {
    #[inline]
    pub unsafe fn push_move(this: *mut Self, __v: _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        __wrap_iter<*mut _Tp>: SiftUpRarityStateEntry<_Compare>,
    {
        vector::<_Tp, allocator<_Tp>>::push_back(&raw mut (*this).c, __v);
        push_heap(vector::begin_mut(&raw mut (*this).c), vector::end_mut(&raw mut (*this).c), (*this).comp);
    }
}

impl<_Tp: Copy> priority_queue<_Tp, vector<_Tp, allocator<_Tp>>, less<_Tp>> {
    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: usize, __args_2: WasmCompilationUnit)
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAt<usize, WasmCompilationUnit, *mut usize, *mut WasmCompilationUnit>,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: Lt,
    {
        vector::<_Tp, allocator<_Tp>>::emplace_back_with_2_args::<
            *mut usize,
            *mut WasmCompilationUnit,
            usize,
            WasmCompilationUnit,
        >(&raw mut (*this).c, __args, __args_2);
        push_heap(vector::begin_mut(&raw mut (*this).c), vector::end_mut(&raw mut (*this).c), (*this).comp);
    }
}
