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
use crate::lib::{iterator, memory, string, string_view};
use crate::lib::algorithm::__find_end_classic_2;
use crate::lib::compare::{CmpUnspecifiedParam, le_2, strong_ordering};
use crate::lib::iterator::{
    __wrap_iter, distance_4, eq_wrap_iter, eq_wrap_iter_wrap_iter, sub_wrap_iter, sub_wrap_iter_ptr_wrap_iter,
};
use crate::lib::memory::{__allocate_at_least_ref, __to_address, allocator, allocator_traits};
use crate::lib::stdexcept::{__throw_length_error_2, __throw_out_of_range_2};
use crate::lib::string::{
    BasicStringAnnotateNewSizeU16, BasicStringAnnotationGuardU16, BasicStringRepU16, BasicStringShortU16,
    BasicStringU16, CharTraitsI8, CharTraitsU16, InitWithSentinelClosure, __char_traits_base, __init_with_sentinel_tag,
    __str_find, __str_find_with_n, __uninitialized_size_tag, basic_string, basic_string_long, basic_string_rep,
};
use crate::lib::string_view::{__assume_valid, basic_string_view};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    ExceptionGuardNoexceptionsInitWithSentinelClosure, ExceptionGuardNoexceptionsInitWithSentinelClosure_2,
    ExceptionGuardNoexceptionsInitWithSentinelClosure_4, __exception_guard_noexceptions, __make_exception_guard,
    __make_scope_guard, __scope_guard, __uninitialized_tag,
};

impl __char_traits_base<u16, u16> {
    #[inline]
    pub unsafe fn eq(__lhs: u16, __rhs: u16) -> bool { __lhs == __rhs }

    #[inline]
    pub unsafe fn lt(__lhs: u16, __rhs: u16) -> bool { __lhs < __rhs }
}

#[inline]
pub unsafe fn __str_rfind_i8(__p: *const i8, __sz: usize, __s: *const i8, mut __pos: usize, __n: usize) -> usize {
    __pos = __pos.min(__sz);
    if __n < __sz.wrapping_sub(__pos) {
        __pos = __pos.wrapping_add(__n);
    } else {
        __pos = __sz;
    }
    let r = __find_end_classic_2::<i8>(__p, __p.add(__pos), __s, __s.add(__n), Some(CharTraitsI8::eq_2));
    if __n > 0 && r == __p.add(__pos) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_rfind_u16(__p: *const u16, __sz: usize, __s: *const u16, mut __pos: usize, __n: usize) -> usize {
    __pos = __pos.min(__sz);
    if __n < __sz.wrapping_sub(__pos) {
        __pos = __pos.wrapping_add(__n);
    } else {
        __pos = __sz;
    }
    let r =
        __find_end_classic_2::<u16>(__p, __p.add(__pos), __s, __s.add(__n), Some(__char_traits_base::<u16, u16>::eq));
    if __n > 0 && r == __p.add(__pos) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

pub type BasicStringEnumU16 = u32;
impl BasicStringU16 {
    pub const MIN_CAP: BasicStringEnumU16 =
        if (size_of::<basic_string_long<u16, CharTraitsU16>>() - 1) / size_of::<u16>() > 2 {
            ((size_of::<basic_string_long<u16, CharTraitsU16>>() - 1) / size_of::<u16>()) as u32
        } else {
            2
        };
}

impl basic_string<i8> {
    #[inline]
    pub unsafe fn construct_with_str(this: *mut Self, __str: *mut Self, __a: allocator<i8>) {
        // copy, not move
        if Self::__is_long_i8(__str)
            && !memory::eq::<i8>(__a, allocator::<i8> { _empty: 0, _of: std::marker::PhantomData })
        {
            Self::__init(this, Self::__get_long_pointer(__str), Self::__get_long_size(__str));
        } else {
            if !Self::__is_long_i8(__str) {}
            (*this).__rep = (*__str).__rep;
            (*__str).__rep = rt::zeroed!(basic_string_rep<i8>);
            if !Self::__is_long_i8(this) && this != __str {}
        }
    }

    #[inline]
    pub unsafe fn assign_2(this: *mut Self, __t: basic_string_view<i8, CharTraitsI8>) -> *mut Self {
        let sv = __t;
        Self::assign(this, sv)
    }

    #[inline]
    pub unsafe fn add_assign_string_view(this: *mut Self, __t: basic_string_view<i8, CharTraitsI8>) -> *mut Self {
        let sv = __t;
        Self::append_string_view(this, sv)
    }

    #[inline]
    pub unsafe fn append_string_view(this: *mut Self, __t: basic_string_view<i8, CharTraitsI8>) -> *mut Self {
        let sv = __t;
        Self::append_with_n(this, sv.data(), sv.size())
    }

    #[inline]
    pub unsafe fn append_with_last_str___wrap_iter(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> *mut Self {
        let sz = Self::size(this);
        let cap = Self::capacity::<{ Self::MIN_CAP }>(this);
        let n = distance_4::<__wrap_iter<*const i8>, *const i8>(__first, __last) as usize;
        if n == 0 {
            return this;
        }
        if !Self::__addr_in_range_i8(this, __first.deref()) {
            if cap.wrapping_sub(sz) < n {
                Self::__grow_by_without_replace_i8(this, cap, sz.wrapping_add(n).wrapping_sub(cap), sz, sz, 0, 0);
            }
            let end = Self::__copy_non_overlapping_range_str___wrap_iter(__first, __last, Self::__data(this).add(sz));
            CharTraitsI8::assign_2(end, 0);
            Self::__set_size(this, sz.wrapping_add(n));
            this
        } else {
            rt::object!(
                Self,
                temp = Self::construct_with_first::<__wrap_iter<*const i8>, ()>(
                    __first,
                    __last,
                    allocator::<i8> { _empty: 0, _of: std::marker::PhantomData }
                )
            );
            Self::append_with_n(this, Self::data(temp), Self::size(temp))
        }
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut i8 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1400: libc++ Hardening assertion !empty() failed: string::front(): string is empty\n".as_ptr()
            )
        );
        Self::__get_pointer(this)
    }

    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const i8 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1415: libc++ Hardening assertion !empty() failed: string::back(): string is empty\n".as_ptr()
            )
        );
        Self::data(this).add(Self::size(this)).sub(1)
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __t: basic_string_view<i8, CharTraitsI8>) -> *mut Self {
        let sv = __t;
        Self::assign_s::<{ Self::MIN_CAP }, CharTraitsI8>(this, sv.data(), sv.size())
    }

    #[inline]
    pub unsafe fn assign_string(this: *mut Self, __str: *const Self) -> *mut Self {
        Self::assign_str_str_2(this, __str)
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, __pos1: usize, __str: *const Self) -> *mut Self {
        Self::insert_s_with_n(this, __pos1, Self::data(__str), Self::size(__str))
    }

    #[inline]
    pub unsafe fn find_string_view(this: *const Self, __t: basic_string_view<i8, CharTraitsI8>, __pos: usize) -> usize {
        let sv = __t;
        Self::find_with_n(this, sv.data(), __pos, sv.size())
    }

    #[inline]
    pub unsafe fn find_last_of_i8(this: *const Self, __c: i8, __pos: usize) -> usize { Self::rfind_2(this, __c, __pos) }

    // compare

    #[inline]
    pub unsafe fn compare(this: *const Self, __str: *const Self) -> i32 {
        Self::compare_string_view(this, Self::to_string_view(__str))
    }

    #[inline]
    pub unsafe fn compare_string_view(this: *const Self, __t: basic_string_view<i8, CharTraitsI8>) -> i32 {
        let sv = __t;
        let lhs_sz = Self::size(this);
        let rhs_sz = sv.size();
        let result = CharTraitsI8::compare_2(Self::data(this), sv.data(), lhs_sz.min(rhs_sz));
        if result != 0 {
            return result;
        }
        if lhs_sz < rhs_sz {
            return -1;
        }
        if lhs_sz > rhs_sz {
            return 1;
        }
        0
    }

    // ends_with

    #[inline]
    pub unsafe fn ends_with(this: *const Self, __sv: basic_string_view<i8, CharTraitsI8>) -> bool {
        basic_string_view::<i8, CharTraitsI8>::with___assume_valid(
            rt::zeroed!(__assume_valid<i8>),
            Self::data(this),
            Self::size(this),
        )
        .ends_with(__sv)
    }

    #[inline]
    pub unsafe fn ends_with_str(this: *const Self, __s: *const i8) -> bool {
        Self::ends_with(this, basic_string_view::<i8, CharTraitsI8>::from_s(__s))
    }

    /// Copy [__first, __last) into [__dest, __dest + (__last - __first)). Assumes that the ranges don't overlap.
    #[inline]
    pub unsafe fn __copy_non_overlapping_range_str_i8_2(
        mut __first: *const u8,
        __last: *const u8,
        mut __dest: *mut i8,
    ) -> *mut i8 {
        while __first != __last {
            CharTraitsI8::assign_2(__dest, *__first as i8);
            __dest = __dest.add(1);
            __first = __first.add(1);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_str___wrap_iter(
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __dest: *mut i8,
    ) -> *mut i8 {
        CharTraitsI8::copy_2(__dest, __to_address::<*const i8>(__first), sub_wrap_iter::<i8>(__last, __first) as usize);
        __dest.offset(sub_wrap_iter::<i8>(__last, __first))
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_str___wrap_iter_2(
        mut __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
        mut __dest: *mut i8,
    ) -> *mut i8 {
        while !eq_wrap_iter_wrap_iter::<u8>(__first, __last) {
            CharTraitsI8::assign_2(__dest, *__first.deref() as i8);
            __dest = __dest.add(1);
            __wrap_iter::<*const u8>::inc(&raw mut __first);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_str(this: *mut Self, mut __first: *const i8, __last: *const i8) {
        (*this).__rep = rt::zeroed!(basic_string_rep<i8>);
        let mut guard = rt::room!(__exception_guard_noexceptions<InitWithSentinelClosure<*const i8>>);
        __make_exception_guard::<
            __exception_guard_noexceptions<InitWithSentinelClosure<*const i8>>,
            InitWithSentinelClosure<*const i8>,
        >(&raw mut guard, InitWithSentinelClosure::<*const i8> { this_: this, _of: std::marker::PhantomData });
        while __first != __last {
            Self::push_back(this, *__first);
            __first = __first.add(1);
        }
        __exception_guard_noexceptions::<InitWithSentinelClosure<*const i8>>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_i8_ptr___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
    ) {
        (*this).__rep = rt::zeroed!(basic_string_rep<i8>);
        let mut guard = rt::room!(ExceptionGuardNoexceptionsInitWithSentinelClosure_4);
        __make_exception_guard::<
            ExceptionGuardNoexceptionsInitWithSentinelClosure_4,
            InitWithSentinelClosure<__wrap_iter<*mut i8>>,
        >(
            &raw mut guard,
            InitWithSentinelClosure::<__wrap_iter<*mut i8>> { this_: this, _of: std::marker::PhantomData },
        );
        while !eq_wrap_iter::<i8>(__first, __last) {
            Self::push_back(this, *__first.deref());
            __wrap_iter::<*mut i8>::inc_2(&raw mut __first);
        }
        ExceptionGuardNoexceptionsInitWithSentinelClosure_4::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) {
        (*this).__rep = rt::zeroed!(basic_string_rep<i8>);
        let mut guard = rt::room!(ExceptionGuardNoexceptionsInitWithSentinelClosure);
        __make_exception_guard::<
            ExceptionGuardNoexceptionsInitWithSentinelClosure,
            InitWithSentinelClosure<__wrap_iter<*const i8>>,
        >(
            &raw mut guard,
            InitWithSentinelClosure::<__wrap_iter<*const i8>> { this_: this, _of: std::marker::PhantomData },
        );
        while !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            Self::push_back(this, *__first.deref());
            __wrap_iter::<*const i8>::inc(&raw mut __first);
        }
        ExceptionGuardNoexceptionsInitWithSentinelClosure::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_str___wrap_iter_2(
        this: *mut Self,
        mut __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
    ) {
        (*this).__rep = rt::zeroed!(basic_string_rep<i8>);
        let mut guard = rt::room!(ExceptionGuardNoexceptionsInitWithSentinelClosure_2);
        __make_exception_guard::<
            ExceptionGuardNoexceptionsInitWithSentinelClosure_2,
            InitWithSentinelClosure<__wrap_iter<*const u8>>,
        >(
            &raw mut guard,
            InitWithSentinelClosure::<__wrap_iter<*const u8>> { this_: this, _of: std::marker::PhantomData },
        );
        while !eq_wrap_iter_wrap_iter::<u8>(__first, __last) {
            Self::push_back(this, *__first.deref() as i8);
            __wrap_iter::<*const u8>::inc(&raw mut __first);
        }
        ExceptionGuardNoexceptionsInitWithSentinelClosure_2::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __insert_with_size_str(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: *const i8,
        __last: *const i8,
        __n: usize,
    ) -> __wrap_iter<*mut i8> {
        let ip = sub_wrap_iter_ptr_wrap_iter::<i8>(__pos, Self::begin(this)) as usize;
        if __n == 0 {
            return Self::begin(this).add(ip as isize);
        }
        if !Self::__addr_in_range_i8(this, __first) {
            Self::__insert_from_safe_copy::<*const i8>(this, __n, ip, __first, __last)
        } else {
            rt::object!(
                Self,
                temp = Self::construct_with___init_with_sentinel_tag::<*const i8>(
                    rt::zeroed!(__init_with_sentinel_tag),
                    __first,
                    __last,
                    allocator::<i8> { _empty: 0, _of: std::marker::PhantomData }
                )
            );
            Self::__insert_from_safe_copy::<__wrap_iter<*const i8>>(
                this,
                __n,
                ip,
                Self::begin_const(temp),
                Self::end_const(temp),
            )
        }
    }

    #[inline]
    pub unsafe fn __insert_with_size_i8(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __n: usize,
    ) -> __wrap_iter<*mut i8> {
        let ip = sub_wrap_iter_ptr_wrap_iter::<i8>(__pos, Self::begin(this)) as usize;
        if __n == 0 {
            return Self::begin(this).add(ip as isize);
        }
        if !Self::__addr_in_range_i8(this, __first.deref()) {
            Self::__insert_from_safe_copy::<__wrap_iter<*mut i8>>(this, __n, ip, __first, __last)
        } else {
            rt::object!(
                Self,
                temp = Self::construct_with___init_with_sentinel_tag::<__wrap_iter<*mut i8>>(
                    rt::zeroed!(__init_with_sentinel_tag),
                    __first,
                    __last,
                    allocator::<i8> { _empty: 0, _of: std::marker::PhantomData }
                )
            );
            Self::__insert_from_safe_copy::<__wrap_iter<*const i8>>(
                this,
                __n,
                ip,
                Self::begin_const(temp),
                Self::end_const(temp),
            )
        }
    }

    #[inline]
    pub unsafe fn erase_with_last(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*mut i8> {
        rt::check!(le_2(iterator::cmp::<i8>(__first, __last), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3312: libc++ Hardening assertion __first <= __last failed: string::erase(first, last) called with invalid range\n".as_ptr()));
        let b = Self::begin(this);
        let r = sub_wrap_iter_ptr_wrap_iter::<i8>(__first, b) as usize;
        Self::erase_usize(this, r, sub_wrap_iter::<i8>(__last, __first) as usize);
        b.add(r as isize)
    }
}

impl BasicStringU16 {
    #[inline]
    pub unsafe fn construct_with_s(this: *mut Self, __s: *const u16, __a: allocator<u16>) {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1012: libc++ Hardening assertion __s != nullptr failed: basic_string(const char*, allocator) detected nullptr\n".as_ptr()));
        Self::__init(this, __s, CharTraitsU16::length(__s));
    }

    #[inline]
    pub unsafe fn construct_with_str_str(
        this: *mut Self,
        __str: *const Self,
        __pos: usize,
        __n: usize,
        __a: allocator<u16>,
    ) {
        let str_sz = Self::size(__str);
        if __pos > str_sz {
            Self::__throw_out_of_range();
        }
        Self::__init(this, Self::data(__str).add(__pos), __n.min(str_sz.wrapping_sub(__pos)));
    }

    /// TODO(boomanaiden154): Once we mark this in destructors as dead on return,
    /// we can use a normal call to __reset_internal_buffer and remove the extra
    /// __rep constructor.
    #[inline]
    pub unsafe fn destroy_u16(this: *mut Self) {
        Self::__reset_internal_buffer_u16(
            this,
            BasicStringRepU16::from___uninitialized_tag(rt::zeroed!(__uninitialized_tag)),
        );
    }

    #[inline]
    pub unsafe fn to_u16string_view(this: *const Self) -> basic_string_view<u16, CharTraitsU16> {
        basic_string_view::<u16, CharTraitsU16>::with___assume_valid(
            rt::zeroed!(__assume_valid<u16, CharTraitsU16>),
            Self::data(this),
            Self::size(this),
        )
    }

    #[inline]
    pub unsafe fn max_size_u16(this: *const Self) -> usize {
        let m = allocator_traits::<allocator<u16>>::max_size::<allocator<u16>, u16>(allocator::<u16> {
            _empty: 0,
            _of: std::marker::PhantomData,
        });
        if m <= usize::MAX / 2 {
            let res = m.wrapping_sub(16);
            // When the __endian_factor == 2, our string representation assumes that the capacity
            // (including the null terminator) is always even, so we have to make sure the lowest bit isn't set when the
            // string grows to max_size()
            // We have to allocate space for the null terminator, but max_size() doesn't include it.
            res.wrapping_sub(1)
        } else {
            let uses_lsb = false;
            if uses_lsb { m.wrapping_sub(16).wrapping_sub(1) } else { (m / 2).wrapping_sub(16).wrapping_sub(1) }
        }
    }

    #[inline]
    pub unsafe fn substr(ret: *mut Self, this: *const Self, __pos: usize, __n: usize) {
        Self::construct_with_str_str(ret, this, __pos, __n, rt::zeroed!(allocator<u16>));
    }

    // find

    #[inline]
    pub unsafe fn find_u16(this: *const Self, __str: *const Self, __pos: usize) -> usize {
        Self::find_with_n_u16(this, Self::data(__str), __pos, Self::size(__str))
    }

    #[inline]
    pub unsafe fn find_with_n_u16(this: *const Self, __s: *const u16, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1758: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find(): received nullptr\n".as_ptr()));
        __str_find_with_n::<u16, CharTraitsU16>(Self::data(this), Self::size(this), __s, __pos, __n)
    }

    #[inline]
    pub unsafe fn find_u16_2(this: *const Self, __c: u16, __pos: usize) -> usize {
        __str_find::<u16, CharTraitsU16>(Self::data(this), Self::size(this), __c, __pos)
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_str_u16(
        mut __first: *const i8,
        __last: *const i8,
        mut __dest: *mut u16,
    ) -> *mut u16 {
        while __first != __last {
            __char_traits_base::<u16, u16>::assign(__dest, *__first as u16);
            __dest = __dest.add(1);
            __first = __first.add(1);
        }
        __dest
    }

    // Internal buffer management
    // --------------------------
    //
    // These functions are only responsible for managing the buffer itself, not the value inside the buffer. As such,
    // none of these facilities ensure that there is a null terminator at `data()[size()]`.

    /// Allocate a buffer of __capacity size with __alloc and return it
    #[inline]
    pub unsafe fn __allocate_long_buffer_with_min_capacity(
        __alloc: *mut allocator<u16>,
        __size: usize,
        __min_capacity: usize,
    ) -> basic_string_long<u16, CharTraitsU16> {
        let buffer =
            __allocate_at_least_ref::<allocator<u16>, u16>(__alloc, Self::__align_allocation_size_u16(__min_capacity));
        basic_string_long::new(buffer, __size)
    }

    /// Replace the current buffer with __new_rep. Deallocate the old long buffer if it exists.
    #[inline]
    pub unsafe fn __reset_internal_buffer_u16(this: *mut Self, __new_rep: BasicStringRepU16) {
        if Self::__is_long(this) {
            allocator_traits::<allocator<u16>>::deallocate::<u16>(
                &raw mut (*this).__rep as *mut allocator<u16>,
                Self::__get_long_pointer(this),
                Self::__get_long_cap(this),
            );
        }
        (*this).__rep = __new_rep;
    }

    /// This makes sure that we're using a capacity with some extra alignment, since allocators almost always over-align
    /// the allocations anyways, improving memory usage. More importantly, this ensures that the lowest bit is never set
    /// if __endian_factor == 2, allowing us to store whether we're in the long string inside the lowest bit.
    #[inline]
    pub unsafe fn __align_allocation_size_u16(__size: usize) -> usize {
        let mut guess = Self::__align_it::<8>(__size.wrapping_add(1));
        if guess == (Self::MIN_CAP as i32 + 1) as usize {
            guess += 1;
        }
        guess
    }

    #[inline]
    pub unsafe fn __get_amortized_growth_capacity(this: *mut Self, __required_capacity: usize) -> usize {
        let max_size = Self::max_size_u16(this);
        if __required_capacity > max_size {
            Self::__throw_length_error();
        }
        let current_cap = Self::capacity::<{ Self::MIN_CAP }>(this);
        if current_cap > (max_size / 2).wrapping_sub(16) {
            return max_size;
        }
        __required_capacity.max(2usize.wrapping_mul(current_cap))
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __throw_length_error_2(c"basic_string".as_ptr()) }

    #[inline]
    pub unsafe fn __throw_out_of_range() -> ! { __throw_out_of_range_2(c"basic_string".as_ptr()) }

    #[inline]
    pub unsafe fn __init(this: *mut Self, __s: *const u16, __sz: usize) {
        let p = Self::__init_internal_buffer::<{ Self::MIN_CAP }>(this, __sz);
        __char_traits_base::<u16, u16>::copy(p, __s, __sz);
        __char_traits_base::<u16, u16>::assign(p.add(__sz), 0);
    }

    /// Slow path for the (inlined) copy constructor for 'long' strings.
    /// Always externally instantiated and not inlined.
    /// Requires that __s is zero terminated.
    /// The main reason for this function to exist is because for unstable, we
    /// want to allow inlining of the copy constructor. However, we don't want
    /// to call the __init() functions as those are marked as inline which may
    /// result in over-aggressive inlining by the compiler, where our aim is
    /// to only inline the fast path code directly in the ctor.
    #[inline(never)]
    pub unsafe fn __init_copy_ctor_external_u16(this: *mut Self, __s: *const u16, __sz: usize) {
        let p = Self::__init_internal_buffer::<{ Self::MIN_CAP }>(this, __sz);
        __char_traits_base::<u16, u16>::copy(p, __s, __sz.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn __grow_by_and_replace(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
        __p_new_stuff: *const u16,
    ) {
        let mut buffer = Self::__allocate_long_buffer_with_min_capacity(
            &raw mut (*this).__rep as *mut allocator<u16>,
            0,
            Self::__get_amortized_growth_capacity(this, __old_cap.wrapping_add(__delta_cap)),
        );
        let old_p = Self::__data(this);
        let mut guard = rt::room!(__scope_guard<BasicStringAnnotateNewSizeU16>);
        __make_scope_guard::<BasicStringAnnotateNewSizeU16>(&raw mut guard, BasicStringAnnotateNewSizeU16::new(this));
        if __n_copy != 0 {
            __char_traits_base::<u16, u16>::copy(buffer.__data, old_p, __n_copy);
        }
        if __n_add != 0 {
            __char_traits_base::<u16, u16>::copy(buffer.__data.add(__n_copy), __p_new_stuff, __n_add);
        }
        let sec_cp_sz = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            __char_traits_base::<u16, u16>::copy(
                buffer.__data.add(__n_copy).add(__n_add),
                old_p.add(__n_copy).add(__n_del),
                sec_cp_sz,
            );
        }
        buffer.__size = __n_copy.wrapping_add(__n_add).wrapping_add(sec_cp_sz);
        __char_traits_base::<u16, u16>::assign(buffer.__data.add(buffer.__size), 0);
        Self::__reset_internal_buffer_u16(this, BasicStringRepU16::from_basic_string___long(buffer));
    }

    /// __grow_by is deprecated because it does not set the size. It may not update the size when the size is changed, and it
    /// may also not set the size at all when the string was short initially. This leads to unpredictable size value. It is
    /// not removed or changed to avoid breaking the ABI.
    #[inline]
    pub unsafe fn __grow_by(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut buffer = Self::__allocate_long_buffer_with_min_capacity(
            &raw mut (*this).__rep as *mut allocator<u16>,
            0,
            Self::__get_amortized_growth_capacity(this, __old_cap.wrapping_add(__delta_cap)),
        );
        let old_p = Self::__data(this);
        if __n_copy != 0 {
            __char_traits_base::<u16, u16>::copy(buffer.__data, old_p, __n_copy);
        }
        let sec_cp_sz = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            __char_traits_base::<u16, u16>::copy(
                buffer.__data.add(__n_copy).add(__n_add),
                old_p.add(__n_copy).add(__n_del),
                sec_cp_sz,
            );
        }
        // This is -1 to make sure the caller sets the size properly, since old versions of this function didn't set the size
        // at all.
        buffer.__size = usize::MAX;
        Self::__reset_internal_buffer_u16(this, BasicStringRepU16::from_basic_string___long(buffer));
    }

    /// __assign_no_alias is invoked for assignment operations where we
    /// have proof that the input does not alias the current instance.
    /// For example, operator=(basic_string) performs a 'self' check.
    #[inline(never)]
    pub unsafe fn __assign_no_alias_u16_no___is_short(this: *mut Self, __s: *const u16, __n: usize) -> *mut Self {
        let cap = Self::__get_long_cap(this);
        let size = Self::__get_long_size(this);
        if __n >= cap {
            Self::__grow_by_and_replace(
                this,
                cap.wrapping_sub(1),
                __n.wrapping_sub(cap).wrapping_add(1),
                size,
                0,
                size,
                __n,
                __s,
            );
            return this;
        }
        let mut guard = rt::room!(__scope_guard<BasicStringAnnotateNewSizeU16>);
        __make_scope_guard::<BasicStringAnnotateNewSizeU16>(&raw mut guard, BasicStringAnnotateNewSizeU16::new(this));
        let p = Self::__get_long_pointer(this);
        Self::__set_long_size(this, __n);
        __char_traits_base::<u16, u16>::copy(p, __s, __n);
        __char_traits_base::<u16, u16>::assign(p.add(__n), 0);
        this
    }

    #[inline(never)]
    pub unsafe fn __assign_no_alias_u16_is_short(this: *mut Self, __s: *const u16, __n: usize) -> *mut Self {
        let cap: usize = 11;
        let size = Self::__get_short_size(this);
        if __n >= cap {
            Self::__grow_by_and_replace(this, cap - 1, __n - cap + 1, size, 0, size, __n, __s);
            return this;
        }
        let mut guard = rt::room!(__scope_guard<BasicStringAnnotateNewSizeU16>);
        __make_scope_guard::<BasicStringAnnotateNewSizeU16>(&raw mut guard, BasicStringAnnotateNewSizeU16::new(this));
        let p = Self::__get_short_pointer(this);
        Self::__set_short_size(this, __n);
        __char_traits_base::<u16, u16>::copy(p, __s, __n);
        __char_traits_base::<u16, u16>::assign(p.add(__n), 0);
        this
    }

    #[inline]
    pub unsafe fn __move_assign(this: *mut Self, __str: *mut Self, p2: integral_constant<bool>) {
        if Self::__is_long(this) {
            Self::__reset_internal_buffer_u16(this, BasicStringRepU16::new(rt::zeroed!(BasicStringShortU16)));
        }
        let str_was_short = !Self::__is_long(__str);
        Self::__move_assign_alloc(this, __str);
        (*this).__rep = (*__str).__rep;
        Self::__set_short_size(__str, 0);
        __char_traits_base::<u16, u16>::assign(Self::__get_short_pointer(__str).add(0), 0);
        if !(str_was_short && this != __str) {
            // ASan annotations: was long, so object memory is unpoisoned as new.
            // Or is same as *this, and __annotate_delete() was called.
        }
        // ASan annotations: Guard against `std::string s; s = std::move(s);`
        // You can find more here: https://en.cppreference.com/w/cpp/utility/move
        // Quote: "Unless otherwise specified, all standard library objects that have been moved
        // from are placed in a "valid but unspecified state", meaning the object's class
        // invariants hold (so functions without preconditions, such as the assignment operator,
        // can be safely used on the object after it was moved from):"
        // Quote: "v = std::move(v); // the value of v is unspecified"
        if !Self::__is_long(this) && __str != this {
            // If it is long string, delete was never called on original __str's buffer.
        }
    }

    // append

    #[inline]
    pub unsafe fn append_with_n(this: *mut Self, __s: *const u16, __n: usize) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:2965: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::append received nullptr\n".as_ptr()));
        let cap = Self::capacity::<{ Self::MIN_CAP }>(this);
        let mut sz = Self::size(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__grow_by_and_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, sz, 0, __n, __s);
            return this;
        }
        if __n == 0 {
            return this;
        }
        let p = Self::__data(this);
        __char_traits_base::<u16, u16>::copy(p.add(sz), __s, __n);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        __char_traits_base::<u16, u16>::assign(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, __c: u16) {
        let mut is_short = !Self::__is_long(this);
        let cap: usize;
        let sz: usize;
        if is_short {
            cap = (Self::MIN_CAP as i32 - 1) as usize;
            sz = Self::__get_short_size(this);
        } else {
            cap = Self::__get_long_cap(this).wrapping_sub(1);
            sz = Self::__get_long_size(this);
        }
        if sz == cap {
            Self::__grow_by_without_replace(this, cap, 1, sz, sz, 0, 0);
            is_short = false; // the string is always long after __grow_by
        }
        let mut p: *mut u16;
        if is_short {
            p = Self::__get_short_pointer(this).add(sz);
            Self::__set_short_size(this, sz.wrapping_add(1));
        } else {
            p = Self::__get_long_pointer(this).add(sz);
            Self::__set_long_size(this, sz.wrapping_add(1));
        }
        __char_traits_base::<u16, u16>::assign(p, __c);
        p = p.add(1);
        __char_traits_base::<u16, u16>::assign(p, 0);
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, __requested_capacity: usize) {
        if __requested_capacity > Self::max_size_u16(this) {
            Self::__throw_length_error();
        }
        // Make sure reserve(n) never shrinks. This is technically only required in C++20
        // and later (since P0966R1), however we provide consistent behavior in all Standard
        // modes because this function is instantiated in the shared library.
        if __requested_capacity <= Self::capacity::<{ Self::MIN_CAP }>(this) {
            return;
        }
        rt::object!(g = BasicStringAnnotationGuardU16::construct(this));
        let buffer = Self::__allocate_long_buffer_with_min_capacity(
            &raw mut (*this).__rep as *mut allocator<u16>,
            Self::size(this),
            __requested_capacity,
        );
        __char_traits_base::<u16, u16>::copy(buffer.__data, Self::data_mut(this), buffer.__size.wrapping_add(1));
        Self::__reset_internal_buffer_u16(this, BasicStringRepU16::from_basic_string___long(buffer));
    }
}

impl rt::Destroy for BasicStringU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicStringU16) { BasicStringU16::destroy_u16(this) }
}

// operator==

#[inline]
pub unsafe fn eq(__lhs: *const BasicStringU16, __rhs: *const BasicStringU16) -> bool {
    let lhs_sz = BasicStringU16::size(__lhs);
    lhs_sz == BasicStringU16::size(__rhs)
        && CharTraitsU16::compare(BasicStringU16::data(__lhs), BasicStringU16::data(__rhs), lhs_sz) == 0
}

#[inline]
pub unsafe fn cmp(__lhs: *const BasicStringU16, __rhs: *const BasicStringU16) -> strong_ordering {
    string_view::cmp::<u16, CharTraitsU16>(
        BasicStringU16::to_u16string_view(__lhs),
        BasicStringU16::to_u16string_view(__rhs),
    )
}

// basic_string

// operator +

#[inline]
pub unsafe fn __concatenate_strings(
    ret: *mut BasicStringU16,
    __alloc: allocator<u16>,
    __str1: basic_string_view<u16, CharTraitsU16>,
    __str2: basic_string_view<u16, CharTraitsU16>,
) {
    BasicStringU16::construct_with___uninitialized_size_tag::<{ BasicStringU16::MIN_CAP }>(
        ret,
        rt::zeroed!(__uninitialized_size_tag),
        __str1.size().wrapping_add(__str2.size()),
        allocator_traits::<allocator<u16>>::select_on_container_copy_construction(__alloc),
    );
    let _r = rt::guard(ret);
    let ptr = BasicStringU16::__data(ret);
    __char_traits_base::<u16, u16>::copy(ptr, __str1.data(), __str1.size());
    __char_traits_base::<u16, u16>::copy(ptr.add(__str1.size()), __str2.data(), __str2.size());
    __char_traits_base::<u16, u16>::assign(ptr.add(__str1.size().wrapping_add(__str2.size())), 0);
    core::mem::forget(_r);
}

#[inline]
pub unsafe fn add(ret: *mut BasicStringU16, __lhs: *const BasicStringU16, __rhs: *const BasicStringU16) {
    __concatenate_strings(
        ret,
        BasicStringU16::get_allocator(__lhs),
        BasicStringU16::to_u16string_view(__lhs),
        BasicStringU16::to_u16string_view(__rhs),
    );
}

#[inline]
pub unsafe fn add_string(ret: *mut basic_string<i8>, __lhs: *const basic_string<i8>, __rhs: i8) {
    string::__concatenate_strings(
        ret,
        <basic_string<i8>>::get_allocator(__lhs),
        <basic_string<i8>>::to_string_view(__lhs),
        basic_string_view::<i8, CharTraitsI8>::with_s(&raw const __rhs, 1),
    );
}

#[inline]
pub unsafe fn add_string_string(
    ret: *mut basic_string<i8>,
    __lhs: *const basic_string<i8>,
    __rhs: *mut basic_string<i8>,
) {
    <basic_string<i8>>::construct_move(ret, <basic_string<i8>>::insert(__rhs, 0, __lhs));
}

#[inline]
pub unsafe fn add_string_move(ret: *mut basic_string<i8>, __lhs: *mut basic_string<i8>, __rhs: i8) {
    <basic_string<i8>>::push_back(__lhs, __rhs);
    <basic_string<i8>>::construct_move(ret, __lhs);
}
