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
use crate::lib::string::string;
use crate::src::torque::cfg::Block;
use rt::{Place as _, Ptr, Text as _};

impl deque<string> {
    // iterators:

    #[inline]
    pub unsafe fn begin_mut_string(&self) -> __deque_iterator<string> {
        let mp: Ptr<Ptr<string>> = self.__map.begin_mut().add(self.__start / 21);
        __deque_iterator::with_value(mp, if self.__map.empty() { Ptr::null() } else { (*mp).add(self.__start % 21) })
    }

    #[inline]
    pub unsafe fn __maybe_remove_back_spare_string(&self, __keep_one: bool) -> bool {
        if self.__back_spare_blocks::<21>() >= 2 || (!__keep_one && self.__back_spare_blocks::<21>() != 0) {
            allocator_traits::deallocate_2(self.__alloc(), *self.__map.back(), 21);
            self.__map.pop_back();
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn back_mut_string(&self) -> Ptr<string> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr() as *mut i8
            )
        );
        let p: usize = self.size().wrapping_add(self.__start).wrapping_sub(1);
        (*self.__map.begin_mut().add(p / 21)).add(p % 21)
    }

    pub unsafe fn push_back_string(&self, __v: Ptr<string>) {
        let a: Ptr<allocator<string>> = self.__alloc();
        if self.__back_spare::<21>() == 0 {
            self.__add_back_capacity_2::<21>();
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<string>>::construct_with_arg_2::<string, string, _, _>(
            *a,
            self.end_mut_2::<21>().deref(),
            __v,
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn pop_back_string(&self) {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr() as *mut i8
            )
        );
        let a: Ptr<allocator<string>> = self.__alloc();
        let p: usize = self.size().wrapping_add(self.__start).wrapping_sub(1);
        allocator_traits::<allocator<string>>::destroy::<string, allocator<string>, ()>(
            *a,
            (*self.__map.begin_mut().add(p / 21)).add(p % 21),
        );
        let p_2 = self.__size_mut();
        *p_2.m() = (*p_2).wrapping_sub(1);
        self.__maybe_remove_back_spare_string(true);
    }

    #[inline]
    pub unsafe fn clear_string(&self) {
        let a: Ptr<allocator<string>> = self.__alloc();
        let i: __deque_iterator<string> = self.begin_mut_string();
        let e: __deque_iterator<string> = self.end_mut_2::<21>();
        while !eq(i, e) {
            allocator_traits::<allocator<string>>::destroy::<string, allocator<string>, ()>(*a, i.deref());
            i.inc::<21>();
        }
        *self.__size_mut().m() = 0;
        while self.__map.size() > 2 {
            allocator_traits::deallocate_2(a, *self.__map.front(), 21);
            self.__map.pop_front();
        }
        match self.__map.size() {
            1 => {
                self.m().__start = (21isize / 2) as usize;
            }
            2 => {
                self.m().__start = 21;
            }
            _ => {}
        }
    }
}

impl deque<Ptr<Block>> {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare_block(&self, __keep_one: bool) -> bool {
        if self.__front_spare_blocks::<64>() >= 2 || (!__keep_one && self.__front_spare_blocks::<64>() != 0) {
            allocator_traits::deallocate_2(self.__alloc(), *self.__map.front(), 64);
            self.__map.pop_front();
            self.m().__start = self.__start.wrapping_sub(64);
            return true;
        }
        false
    }

    pub unsafe fn push_back_copy_block(&self, __v: Ptr<Ptr<Block>>) {
        let a: Ptr<allocator<Ptr<Block>>> = self.__alloc();
        if self.__back_spare::<64>() == 0 {
            self.__add_back_capacity_2::<64>();
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<Ptr<Block>>>::construct_with_arg_2::<Ptr<Block>, Ptr<Ptr<Block>>, _, _>(
            *a,
            self.end_mut_2::<64>().deref(),
            *__v,
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn pop_front_block(&self) {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr() as *mut i8
            )
        );
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_sub(1);
        self.m().__start = self.__start.wrapping_add(1);
        self.__maybe_remove_front_spare_block(true);
    }

    #[inline]
    pub unsafe fn clear_block(&self) {
        let a: Ptr<allocator<Ptr<Block>>> = self.__alloc();
        *self.__size_mut().m() = 0;
        while self.__map.size() > 2 {
            allocator_traits::deallocate_2(a, *self.__map.front(), 64);
            self.__map.pop_front();
        }
        match self.__map.size() {
            1 => {
                self.m().__start = (64isize / 2) as usize;
            }
            2 => {
                self.m().__start = 64;
            }
            _ => {}
        }
    }
}

impl rt::Destroy for deque<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque<string>) { deque::<string>::destroy_3::<21>(&*this) }
}

impl rt::Destroy for deque<Ptr<Block>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque<Ptr<Block>>) { deque::<Ptr<Block>>::destroy_3::<64>(&*this) }
}
