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
use crate::lib::deque::{__deque_iterator, deque, eq};
use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::split_buffer::{SplitBufferAllocator, __split_buffer_pointer_layout};
use crate::lib::string::string;
use crate::src::torque::cfg::Block;

impl deque<string> {
    // iterators:

    #[inline]
    pub unsafe fn begin_mut_string(this: *mut Self) -> __deque_iterator<string, *mut string, *mut *mut string> {
        let mp: *mut *mut string = __split_buffer_pointer_layout::<*mut string>::begin_mut(&raw mut (*this).__map.base)
            .add((*this).__start / 21);
        __deque_iterator::with_m(
            mp,
            if __split_buffer_pointer_layout::<*mut string>::empty(&raw const (*this).__map.base) {
                std::ptr::null_mut::<string>()
            } else {
                (*mp).add((*this).__start % 21)
            },
        )
    }

    #[inline]
    pub unsafe fn __maybe_remove_back_spare_string(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks::<21>(this) >= 2 || (!__keep_one && Self::__back_spare_blocks::<21>(this) != 0) {
            allocator_traits::<allocator<string>>::deallocate_allocator(
                Self::__alloc(this),
                *__split_buffer_pointer_layout::<*mut string>::back(&raw mut (*this).__map.base),
                21,
            );
            SplitBufferAllocator::<*mut string>::pop_back(&raw mut (*this).__map);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn back_mut_string(this: *mut Self) -> *mut string {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start).wrapping_sub(1);
        (*__split_buffer_pointer_layout::<*mut string>::begin_mut(&raw mut (*this).__map.base).add(p / 21)).add(p % 21)
    }

    pub unsafe fn push_back_string(this: *mut Self, __v: *mut string) {
        let a: *mut allocator<string> = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__add_back_capacity_2::<21>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<string>>::construct_allocator_7::<string, *mut string>(
            *a,
            Self::end_mut_2::<21>(this).deref(),
            __v,
        );
        let p = Self::__size_mut(this);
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
        let a: *mut allocator<string> = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start).wrapping_sub(1);
        allocator_traits::<allocator<string>>::destroy::<string, (), (), 0>(
            *a,
            (*__split_buffer_pointer_layout::<*mut string>::begin_mut(&raw mut (*this).__map.base).add(p / 21))
                .add(p % 21),
        );
        let p_2 = Self::__size_mut(this);
        *p_2 = (*p_2).wrapping_sub(1);
        Self::__maybe_remove_back_spare_string(this, true);
    }

    #[inline]
    pub unsafe fn clear_string(this: *mut Self) {
        let a: *mut allocator<string> = Self::__alloc(this);
        let mut i: __deque_iterator<string, *mut string, *mut *mut string> = Self::begin_mut_string(this);
        let e: __deque_iterator<string, *mut string, *mut *mut string> = Self::end_mut_2::<21>(this);
        while !eq::<string>(i, e) {
            allocator_traits::<allocator<string>>::destroy::<string, (), (), 0>(*a, i.deref());
            __deque_iterator::<string, *mut string, *mut *mut string>::inc::<21>(&raw mut i);
        }
        *Self::__size_mut(this) = 0;
        while __split_buffer_pointer_layout::<*mut string>::size(&raw const (*this).__map.base) > 2 {
            allocator_traits::<allocator<string>>::deallocate_allocator(
                a,
                *SplitBufferAllocator::<*mut string>::front(&raw mut (*this).__map),
                21,
            );
            SplitBufferAllocator::<*mut string>::pop_front(&raw mut (*this).__map);
        }
        match __split_buffer_pointer_layout::<*mut string>::size(&raw const (*this).__map.base) {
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
            allocator_traits::<allocator<*mut Block>>::deallocate_allocator(
                Self::__alloc(this),
                *SplitBufferAllocator::<*mut *mut Block>::front(&raw mut (*this).__map),
                64,
            );
            SplitBufferAllocator::<*mut *mut Block>::pop_front(&raw mut (*this).__map);
            (*this).__start = (*this).__start.wrapping_sub(64);
            return true;
        }
        false
    }

    pub unsafe fn push_back_copy_block(this: *mut Self, __v: *const *mut Block) {
        let a: *mut allocator<*mut Block> = Self::__alloc(this);
        if Self::__back_spare::<64>(this) == 0 {
            Self::__add_back_capacity_2::<64>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<*mut Block>>::construct_allocator_6::<*mut Block>(
            *a,
            Self::end_mut_2::<64>(this).deref(),
            *__v,
        );
        let p = Self::__size_mut(this);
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
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_sub(1);
        (*this).__start = (*this).__start.wrapping_add(1);
        Self::__maybe_remove_front_spare_block(this, true);
    }

    #[inline]
    pub unsafe fn clear_block(this: *mut Self) {
        let a: *mut allocator<*mut Block> = Self::__alloc(this);
        *Self::__size_mut(this) = 0;
        while __split_buffer_pointer_layout::<*mut *mut Block>::size(&raw const (*this).__map.base) > 2 {
            allocator_traits::<allocator<*mut Block>>::deallocate_allocator(
                a,
                *SplitBufferAllocator::<*mut *mut Block>::front(&raw mut (*this).__map),
                64,
            );
            SplitBufferAllocator::<*mut *mut Block>::pop_front(&raw mut (*this).__map);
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

impl rt::Destroy for deque<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque<string>) { deque::<string>::destroy_3::<21>(this) }
}

impl rt::Destroy for deque<*mut Block> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque<*mut Block>) { deque::<*mut Block>::destroy_3::<64>(this) }
}
