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

use crate::imports::__libcpp_verbose_abort;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::string::{
    BASIC_STRING_NPOS, CharTraitsI8, InitWithSentinelClosure, basic_string, basic_string_annotation_guard,
    basic_string_rep,
};
use crate::lib::utility::{ExceptionGuardNoexceptionsInitWithSentinelClosure_3, __make_exception_guard};

/// __str_find_last_of
#[inline]
pub unsafe fn __str_find_last_of(__p: *const i8, __sz: usize, __s: *const i8, mut __pos: usize, __n: usize) -> usize {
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
pub unsafe fn __str_find_last_not_of(__p: *const i8, __sz: usize, __c: i8, mut __pos: usize) -> usize {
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

impl basic_string<i8> {
    #[inline]
    pub unsafe fn front_const(this: *const Self) -> *const i8 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1405: libc++ Hardening assertion !empty() failed: string::front(): string is empty\n".as_ptr()
            )
        );
        Self::data(this)
    }

    #[inline]
    pub unsafe fn find_last_not_of(this: *const Self, __c: i8, __pos: usize) -> usize {
        __str_find_last_not_of(Self::data(this), Self::size(this), __c, __pos)
    }

    /// Copy [__first, __last) into [__dest, __dest + (__last - __first)). Assumes that the ranges don't overlap.
    #[inline]
    pub unsafe fn __copy_non_overlapping_range_i16(
        mut __first: __wrap_iter<*const i16>,
        __last: __wrap_iter<*const i16>,
        mut __dest: *mut i8,
    ) -> *mut i8 {
        while !eq_wrap_iter_wrap_iter::<i16>(__first, __last) {
            CharTraitsI8::assign_2(__dest, *__first.deref() as i8);
            __dest = __dest.add(1);
            __wrap_iter::<*const i16>::inc(&raw mut __first);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_u8(
        mut __first: __wrap_iter<*mut u8>,
        __last: __wrap_iter<*mut u8>,
        mut __dest: *mut i8,
    ) -> *mut i8 {
        while !eq_wrap_iter::<u8>(__first, __last) {
            CharTraitsI8::assign_2(__dest, *__first.deref() as i8);
            __dest = __dest.add(1);
            __wrap_iter::<*mut u8>::inc_2(&raw mut __first);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_i16(
        this: *mut Self,
        mut __first: __wrap_iter<*const i16>,
        __last: __wrap_iter<*const i16>,
    ) {
        (*this).__rep = rt::zeroed!(basic_string_rep<i8>);
        let mut guard = rt::room!(ExceptionGuardNoexceptionsInitWithSentinelClosure_3);
        __make_exception_guard::<
            ExceptionGuardNoexceptionsInitWithSentinelClosure_3,
            InitWithSentinelClosure<__wrap_iter<*const i16>>,
        >(
            &raw mut guard,
            InitWithSentinelClosure::<__wrap_iter<*const i16>> { this_: this, _of: std::marker::PhantomData },
        );
        while !eq_wrap_iter_wrap_iter::<i16>(__first, __last) {
            Self::push_back(this, *__first.deref() as i8);
            __wrap_iter::<*const i16>::inc(&raw mut __first);
        }
        ExceptionGuardNoexceptionsInitWithSentinelClosure_3::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __assign_trivial(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __n: usize,
    ) {
        let cap = Self::capacity::<{ Self::MIN_CAP }>(this);
        if cap < __n {
            // Unlike `append` functions, if the input range points into the string itself, there is no case that the input
            // range could get invalidated by reallocation:
            // 1. If the input range is a subset of the string itself, its size cannot exceed the capacity of the string,
            //    thus no reallocation would happen.
            // 2. In the exotic case where the input range is the byte representation of the string itself, the string
            //    object itself stays valid even if reallocation happens.
            let sz = Self::size(this);
            Self::__grow_by_without_replace_i8(this, cap, __n.wrapping_sub(cap), sz, 0, sz, 0);
        }
        let mut p = Self::__get_pointer(this);
        while !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            CharTraitsI8::assign_2(p, *__first.deref());
            p = p.add(1);
            __wrap_iter::<*const i8>::inc(&raw mut __first);
        }
        CharTraitsI8::assign_2(p, 0);
        Self::__set_size(this, __n);
    }

    #[inline]
    pub unsafe fn __assign_trivial_2(
        this: *mut Self,
        mut __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
        __n: usize,
    ) {
        let cap = Self::capacity::<{ Self::MIN_CAP }>(this);
        if cap < __n {
            // Unlike `append` functions, if the input range points into the string itself, there is no case that the input
            // range could get invalidated by reallocation:
            // 1. If the input range is a subset of the string itself, its size cannot exceed the capacity of the string,
            //    thus no reallocation would happen.
            // 2. In the exotic case where the input range is the byte representation of the string itself, the string
            //    object itself stays valid even if reallocation happens.
            let sz = Self::size(this);
            Self::__grow_by_without_replace_i8(this, cap, __n.wrapping_sub(cap), sz, 0, sz, 0);
        }
        let mut p = Self::__get_pointer(this);
        while !eq_wrap_iter_wrap_iter::<u8>(__first, __last) {
            CharTraitsI8::assign_2(p, *__first.deref() as i8);
            p = p.add(1);
            __wrap_iter::<*const u8>::inc(&raw mut __first);
        }
        CharTraitsI8::assign_2(p, 0);
        Self::__set_size(this, __n);
    }

    #[inline]
    pub unsafe fn shrink_to_fit(this: *mut Self) {
        if !Self::__is_long_i8(this) {
            return;
        }
        let ptr = Self::__get_long_pointer(this);
        let size = Self::__get_long_size(this);
        let cap = Self::__get_long_cap(this);
        // We're a long string and we're shrinking into the small buffer.
        if Self::__fits_in_sso::<{ Self::MIN_CAP }>(size) {
            rt::object!(basic_string_annotation_guard<i8>, g = <basic_string_annotation_guard<i8>>::construct(this));
            Self::__set_short_size_i8(this, size);
            CharTraitsI8::copy_2(Self::__get_short_pointer_i8(this), ptr, size.wrapping_add(1));
            allocator_traits::<allocator<i8>>::deallocate::<i8>(&raw mut (*this).__rep as *mut allocator<i8>, ptr, cap);
            return;
        }
        if Self::__align_allocation_size::<16, { Self::MIN_CAP }>(size) == cap {
            return;
        }
        rt::object!(basic_string_annotation_guard<i8>, g = <basic_string_annotation_guard<i8>>::construct(this));
        let buffer = Self::__allocate_long_buffer_i8(&raw mut (*this).__rep as *mut allocator<i8>, size);
        // The Standard mandates shrink_to_fit() does not increase the capacity.
        // With equal capacity keep the existing buffer. This avoids extra work
        // due to swapping the elements.
        if buffer.__cap().wrapping_sub(1) >= Self::capacity::<{ Self::MIN_CAP }>(this) {
            allocator_traits::<allocator<i8>>::deallocate::<i8>(
                &raw mut (*this).__rep as *mut allocator<i8>,
                buffer.__data,
                buffer.__cap(),
            );
            return;
        }
        CharTraitsI8::copy_2(buffer.__data, Self::__get_long_pointer(this), size.wrapping_add(1));
        Self::__reset_internal_buffer(this, <basic_string_rep<i8>>::from_basic_string___long(buffer));
    }
}
