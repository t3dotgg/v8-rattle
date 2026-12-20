// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/deque
// What libv8.so has in another form than lib/deque.rs, or alone.

use super::*;
use crate::lib::memory::DestroyAt;
use crate::lib::utility::PairFn_3;
use crate::src::base::growing_circular_queue::Allocate;

pub type DequeIteratorFn = __deque_iterator<
    PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *mut *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

impl<_Tp: Copy> deque<_Tp> {
    #[inline]
    pub unsafe fn destroy_2<const N: usize, const M: isize>(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::clear::<N, M>(this);
        let mut i = __split_buffer_pointer_layout::begin_mut(&raw mut (*this).__map.base);
        let e = __split_buffer_pointer_layout::end(&raw mut (*this).__map.base);
        while i != e {
            allocator_traits::deallocate(Self::__alloc(this), *i, N);
            i = i.add(1);
        }
        SplitBufferAllocator::destroy(&raw mut (*this).__map);
    }

    pub unsafe fn push_back_copy<const N: usize>(this: *mut Self, __v: *const _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref(*a, Self::end_mut::<N>(this).deref(), *__v);
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn push_back_move<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref(*a, Self::end_mut::<N>(this).deref(), *__v);
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn push_back<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
            *a,
            Self::end_mut::<N>(this).deref(),
            __v,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn push_back_move_2<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_2(*a, Self::end_mut::<N>(this).deref(), __v);
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn emplace_back<const N: usize>(this: *mut Self) -> *mut _Tp
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
        allocator_traits<allocator<_Tp>>: Construct<allocator<_Tp>, _Tp>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        <allocator_traits<allocator<_Tp>> as Construct<allocator<_Tp>, _Tp>>::construct(
            *a,
            Self::end_mut::<N>(this).deref(),
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
        (*__deque_iterator::dec::<N>(&mut Self::end_mut::<N>(this))).deref()
    }

    /// Create back capacity for one block of elements.
    /// Strong guarantee.  Either do it or don't touch anything.
    pub unsafe fn __add_back_capacity<const N: usize>(this: *mut Self)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        allocator<_Tp>: Allocate<_Tp>,
    {
        let a = Self::__alloc(this);
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if Self::__front_spare(this) >= N {
            (*this).__start = (*this).__start.wrapping_sub(N);
            let mut pt = *SplitBufferAllocator::front(&raw mut (*this).__map);
            SplitBufferAllocator::pop_front(&raw mut (*this).__map);
            SplitBufferAllocator::emplace_back(&raw mut (*this).__map, &raw mut pt);
        } else if __split_buffer_pointer_layout::size(&raw const (*this).__map.base)
            < __split_buffer_pointer_layout::capacity(&raw const (*this).__map.base)
        {
            // we can put the new buffer into the map, but don't shift things around
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout::__back_spare(&raw const (*this).__map.base) != 0 {
                SplitBufferAllocator::emplace_back(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<allocator<_Tp>>::allocate::<_Tp>(a, N),
                );
            } else {
                SplitBufferAllocator::emplace_front(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<allocator<_Tp>>::allocate::<_Tp>(a, N),
                );
                // Done allocating, reorder capacity
                let mut pt = *SplitBufferAllocator::front(&raw mut (*this).__map);
                SplitBufferAllocator::pop_front(&raw mut (*this).__map);
                SplitBufferAllocator::emplace_back(&raw mut (*this).__map, &raw mut pt);
            }
        } else {
            rt::scoped!(
                SplitBufferAllocator<*mut _Tp>,
                buf = SplitBufferAllocator::with_cap(
                    2usize.wrapping_mul(__split_buffer_pointer_layout::capacity(&raw const (*this).__map.base)).max(1),
                    __split_buffer_pointer_layout::size(&raw const (*this).__map.base),
                    *__split_buffer_pointer_layout::__get_allocator(&raw mut (*this).__map.base)
                )
            );
            rt::scoped!(
                unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>,
                hold = unique_ptr_2::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::with_ptr_move(
                    allocator_traits::<allocator<_Tp>>::allocate::<_Tp>(a, N),
                    __allocator_destructor::new(a, N)
                )
            );
            SplitBufferAllocator::emplace_back(&raw mut buf, &mut unique_ptr_2::get(&raw const hold));
            unique_ptr_2::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout::end(&raw mut (*this).__map.base);
            while i != __split_buffer_pointer_layout::begin_mut(&raw mut (*this).__map.base) {
                i = i.sub(1);
                SplitBufferAllocator::emplace_front(&raw mut buf, i);
            }
            SplitBufferAllocator::__swap_without_allocator(&raw mut (*this).__map, &raw mut buf);
        }
    }

    pub unsafe fn pop_front_2<const N: usize>(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        allocator_traits::<allocator<_Tp>>::destroy::<_, (), 0>(
            *a,
            (*__split_buffer_pointer_layout::begin_mut(&raw mut (*this).__map.base).add((*this).__start / N))
                .add((*this).__start % N),
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_sub(1);
        (*this).__start = (*this).__start.wrapping_add(1);
        Self::__maybe_remove_front_spare::<N>(this, true);
    }

    #[inline]
    pub unsafe fn clear<const N: usize, const M: isize>(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        let a = Self::__alloc(this);
        let mut i = Self::begin_mut::<N>(this);
        let e = Self::end_mut::<N>(this);
        while !eq(i, e) {
            allocator_traits::<allocator<_Tp>>::destroy::<_, (), 0>(*a, i.deref());
            __deque_iterator::<_Tp, *mut _Tp, *mut *mut _Tp>::inc::<M>(&raw mut i);
        }
        *Self::__size_mut(this) = 0;
        while __split_buffer_pointer_layout::size(&raw const (*this).__map.base) > 2 {
            allocator_traits::deallocate(a, *SplitBufferAllocator::front(&raw mut (*this).__map), N);
            SplitBufferAllocator::pop_front(&raw mut (*this).__map);
        }
        match __split_buffer_pointer_layout::size(&raw const (*this).__map.base) {
            1 => {
                (*this).__start = (M / 2) as usize;
            }
            2 => {
                (*this).__start = N;
            }
            _ => {}
        }
    }
}

impl<_Tp: Copy> DequeRecyclingZoneAllocator<_Tp> {
    pub unsafe fn push_back_copy<const N: usize>(this: *mut Self, __v: *const _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        RecyclingZoneAllocator<_Tp>: Allocate<_Tp>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_with_arg_ref(
            a,
            Self::end_mut::<N>(this).deref(),
            *__v,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn push_back<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        RecyclingZoneAllocator<_Tp>: Allocate<_Tp>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_with_arg_ref(
            a,
            Self::end_mut::<N>(this).deref(),
            *__v,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn push_back_2<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        RecyclingZoneAllocator<_Tp>: Allocate<_Tp>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_with_arg_ref_2(
            a,
            Self::end_mut::<N>(this).deref(),
            __v,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn emplace_back_snapshot_table_entry<const N: usize>(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        RecyclingZoneAllocator<_Tp>: Allocate<_Tp>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_with_arg_ref(
            a,
            Self::end_mut::<N>(this).deref(),
            *__args,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
        (*__deque_iterator::dec::<N>(&mut Self::end_mut::<N>(this))).deref()
    }

    pub unsafe fn emplace_back_snapshot_table_entry_2<const N: usize>(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        RecyclingZoneAllocator<_Tp>: Allocate<_Tp>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_with_arg_ref_2(
            a,
            Self::end_mut::<N>(this).deref(),
            __args,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
        (*__deque_iterator::dec::<N>(&mut Self::end_mut::<N>(this))).deref()
    }

    pub unsafe fn __add_back_capacity<const N: usize>(this: *mut Self)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
        RecyclingZoneAllocator<_Tp>: Allocate<_Tp>,
    {
        let a = Self::__alloc(this);
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if Self::__front_spare(this) >= N {
            (*this).__start = (*this).__start.wrapping_sub(N);
            let mut pt = *SplitBufferRecyclingZoneAllocator::front(&raw mut (*this).__map);
            SplitBufferRecyclingZoneAllocator::pop_front(&raw mut (*this).__map);
            SplitBufferRecyclingZoneAllocator::emplace_back(&raw mut (*this).__map, &raw mut pt);
        } else if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::size(&raw const (*this).__map.base)
            < SplitBufferPointerLayoutPtrRecyclingZoneAllocator::capacity(&raw const (*this).__map.base)
        {
            // we can put the new buffer into the map, but don't shift things around
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::__back_spare(&raw const (*this).__map.base) != 0 {
                SplitBufferRecyclingZoneAllocator::emplace_back(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<RecyclingZoneAllocator<_Tp>>::allocate::<_Tp>(a, N),
                );
            } else {
                SplitBufferRecyclingZoneAllocator::emplace_front(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<RecyclingZoneAllocator<_Tp>>::allocate::<_Tp>(a, N),
                );
                // Done allocating, reorder capacity
                let mut pt = *SplitBufferRecyclingZoneAllocator::front(&raw mut (*this).__map);
                SplitBufferRecyclingZoneAllocator::pop_front(&raw mut (*this).__map);
                SplitBufferRecyclingZoneAllocator::emplace_back(&raw mut (*this).__map, &raw mut pt);
            }
        } else {
            rt::scoped!(
                SplitBufferRecyclingZoneAllocator<*mut _Tp>,
                buf = SplitBufferRecyclingZoneAllocator::with_cap(
                    2usize
                        .wrapping_mul(SplitBufferPointerLayoutPtrRecyclingZoneAllocator::capacity(
                            &raw const (*this).__map.base
                        ))
                        .max(1),
                    SplitBufferPointerLayoutPtrRecyclingZoneAllocator::size(&raw const (*this).__map.base),
                    *SplitBufferPointerLayoutPtrRecyclingZoneAllocator::__get_allocator(&raw mut (*this).__map.base)
                )
            );
            rt::scoped!(
                unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>,
                hold =
                    unique_ptr_2::<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>::with_ptr_move(
                        allocator_traits::<RecyclingZoneAllocator<_Tp>>::allocate::<_Tp>(a, N),
                        __allocator_destructor::new(a, N)
                    )
            );
            SplitBufferRecyclingZoneAllocator::emplace_back(&raw mut buf, &mut unique_ptr_2::get(&raw const hold));
            unique_ptr_2::release(&raw mut hold);
            let mut i = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::end(&raw mut (*this).__map.base);
            while i != SplitBufferPointerLayoutPtrRecyclingZoneAllocator::begin_mut(&raw mut (*this).__map.base) {
                i = i.sub(1);
                SplitBufferRecyclingZoneAllocator::emplace_front(&raw mut buf, i);
            }
            SplitBufferRecyclingZoneAllocator::__swap_without_allocator(&raw mut (*this).__map, &raw mut buf);
        }
    }
}

impl<_Tp: Copy, const N: usize> PushBack<*mut _Tp, N> for deque<_Tp>
where
    SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
    SplitBufferAllocator<*mut _Tp>: rt::Destroy,
    unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    allocator<_Tp>: Allocate<_Tp>,
{
    #[inline(always)]
    unsafe fn push_back(this: *mut Self, __v: *mut _Tp) { deque::<_Tp>::push_back_move_2::<N>(this, __v) }
}
