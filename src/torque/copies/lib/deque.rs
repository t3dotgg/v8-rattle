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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_string};
use crate::lib::__split_buffer::{__Cr___split_buffer_1b0b7, __Cr___split_buffer_pointer_layout_dd893};
use crate::lib::deque::{__Cr_deque_04573, __Cr_op_eq_T_T_4611b, __deque_iterator_string_8526};
use crate::lib::string::basic_string;
use crate::src::torque::cfg::Block;

impl rt::Destroy for __Cr_deque_04573<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_deque_04573<basic_string<i8>>) {
        __Cr_deque_04573::<basic_string<i8>>::__Cr_dtor_4743a(this)
    }
}

impl rt::Destroy for __Cr_deque_04573<*mut Block> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_deque_04573<*mut Block>) { __Cr_deque_04573::<*mut Block>::__Cr_dtor_09bf2(this) }
}

impl __Cr_deque_04573<basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr_dtor_4743a(this: *mut Self) {
        Self::__Cr_clear_b09f6(this);
        let mut i: *mut *mut basic_string<i8> =
            __Cr___split_buffer_pointer_layout_dd893::<*mut basic_string<i8>>::begin(&raw mut (*this).__map_.base);
        let e: *mut *mut basic_string<i8> =
            __Cr___split_buffer_pointer_layout_dd893::<*mut basic_string<i8>>::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_string::__Cr_deallocate_T_T_usize_80f13(Self::__alloc(this), *i, 21);
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut basic_string<i8>>::__Cr_dtor_483f1(&raw mut (*this).__map_);
    }

    // iterators:

    #[inline]
    pub unsafe fn __Cr_begin_56054(this: *mut Self) -> __deque_iterator_string_8526 {
        let mp: *mut *mut basic_string<i8> =
            __Cr___split_buffer_pointer_layout_dd893::<*mut basic_string<i8>>::begin(&raw mut (*this).__map_.base)
                .add((*this).__start_ / 21);
        __deque_iterator_string_8526::new(
            mp,
            if __Cr___split_buffer_pointer_layout_dd893::<*mut basic_string<i8>>::empty(&raw const (*this).__map_.base)
            {
                std::ptr::null_mut::<basic_string<i8>>()
            } else {
                (*mp).add((*this).__start_ % 21)
            },
        )
    }

    #[inline]
    pub unsafe fn __Cr___maybe_remove_back_spare_bool_3a0af(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks::<21>(this) >= 2 || (!__keep_one && Self::__back_spare_blocks::<21>(this) != 0) {
            allocator_traits_allocator_string::__Cr_deallocate_T_T_usize_80f13(
                Self::__alloc(this),
                *__Cr___split_buffer_pointer_layout_dd893::<*mut basic_string<i8>>::back(&raw mut (*this).__map_.base),
                21,
            );
            __Cr___split_buffer_1b0b7::<*mut basic_string<i8>>::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn __Cr_back_1598a(this: *mut Self) -> *mut basic_string<i8> {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__Cr___split_buffer_pointer_layout_dd893::<*mut basic_string<i8>>::begin(&raw mut (*this).__map_.base)
            .add(p / 21))
        .add(p % 21)
    }

    pub unsafe fn __Cr_push_back_string_ref_e2408(this: *mut Self, __v: *mut basic_string<i8>) {
        let a: *mut allocator<basic_string<i8>> = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__Cr___add_back_capacity_f35dd::<21>(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_3e583(
            *a,
            Self::__Cr_end_aa23d::<21>(this).op_deref(),
            __v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    pub unsafe fn __Cr_pop_back_5fee4(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a: *mut allocator<basic_string<i8>> = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        allocator_traits_allocator_string::destroy_string_ptr(
            *a,
            (*__Cr___split_buffer_pointer_layout_dd893::<*mut basic_string<i8>>::begin(&raw mut (*this).__map_.base)
                .add(p / 21))
            .add(p % 21),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__Cr___maybe_remove_back_spare_bool_3a0af(this, true);
    }

    #[inline]
    pub unsafe fn __Cr_clear_b09f6(this: *mut Self) {
        let a: *mut allocator<basic_string<i8>> = Self::__alloc(this);
        let mut i: __deque_iterator_string_8526 = Self::__Cr_begin_56054(this);
        let e: __deque_iterator_string_8526 = Self::__Cr_end_aa23d::<21>(this);
        while !__Cr_op_eq_T_T_4611b::<basic_string<i8>>(i, e) {
            allocator_traits_allocator_string::destroy_string_ptr(*a, i.op_deref());
            __deque_iterator_string_8526::__Cr_op_inc_f0405::<21>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut basic_string<i8>>::size(&raw const (*this).__map_.base)
            > 2
        {
            allocator_traits_allocator_string::__Cr_deallocate_T_T_usize_80f13(
                a,
                *__Cr___split_buffer_1b0b7::<*mut basic_string<i8>>::front(&raw mut (*this).__map_),
                21,
            );
            __Cr___split_buffer_1b0b7::<*mut basic_string<i8>>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut basic_string<i8>>::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (21isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 21;
            }
            _ => {}
        }
    }
}

impl __Cr_deque_04573<*mut Block> {
    #[inline]
    pub unsafe fn __Cr_dtor_09bf2(this: *mut Self) {
        Self::__Cr_clear_09bd4(this);
        let mut i: *mut *mut *mut Block =
            __Cr___split_buffer_pointer_layout_dd893::<*mut *mut Block>::begin(&raw mut (*this).__map_.base);
        let e: *mut *mut *mut Block =
            __Cr___split_buffer_pointer_layout_dd893::<*mut *mut Block>::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits::<allocator<*mut Block>>::__Cr_deallocate_T_T_usize_80f13(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut *mut Block>::__Cr_dtor_483f1(&raw mut (*this).__map_);
    }

    #[inline]
    pub unsafe fn __Cr___maybe_remove_front_spare_bool_41ca9(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks::<64>(this) >= 2 || (!__keep_one && Self::__front_spare_blocks::<64>(this) != 0) {
            allocator_traits::<allocator<*mut Block>>::__Cr_deallocate_T_T_usize_80f13(
                Self::__alloc(this),
                *__Cr___split_buffer_1b0b7::<*mut *mut Block>::front(&raw mut (*this).__map_),
                64,
            );
            __Cr___split_buffer_1b0b7::<*mut *mut Block>::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            return true;
        }
        false
    }

    pub unsafe fn push_back_Block_ptr_ref(this: *mut Self, __v: *const *mut Block) {
        let a: *mut allocator<*mut Block> = Self::__alloc(this);
        if Self::__back_spare::<64>(this) == 0 {
            Self::__Cr___add_back_capacity_f35dd::<64>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<*mut Block>>::__Cr_construct_T_T_T_361_39e6f::<*mut Block>(
            *a,
            Self::__Cr_end_aa23d::<64>(this).op_deref(),
            *__v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    pub unsafe fn __Cr_pop_front_7b8a0(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__Cr___maybe_remove_front_spare_bool_41ca9(this, true);
    }

    #[inline]
    pub unsafe fn __Cr_clear_09bd4(this: *mut Self) {
        let a: *mut allocator<*mut Block> = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut *mut Block>::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits::<allocator<*mut Block>>::__Cr_deallocate_T_T_usize_80f13(
                a,
                *__Cr___split_buffer_1b0b7::<*mut *mut Block>::front(&raw mut (*this).__map_),
                64,
            );
            __Cr___split_buffer_1b0b7::<*mut *mut Block>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut *mut Block>::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}
