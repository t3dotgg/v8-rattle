// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/stack
// What libv8.so has in another form than lib/stack.rs, or alone.

use super::*;
use crate::src::base::growing_circular_queue::Allocate;

impl<_Tp: Copy> stack<_Tp, deque<_Tp>> {
    #[inline]
    pub unsafe fn push_copy<const N: usize>(this: *mut Self, __v: *const _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        deque::<_Tp>::push_back_copy::<N>(&raw mut (*this).c, __v);
    }

    #[inline]
    pub unsafe fn push<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        deque::<_Tp>::push_back_move::<N>(&raw mut (*this).c, __v);
    }
}

impl<_Tp: Copy> stack<_Tp, ZoneDeque<_Tp>> {
    #[inline]
    pub unsafe fn push_copy<const N: usize>(this: *mut Self, __v: *const _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        RecyclingZoneAllocator<_Tp>: Allocate<_Tp>,
    {
        DequeRecyclingZoneAllocator::<_Tp>::push_back_copy::<N>(
            &raw mut (*this).c as *mut DequeRecyclingZoneAllocator<_Tp>,
            __v,
        );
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
        RecyclingZoneAllocator<_Tp>: Allocate<_Tp>,
    {
        DequeRecyclingZoneAllocator::<_Tp>::push_back::<N>(
            &raw mut (*this).c as *mut DequeRecyclingZoneAllocator<_Tp>,
            __v,
        );
    }

    #[inline]
    pub unsafe fn push_move_2<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        RecyclingZoneAllocator<_Tp>: Allocate<_Tp>,
    {
        DequeRecyclingZoneAllocator::<_Tp>::push_back_2::<N>(
            &raw mut (*this).c as *mut DequeRecyclingZoneAllocator<_Tp>,
            __v,
        );
    }
}
