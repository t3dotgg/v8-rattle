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

use crate::imports::__libcpp_verbose_abort;
use crate::lib::deque::{DequeIteratorString_2, deque, eq};
use crate::lib::memory::{AllocatorTraitsStringBasicString, allocator, allocator_traits};
use crate::lib::split_buffer::{SplitBufferPtrAllocator, __split_buffer_pointer_layout};
use crate::lib::string::basic_string;
use crate::src::torque::cfg::Block;

impl deque<basic_string<i8>> {
    // iterators:

    #[inline]
    pub unsafe fn begin_string(this: *mut Self) -> DequeIteratorString_2 {
        let mp: *mut *mut basic_string<i8> =
            __split_buffer_pointer_layout::<*mut basic_string<i8>>::begin(&raw mut (*this).__map.base)
                .add((*this).__start / 21);
        DequeIteratorString_2::with_m(
            mp,
            if __split_buffer_pointer_layout::<*mut basic_string<i8>>::empty(&raw const (*this).__map.base) {
                std::ptr::null_mut::<basic_string<i8>>()
            } else {
                (*mp).add((*this).__start % 21)
            },
        )
    }

    #[inline]
    pub unsafe fn __maybe_remove_back_spare_string(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks::<21>(this) >= 2 || (!__keep_one && Self::__back_spare_blocks::<21>(this) != 0) {
            AllocatorTraitsStringBasicString::deallocate_allocator_ref(
                Self::__alloc(this),
                *__split_buffer_pointer_layout::<*mut basic_string<i8>>::back(&raw mut (*this).__map.base),
                21,
            );
            SplitBufferPtrAllocator::<*mut basic_string<i8>>::pop_back(&raw mut (*this).__map);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn back_string(this: *mut Self) -> *mut basic_string<i8> {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start).wrapping_sub(1);
        (*__split_buffer_pointer_layout::<*mut basic_string<i8>>::begin(&raw mut (*this).__map.base).add(p / 21))
            .add(p % 21)
    }

    pub unsafe fn push_back_move_string(this: *mut Self, __v: *mut basic_string<i8>) {
        let a: *mut allocator<basic_string<i8>> = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__add_back_capacity_2::<21>(this);
        }
        // __back_spare() >= 1
        AllocatorTraitsStringBasicString::construct_allocator_ref_10::<basic_string<i8>, *mut basic_string<i8>>(
            *a,
            Self::end_2::<21>(this).deref(),
            __v,
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn pop_back_string(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a: *mut allocator<basic_string<i8>> = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start).wrapping_sub(1);
        AllocatorTraitsStringBasicString::destroy::<basic_string<i8>, (), (), 0>(
            *a,
            (*__split_buffer_pointer_layout::<*mut basic_string<i8>>::begin(&raw mut (*this).__map.base).add(p / 21))
                .add(p % 21),
        );
        let p_2 = Self::__size(this);
        *p_2 = (*p_2).wrapping_sub(1);
        Self::__maybe_remove_back_spare_string(this, true);
    }

    #[inline]
    pub unsafe fn clear_string(this: *mut Self) {
        let a: *mut allocator<basic_string<i8>> = Self::__alloc(this);
        let mut i: DequeIteratorString_2 = Self::begin_string(this);
        let e: DequeIteratorString_2 = Self::end_2::<21>(this);
        while !eq::<basic_string<i8>>(i, e) {
            AllocatorTraitsStringBasicString::destroy::<basic_string<i8>, (), (), 0>(*a, i.deref());
            DequeIteratorString_2::inc::<21>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout::<*mut basic_string<i8>>::size(&raw const (*this).__map.base) > 2 {
            AllocatorTraitsStringBasicString::deallocate_allocator_ref(
                a,
                *SplitBufferPtrAllocator::<*mut basic_string<i8>>::front(&raw mut (*this).__map),
                21,
            );
            SplitBufferPtrAllocator::<*mut basic_string<i8>>::pop_front(&raw mut (*this).__map);
        }
        match __split_buffer_pointer_layout::<*mut basic_string<i8>>::size(&raw const (*this).__map.base) {
            1 => {
                (*this).__start = (21isize / 2) as usize;
            }
            2 => {
                (*this).__start = 21;
            }
            _ => {}
        }
    }
}

impl deque<*mut Block> {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare_block(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks::<64>(this) >= 2 || (!__keep_one && Self::__front_spare_blocks::<64>(this) != 0) {
            allocator_traits::<allocator<*mut Block>>::deallocate_allocator_ref(
                Self::__alloc(this),
                *SplitBufferPtrAllocator::<*mut *mut Block>::front(&raw mut (*this).__map),
                64,
            );
            SplitBufferPtrAllocator::<*mut *mut Block>::pop_front(&raw mut (*this).__map);
            (*this).__start = (*this).__start.wrapping_sub(64);
            return true;
        }
        false
    }

    pub unsafe fn push_back_block(this: *mut Self, __v: *const *mut Block) {
        let a: *mut allocator<*mut Block> = Self::__alloc(this);
        if Self::__back_spare::<64>(this) == 0 {
            Self::__add_back_capacity_2::<64>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<*mut Block>>::construct_allocator_ref_8::<*mut Block>(
            *a,
            Self::end_2::<64>(this).deref(),
            *__v,
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn pop_front_block(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_sub(1);
        (*this).__start = (*this).__start.wrapping_add(1);
        Self::__maybe_remove_front_spare_block(this, true);
    }

    #[inline]
    pub unsafe fn clear_block(this: *mut Self) {
        let a: *mut allocator<*mut Block> = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout::<*mut *mut Block>::size(&raw const (*this).__map.base) > 2 {
            allocator_traits::<allocator<*mut Block>>::deallocate_allocator_ref(
                a,
                *SplitBufferPtrAllocator::<*mut *mut Block>::front(&raw mut (*this).__map),
                64,
            );
            SplitBufferPtrAllocator::<*mut *mut Block>::pop_front(&raw mut (*this).__map);
        }
        match __split_buffer_pointer_layout::<*mut *mut Block>::size(&raw const (*this).__map.base) {
            1 => {
                (*this).__start = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start = 64;
            }
            _ => {}
        }
    }
}

impl rt::Destroy for deque<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque<basic_string<i8>>) { deque::<basic_string<i8>>::destroy_3::<21>(this) }
}

impl rt::Destroy for deque<*mut Block> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque<*mut Block>) { deque::<*mut Block>::destroy_3::<64>(this) }
}
