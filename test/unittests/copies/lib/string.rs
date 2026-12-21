//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/char_traits.h, third_party/libc++/src/include/string

use std::marker::PhantomData;
use crate::imports::__libcpp_verbose_abort;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::string::{
    BASIC_STRING_NPOS, CharTraitsI8, InitWithSentinelClosure, __annotation_guard, basic_string_rep, string,
};
use crate::lib::utility::{__exception_guard_noexceptions, __make_exception_guard};
use rt::{Place as _, Ptr, Text as _};

/// __str_find_last_of
#[inline]
pub unsafe fn __str_find_last_of(__p: Ptr<i8>, __sz: usize, __s: Ptr<i8>, mut __pos: usize, __n: usize) -> usize {
    if __n != 0 {
        if __pos < __sz {
            __pos += 1;
        } else {
            __pos = __sz;
        }
        let mut ps = __p.add(__pos);
        while ps != __p {
            ps = ps.sub(1);
            let r = CharTraitsI8::find_2(__s, __n, *ps);
            if !r.is_null() {
                return rt::ptr_diff(ps, __p) as usize;
            }
        }
    }
    usize::MAX
}

#[inline]
pub unsafe fn __str_find_last_not_of(__p: Ptr<i8>, __sz: usize, __c: i8, mut __pos: usize) -> usize {
    if __pos < __sz {
        __pos += 1;
    } else {
        __pos = __sz;
    }
    let mut ps = __p.add(__pos);
    while ps != __p {
        ps = ps.sub(1);
        if !CharTraitsI8::eq_2(*ps, __c) {
            return rt::ptr_diff(ps, __p) as usize;
        }
    }
    usize::MAX
}

pub static NPOS_STATIC: rt::Const<usize> = rt::Const::new(BASIC_STRING_NPOS);

impl string {
    #[inline]
    pub unsafe fn front(&self) -> Ptr<i8> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1405: libc++ Hardening assertion !empty() failed: string::front(): string is empty\n".as_ptr()
                    as *mut i8
            )
        );
        self.data()
    }

    #[inline]
    pub unsafe fn find_last_not_of(&self, __c: i8, __pos: usize) -> usize {
        __str_find_last_not_of(self.data(), self.size(), __c, __pos)
    }

    /// Copy [__first, __last) into [__dest, __dest + (__last - __first)). Assumes that the ranges don't overlap.
    #[inline]
    pub unsafe fn __copy_non_overlapping_range_i16(
        __first: __wrap_iter<Ptr<i16>>,
        __last: __wrap_iter<Ptr<i16>>,
        mut __dest: Ptr<i8>,
    ) -> Ptr<i8> {
        while !eq_wrap_iter(__first, __last) {
            CharTraitsI8::assign_2(__dest, *__first.deref() as i8);
            __dest = __dest.add(1);
            __first.inc();
        }
        __dest
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_i16(&self, __first: __wrap_iter<Ptr<i16>>, __last: __wrap_iter<Ptr<i16>>) {
        self.m().__rep = rt::zeroed!(basic_string_rep<i8>);
        rt::local!(__exception_guard_noexceptions<InitWithSentinelClosure<__wrap_iter<Ptr<i16>>>>, mut guard = __make_exception_guard::<InitWithSentinelClosure<__wrap_iter<Ptr<i16>>>, __exception_guard_noexceptions<InitWithSentinelClosure<__wrap_iter<Ptr<i16>>>>>(InitWithSentinelClosure::<__wrap_iter<Ptr<i16>>> { this_: self.p(), _of: PhantomData }));
        while !eq_wrap_iter(__first, __last) {
            self.push_back(*__first.deref() as i8);
            __first.inc();
        }
        guard.__complete();
    }

    #[inline]
    pub unsafe fn __assign_trivial(&self, __first: __wrap_iter<Ptr<i8>>, __last: __wrap_iter<Ptr<i8>>, __n: usize) {
        let cap = self.capacity::<{ Self::MIN_CAP }>();
        if cap < __n {
            // Unlike `append` functions, if the input range points into the string itself, there is no case that the input
            // range could get invalidated by reallocation:
            // 1. If the input range is a subset of the string itself, its size cannot exceed the capacity of the string,
            //    thus no reallocation would happen.
            // 2. In the exotic case where the input range is the byte representation of the string itself, the string
            //    object itself stays valid even if reallocation happens.
            let sz = self.size();
            self.__grow_by_without_replace(cap, __n.wrapping_sub(cap), sz, 0, sz, 0);
        }
        let mut p = self.__get_pointer_mut();
        while !eq_wrap_iter(__first, __last) {
            CharTraitsI8::assign_2(p, *__first.deref());
            p = p.add(1);
            __first.inc();
        }
        CharTraitsI8::assign_2(p, 0);
        self.__set_size(__n);
    }

    #[inline]
    pub unsafe fn __assign_trivial_2(&self, __first: __wrap_iter<Ptr<u8>>, __last: __wrap_iter<Ptr<u8>>, __n: usize) {
        let cap = self.capacity::<{ Self::MIN_CAP }>();
        if cap < __n {
            // Unlike `append` functions, if the input range points into the string itself, there is no case that the input
            // range could get invalidated by reallocation:
            // 1. If the input range is a subset of the string itself, its size cannot exceed the capacity of the string,
            //    thus no reallocation would happen.
            // 2. In the exotic case where the input range is the byte representation of the string itself, the string
            //    object itself stays valid even if reallocation happens.
            let sz = self.size();
            self.__grow_by_without_replace(cap, __n.wrapping_sub(cap), sz, 0, sz, 0);
        }
        let mut p = self.__get_pointer_mut();
        while !eq_wrap_iter(__first, __last) {
            CharTraitsI8::assign_2(p, *__first.deref() as i8);
            p = p.add(1);
            __first.inc();
        }
        CharTraitsI8::assign_2(p, 0);
        self.__set_size(__n);
    }

    #[inline]
    pub unsafe fn shrink_to_fit(&self) {
        if !self.__is_long_i8() {
            return;
        }
        let ptr = self.__get_long_pointer_mut();
        let size = self.__get_long_size();
        let cap = self.__get_long_cap();
        // We're a long string and we're shrinking into the small buffer.
        if Self::__fits_in_sso::<{ Self::MIN_CAP }>(size) {
            let _g = rt::scoped(__annotation_guard::new(self.p()));
            self.__set_short_size_i8(size);
            CharTraitsI8::copy_2(self.__get_short_pointer_mut_i8(), ptr, size.wrapping_add(1));
            allocator_traits::<allocator<i8>>::deallocate(self.__rep.p().cast(), ptr, cap);
            return;
        }
        if Self::__align_allocation_size::<16, { Self::MIN_CAP }>(size) == cap {
            return;
        }
        let _g_2 = rt::scoped(__annotation_guard::new(self.p()));
        let buffer = Self::__allocate_long_buffer_i8(self.__rep.p().cast(), size);
        // The Standard mandates shrink_to_fit() does not increase the capacity.
        // With equal capacity keep the existing buffer. This avoids extra work
        // due to swapping the elements.
        if buffer.__cap().wrapping_sub(1) >= self.capacity::<{ Self::MIN_CAP }>() {
            allocator_traits::<allocator<i8>>::deallocate(self.__rep.p().cast(), buffer.__data, buffer.__cap());
            return;
        }
        CharTraitsI8::copy_2(buffer.__data, self.__get_long_pointer_mut(), size.wrapping_add(1));
        self.__reset_internal_buffer(<basic_string_rep<i8>>::from_basic_string___long(buffer));
    }
}
