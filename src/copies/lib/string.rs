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
use crate::lib::{iterator, memory};
use crate::lib::algorithm::__find_end_classic_2;
use crate::lib::compare::{CmpUnspecifiedParam, le_2, strong_ordering};
use crate::lib::iterator::{__wrap_iter, distance, eq_wrap_iter, sub_wrap_iter};
use crate::lib::memory::{__allocate_at_least_mut, __to_address, allocator, allocator_traits};
use crate::lib::stdexcept::{__throw_length_error_2, __throw_out_of_range_2};
use crate::lib::string::{
    AnnotateNewSizeU16, AnnotationGuardU16, BasicStringRepU16, BasicStringShortI8, CharTraitsI8, CharTraitsU16,
    InitWithSentinelClosure, InitWithSizeClosure, __char_traits_base, __init_with_sentinel_tag, __str_find,
    __str_find_with_n, __uninitialized_size_tag, basic_string_long, basic_string_rep, basic_string_short, string,
    u16string,
};
use crate::lib::string_view::{__assume_valid, string_view, u16string_view};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{
    ExceptionGuardNoexceptionsInitWithSizeClosure_2, __exception_guard_noexceptions, __make_exception_guard,
    __make_scope_guard, __scope_guard,
};
use rt::{Place as _, Ptr, Text as _};

impl __char_traits_base<u16, u16> {
    #[inline]
    pub unsafe fn eq(__lhs: u16, __rhs: u16) -> bool { __lhs == __rhs }

    #[inline]
    pub unsafe fn lt(__lhs: u16, __rhs: u16) -> bool { __lhs < __rhs }
}

#[inline]
pub unsafe fn __str_rfind_i8(__p: Ptr<i8>, __sz: usize, __s: Ptr<i8>, mut __pos: usize, __n: usize) -> usize {
    __pos = __pos.min(__sz);
    if __n < __sz.wrapping_sub(__pos) {
        __pos = __pos.wrapping_add(__n);
    } else {
        __pos = __sz;
    }
    let r = __find_end_classic_2(__p, __p.add(__pos), __s, __s.add(__n), Some(CharTraitsI8::eq_2));
    if __n > 0 && r == __p.add(__pos) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_rfind_u16(__p: Ptr<u16>, __sz: usize, __s: Ptr<u16>, mut __pos: usize, __n: usize) -> usize {
    __pos = __pos.min(__sz);
    if __n < __sz.wrapping_sub(__pos) {
        __pos = __pos.wrapping_add(__n);
    } else {
        __pos = __sz;
    }
    let r = __find_end_classic_2(__p, __p.add(__pos), __s, __s.add(__n), Some(__char_traits_base::<u16, u16>::eq));
    if __n > 0 && r == __p.add(__pos) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

pub type BasicStringEnumU16 = u32;
impl u16string {
    pub const MIN_CAP: BasicStringEnumU16 =
        if (size_of::<basic_string_long<u16, CharTraitsU16>>() - 1) / size_of::<u16>() > 2 {
            ((size_of::<basic_string_long<u16, CharTraitsU16>>() - 1) / size_of::<u16>()) as u32
        } else {
            2
        };
}

impl string {
    #[inline]
    pub unsafe fn with_str(__str: Ptr<Self>, __a: allocator<i8>) -> Self {
        let mut this = Self { __rep: rt::room!(basic_string_rep<i8>), _of: PhantomData };
        // copy, not move
        if __str.__is_long_i8() && !memory::eq(__a, allocator::<i8> { _empty: 0, _of: PhantomData }) {
            this.__init(__str.__get_long_pointer_mut(), __str.__get_long_size());
        } else {
            if !__str.__is_long_i8() {}
            this.__rep = __str.__rep;
            __str.m().__rep = rt::zeroed!(basic_string_rep<i8>);
            if !this.__is_long_i8() && this.p() != __str {}
        }
        this
    }

    #[inline]
    pub unsafe fn assign_2(&self, __t: string_view) -> Ptr<Self> {
        let sv = __t;
        self.assign(sv)
    }

    #[inline]
    pub unsafe fn add_assign_string_view(&self, __t: string_view) -> Ptr<Self> {
        let sv = __t;
        self.append_string_view(sv)
    }

    #[inline]
    pub unsafe fn append_string_view(&self, __t: string_view) -> Ptr<Self> {
        let sv = __t;
        self.append_with_n(sv.data(), sv.size())
    }

    #[inline]
    pub unsafe fn append_with_last_str_wrap_iter(
        &self,
        __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> Ptr<Self> {
        let sz = self.size();
        let cap = self.capacity::<{ Self::MIN_CAP }>();
        let n = distance(__first, __last) as usize;
        if n == 0 {
            return self.p();
        }
        if !self.__addr_in_range(__first.deref()) {
            if cap.wrapping_sub(sz) < n {
                self.__grow_by_without_replace(cap, sz.wrapping_add(n).wrapping_sub(cap), sz, sz, 0, 0);
            }
            let end = Self::__copy_non_overlapping_range_str_wrap_iter(__first, __last, self.__data().add(sz));
            CharTraitsI8::assign_2(end, 0);
            self.__set_size(sz.wrapping_add(n));
            self.p()
        } else {
            rt::scoped!(
                Self,
                temp = Self::with_first(__first, __last, allocator::<i8> { _empty: 0, _of: PhantomData })
            );
            self.append_with_n(temp.data(), temp.size())
        }
    }

    #[inline]
    pub unsafe fn front_mut(&self) -> Ptr<i8> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1400: libc++ Hardening assertion !empty() failed: string::front(): string is empty\n".as_ptr()
                    as *mut i8
            )
        );
        self.__get_pointer_mut()
    }

    #[inline]
    pub unsafe fn back(&self) -> Ptr<i8> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1415: libc++ Hardening assertion !empty() failed: string::back(): string is empty\n".as_ptr()
                    as *mut i8
            )
        );
        self.data().add(self.size()).sub(1)
    }

    #[inline]
    pub unsafe fn assign(&self, __t: string_view) -> Ptr<Self> {
        let sv = __t;
        self.assign_value::<{ Self::MIN_CAP }, CharTraitsI8>(sv.data(), sv.size())
    }

    #[inline]
    pub unsafe fn assign_string(&self, __str: Ptr<Self>) -> Ptr<Self> { self.assign_str_str_2(__str) }

    #[inline]
    pub unsafe fn insert(&self, __pos1: usize, __str: Ptr<Self>) -> Ptr<Self> {
        self.insert_value_with_n(__pos1, __str.data(), __str.size())
    }

    #[inline]
    pub unsafe fn insert_str_str(
        &self,
        __pos: __wrap_iter<Ptr<i8>>,
        __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        let n = distance(__first, __last) as usize;
        self.__insert_with_size_wrap_iter(__pos, __first, __last, n)
    }

    #[inline]
    pub unsafe fn find_string_view(&self, __t: string_view, __pos: usize) -> usize {
        let sv = __t;
        self.find_with_n(sv.data(), __pos, sv.size())
    }

    #[inline]
    pub unsafe fn find_last_of_i8(&self, __c: i8, __pos: usize) -> usize { self.rfind_2(__c, __pos) }

    // compare

    #[inline]
    pub unsafe fn compare(&self, __str: Ptr<Self>) -> i32 { self.compare_string_view(__str.to_basic_string_view()) }

    #[inline]
    pub unsafe fn compare_string_view(&self, __t: string_view) -> i32 {
        let sv = __t;
        let lhs_sz = self.size();
        let rhs_sz = sv.size();
        let result = CharTraitsI8::compare_2(self.data(), sv.data(), lhs_sz.min(rhs_sz));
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
    pub unsafe fn ends_with(&self, __sv: string_view) -> bool {
        string_view::with___assume_valid(rt::zeroed!(__assume_valid<i8>), self.data(), self.size()).ends_with(__sv)
    }

    #[inline]
    pub unsafe fn ends_with_str(&self, __s: Ptr<i8>) -> bool { self.ends_with(string_view::from_value(__s)) }

    /// Copy [__first, __last) into [__dest, __dest + (__last - __first)). Assumes that the ranges don't overlap.
    #[inline]
    pub unsafe fn __copy_non_overlapping_range_str(
        mut __first: Ptr<u8>,
        __last: Ptr<u8>,
        mut __dest: Ptr<i8>,
    ) -> Ptr<i8> {
        while __first != __last {
            CharTraitsI8::assign_2(__dest, *__first as i8);
            __dest = __dest.add(1);
            __first = __first.add(1);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_str_wrap_iter(
        __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
        __dest: Ptr<i8>,
    ) -> Ptr<i8> {
        CharTraitsI8::copy_2(__dest, __to_address(__first), sub_wrap_iter(__last, __first) as usize);
        __dest.offset(sub_wrap_iter(__last, __first))
    }

    #[inline]
    pub unsafe fn __insert_from_safe_copy_str(
        &self,
        __n: usize,
        __ip: usize,
        __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        let mut sz = self.size();
        let cap = self.capacity::<{ Self::MIN_CAP }>();
        let p: Ptr<i8>;
        if cap.wrapping_sub(sz) >= __n {
            p = self.__data();
            let n_move = sz.wrapping_sub(__ip);
            if n_move != 0 {
                CharTraitsI8::move__2(p.add(__ip).add(__n), p.add(__ip), n_move);
            }
        } else {
            self.__grow_by_without_replace(cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __ip, 0, __n);
            p = self.__get_long_pointer_mut();
        }
        sz = sz.wrapping_add(__n);
        self.__set_size(sz);
        CharTraitsI8::assign_2(p.add(sz), 0);
        Self::__copy_non_overlapping_range_str_wrap_iter(__first, __last, p.add(__ip));
        self.begin_mut().add(__ip as isize)
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_str(&self, mut __first: Ptr<i8>, __last: Ptr<i8>) {
        self.m().__rep = rt::zeroed!(basic_string_rep<i8>);
        rt::local!(__exception_guard_noexceptions<InitWithSentinelClosure<Ptr<i8>>>, mut guard = __make_exception_guard::<InitWithSentinelClosure<Ptr<i8>>, __exception_guard_noexceptions<InitWithSentinelClosure<Ptr<i8>>>>(InitWithSentinelClosure::<Ptr<i8>> { this_: self.p(), _of: PhantomData }));
        while __first != __last {
            self.push_back(*__first);
            __first = __first.add(1);
        }
        guard.__complete();
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_str_wrap_iter(
        &self,
        __first: __wrap_iter<Ptr<u8>>,
        __last: __wrap_iter<Ptr<u8>>,
    ) {
        self.m().__rep = rt::zeroed!(basic_string_rep<i8>);
        rt::local!(__exception_guard_noexceptions<InitWithSentinelClosure<__wrap_iter<Ptr<u8>>>>, mut guard = __make_exception_guard::<InitWithSentinelClosure<__wrap_iter<Ptr<u8>>>, __exception_guard_noexceptions<InitWithSentinelClosure<__wrap_iter<Ptr<u8>>>>>(InitWithSentinelClosure::<__wrap_iter<Ptr<u8>>> { this_: self.p(), _of: PhantomData }));
        while !eq_wrap_iter(__first, __last) {
            self.push_back(*__first.deref() as i8);
            __first.inc();
        }
        guard.__complete();
    }

    #[inline]
    pub unsafe fn __init_with_size_str_wrap_iter(
        &self,
        __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
        __sz: usize,
    ) {
        let p = self.__init_internal_buffer_i8(__sz);
        rt::local!(ExceptionGuardNoexceptionsInitWithSizeClosure_2, mut guard = __make_exception_guard::<InitWithSizeClosure<i8, CharTraitsI8, __wrap_iter<Ptr<i8>>>, ExceptionGuardNoexceptionsInitWithSizeClosure_2>(InitWithSizeClosure::<i8, CharTraitsI8, __wrap_iter<Ptr<i8>>, BasicStringShortI8> { this_: self.p(), _of: PhantomData }));
        let end = Self::__copy_non_overlapping_range_str_wrap_iter(__first, __last, p);
        CharTraitsI8::assign_2(end, 0);
        guard.__complete();
    }

    #[inline]
    pub unsafe fn __insert_with_size_2(
        &self,
        __pos: __wrap_iter<Ptr<i8>>,
        __first: Ptr<i8>,
        __last: Ptr<i8>,
        __n: usize,
    ) -> __wrap_iter<Ptr<i8>> {
        let ip = sub_wrap_iter(__pos, self.begin_mut()) as usize;
        if __n == 0 {
            return self.begin_mut().add(ip as isize);
        }
        if !self.__addr_in_range(__first) {
            self.__insert_from_safe_copy(__n, ip, __first, __last)
        } else {
            rt::scoped!(
                Self,
                temp = Self::with___init_with_sentinel_tag(
                    rt::zeroed!(__init_with_sentinel_tag),
                    __first,
                    __last,
                    allocator::<i8> { _empty: 0, _of: PhantomData }
                )
            );
            self.__insert_from_safe_copy_str(__n, ip, temp.begin(), temp.end())
        }
    }

    #[inline]
    pub unsafe fn __insert_with_size_wrap_iter(
        &self,
        __pos: __wrap_iter<Ptr<i8>>,
        __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
        __n: usize,
    ) -> __wrap_iter<Ptr<i8>> {
        let ip = sub_wrap_iter(__pos, self.begin_mut()) as usize;
        if __n == 0 {
            return self.begin_mut().add(ip as isize);
        }
        if !self.__addr_in_range(__first.deref()) {
            self.__insert_from_safe_copy_str(__n, ip, __first, __last)
        } else {
            rt::scoped!(
                Self,
                temp = Self::with___init_with_sentinel_tag(
                    rt::zeroed!(__init_with_sentinel_tag),
                    __first,
                    __last,
                    allocator::<i8> { _empty: 0, _of: PhantomData }
                )
            );
            self.__insert_from_safe_copy_str(__n, ip, temp.begin(), temp.end())
        }
    }

    #[inline]
    pub unsafe fn erase_with_last(
        &self,
        __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        rt::check!(le_2(iterator::cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3312: libc++ Hardening assertion __first <= __last failed: string::erase(first, last) called with invalid range\n".as_ptr() as *mut i8));
        let b = self.begin_mut();
        let r = sub_wrap_iter(__first, b) as usize;
        self.erase_usize(r, sub_wrap_iter(__last, __first) as usize);
        b.add(r as isize)
    }
}

impl u16string {
    #[inline]
    pub unsafe fn with_value(__s: Ptr<u16>, __a: allocator<u16>) -> Self {
        let this = Self { __rep: rt::room!(BasicStringRepU16), _of: PhantomData };
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1012: libc++ Hardening assertion __s != nullptr failed: basic_string(const char*, allocator) detected nullptr\n".as_ptr() as *mut i8));
        this.__init(__s, CharTraitsU16::length(__s));
        this
    }

    #[inline]
    pub unsafe fn with_str_str(__str: Ptr<Self>, __pos: usize, __n: usize, __a: allocator<u16>) -> Self {
        let this = Self { __rep: rt::room!(BasicStringRepU16), _of: PhantomData };
        let str_sz = __str.size();
        if __pos > str_sz {
            Self::__throw_out_of_range();
        }
        this.__init(__str.data().add(__pos), __n.min(str_sz.wrapping_sub(__pos)));
        this
    }

    #[inline]
    pub unsafe fn max_size_u16(&self) -> usize {
        let m =
            allocator_traits::<allocator<u16>>::max_size::<_, u16>(allocator::<u16> { _empty: 0, _of: PhantomData });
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
    pub unsafe fn substr(&self, ret: Ptr<Self>, __pos: usize, __n: usize) {
        *ret.m() = Self::with_str_str(self.p(), __pos, __n, rt::zeroed!(allocator<u16>));
    }

    // find

    #[inline]
    pub unsafe fn find_u16(&self, __str: Ptr<Self>, __pos: usize) -> usize {
        self.find_with_n_u16(__str.data(), __pos, __str.size())
    }

    #[inline]
    pub unsafe fn find_with_n_u16(&self, __s: Ptr<u16>, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1758: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find(): received nullptr\n".as_ptr() as *mut i8));
        __str_find_with_n::<_, CharTraitsU16>(self.data(), self.size(), __s, __pos, __n)
    }

    #[inline]
    pub unsafe fn find_u16_2(&self, __c: u16, __pos: usize) -> usize {
        __str_find::<_, CharTraitsU16>(self.data(), self.size(), __c, __pos)
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range(__first: Ptr<u16>, __last: Ptr<u16>, __dest: Ptr<u16>) -> Ptr<u16> {
        __char_traits_base::<u16, u16>::copy(__dest, __first, rt::ptr_diff(__last, __first) as usize);
        __dest.offset(rt::ptr_diff(__last, __first))
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_str(
        mut __first: Ptr<i8>,
        __last: Ptr<i8>,
        mut __dest: Ptr<u16>,
    ) -> Ptr<u16> {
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

    #[cfg(not(feature = "libv8.so"))]
    /// Allocate a buffer of __capacity size with __alloc and return it
    #[inline]
    pub unsafe fn __allocate_long_buffer_with_min_capacity(
        __alloc: Ptr<allocator<u16>>,
        __size: usize,
        __min_capacity: usize,
    ) -> basic_string_long<u16, CharTraitsU16> {
        let buffer = __allocate_at_least_mut(__alloc, Self::__align_allocation_size_u16(__min_capacity));
        basic_string_long::new(buffer, __size)
    }

    /// Replace the current buffer with __new_rep. Deallocate the old long buffer if it exists.
    #[inline]
    pub unsafe fn __reset_internal_buffer_u16(&self, __new_rep: BasicStringRepU16) {
        if self.__is_long() {
            allocator_traits::<allocator<u16>>::deallocate(
                self.__rep.p().cast(),
                self.__get_long_pointer_mut(),
                self.__get_long_cap(),
            );
        }
        self.m().__rep = __new_rep;
    }

    /// This makes sure that we're using a capacity with some extra alignment, since allocators almost always over-align
    /// the allocations anyways, improving memory usage. More importantly, this ensures that the lowest bit is never set
    /// if __endian_factor == 2, allowing us to store whether we're in the long string inside the lowest bit.
    #[inline]
    pub unsafe fn __align_allocation_size_u16(__size: usize) -> usize {
        let mut guess = Self::__align_it::<8>(__size.wrapping_add(1));
        if guess == (Self::MIN_CAP as i32 + 1) as usize {
            guess = guess.wrapping_add(1);
        }
        guess
    }

    #[inline]
    pub unsafe fn __get_amortized_growth_capacity(&self, __required_capacity: usize) -> usize {
        let max_size = self.max_size_u16();
        if __required_capacity > max_size {
            Self::__throw_length_error();
        }
        let current_cap = self.capacity::<{ Self::MIN_CAP }>();
        if current_cap > (max_size / 2).wrapping_sub(16) {
            return max_size;
        }
        __required_capacity.max(2usize.wrapping_mul(current_cap))
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __throw_length_error_2(c"basic_string".p()) }

    #[inline]
    pub unsafe fn __throw_out_of_range() -> ! { __throw_out_of_range_2(c"basic_string".p()) }

    #[inline]
    pub unsafe fn __init(&self, __s: Ptr<u16>, __sz: usize) {
        let p = self.__init_internal_buffer::<{ Self::MIN_CAP }>(__sz);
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
    pub unsafe fn __init_copy_ctor_external(&self, __s: Ptr<u16>, __sz: usize) {
        let p = self.__init_internal_buffer::<{ Self::MIN_CAP }>(__sz);
        __char_traits_base::<u16, u16>::copy(p, __s, __sz.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn __grow_by_and_replace(
        &self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
        __p_new_stuff: Ptr<u16>,
    ) {
        let mut buffer = Self::__allocate_long_buffer_with_min_capacity(
            self.__rep.p().cast(),
            0,
            self.__get_amortized_growth_capacity(__old_cap.wrapping_add(__delta_cap)),
        );
        let old_p = self.__data();
        rt::local!(__scope_guard<AnnotateNewSizeU16>, mut guard = __make_scope_guard::<AnnotateNewSizeU16>(AnnotateNewSizeU16::new(self.p())));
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
        self.__reset_internal_buffer_u16(BasicStringRepU16::from_basic_string___long(buffer));
    }

    /// __grow_by is deprecated because it does not set the size. It may not update the size when the size is changed, and it
    /// may also not set the size at all when the string was short initially. This leads to unpredictable size value. It is
    /// not removed or changed to avoid breaking the ABI.
    #[inline]
    pub unsafe fn __grow_by(
        &self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut buffer = Self::__allocate_long_buffer_with_min_capacity(
            self.__rep.p().cast(),
            0,
            self.__get_amortized_growth_capacity(__old_cap.wrapping_add(__delta_cap)),
        );
        let old_p = self.__data();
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
        self.__reset_internal_buffer_u16(BasicStringRepU16::from_basic_string___long(buffer));
    }

    #[inline]
    pub unsafe fn __grow_by_without_replace(
        &self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        rt::local!(__scope_guard<AnnotateNewSizeU16>, mut guard = __make_scope_guard::<AnnotateNewSizeU16>(AnnotateNewSizeU16::new(self.p())));
        self.__grow_by(__old_cap, __delta_cap, __old_sz, __n_copy, __n_del, __n_add);
        // Due to the ABI of __grow_by we have to set the size after calling it.
        self.__set_long_size(__old_sz.wrapping_sub(__n_del).wrapping_add(__n_add));
    }

    /// __assign_no_alias is invoked for assignment operations where we
    /// have proof that the input does not alias the current instance.
    /// For example, operator=(basic_string) performs a 'self' check.
    #[inline(never)]
    pub unsafe fn __assign_no_alias_u16_no___is_short(&self, __s: Ptr<u16>, __n: usize) -> Ptr<Self> {
        let cap = self.__get_long_cap();
        let size = self.__get_long_size();
        if __n >= cap {
            self.__grow_by_and_replace(
                cap.wrapping_sub(1),
                __n.wrapping_sub(cap).wrapping_add(1),
                size,
                0,
                size,
                __n,
                __s,
            );
            return self.p();
        }
        rt::local!(__scope_guard<AnnotateNewSizeU16>, mut guard = __make_scope_guard::<AnnotateNewSizeU16>(AnnotateNewSizeU16::new(self.p())));
        let p = self.__get_long_pointer_mut();
        self.__set_long_size(__n);
        __char_traits_base::<u16, u16>::copy(p, __s, __n);
        __char_traits_base::<u16, u16>::assign(p.add(__n), 0);
        self.p()
    }

    #[inline(never)]
    pub unsafe fn __assign_no_alias_u16_is_short(&self, __s: Ptr<u16>, __n: usize) -> Ptr<Self> {
        let cap: usize = 11;
        let size = self.__get_short_size();
        if __n >= cap {
            self.__grow_by_and_replace(
                cap.wrapping_sub(1),
                __n.wrapping_sub(cap).wrapping_add(1),
                size,
                0,
                size,
                __n,
                __s,
            );
            return self.p();
        }
        rt::local!(__scope_guard<AnnotateNewSizeU16>, mut guard = __make_scope_guard::<AnnotateNewSizeU16>(AnnotateNewSizeU16::new(self.p())));
        let p = self.__get_short_pointer_mut();
        self.__set_short_size(__n);
        __char_traits_base::<u16, u16>::copy(p, __s, __n);
        __char_traits_base::<u16, u16>::assign(p.add(__n), 0);
        self.p()
    }

    #[inline]
    pub unsafe fn assign_str_str(&self, __str: Ptr<Self>) -> Ptr<Self> {
        if self.p() == __str {
            return self.p();
        }
        if self.__is_long() {
            return self.__assign_no_alias_u16_no___is_short(__str.data(), __str.size());
        }
        if __str.__is_long() {
            return self.__assign_no_alias_u16_is_short(__str.data(), __str.size());
        }
        rt::local!(__scope_guard<AnnotateNewSizeU16>, mut guard = __make_scope_guard::<AnnotateNewSizeU16>(AnnotateNewSizeU16::new(self.p())));
        self.m().__rep = __str.__rep;
        self.p()
    }

    #[inline]
    pub unsafe fn __move_assign(&self, __str: Ptr<Self>, p2: false_type) {
        if self.__is_long() {
            self.__reset_internal_buffer_u16(BasicStringRepU16::new(
                rt::zeroed!(basic_string_short<u16, CharTraitsU16, 11, 1>),
            ));
        }
        let str_was_short = !__str.__is_long();
        self.__move_assign_alloc(__str);
        self.m().__rep = __str.__rep;
        __str.__set_short_size(0);
        __char_traits_base::<u16, u16>::assign(__str.__get_short_pointer_mut().add(0), 0);
        if !(str_was_short && self.p() != __str) {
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
        if !self.__is_long() && __str != self.p() {
            // If it is long string, delete was never called on original __str's buffer.
        }
    }

    // append

    #[inline]
    pub unsafe fn append_with_n(&self, __s: Ptr<u16>, __n: usize) -> Ptr<Self> {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:2965: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::append received nullptr\n".as_ptr() as *mut i8));
        let cap = self.capacity::<{ Self::MIN_CAP }>();
        let mut sz = self.size();
        if cap.wrapping_sub(sz) < __n {
            self.__grow_by_and_replace(cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, sz, 0, __n, __s);
            return self.p();
        }
        if __n == 0 {
            return self.p();
        }
        let p = self.__data();
        __char_traits_base::<u16, u16>::copy(p.add(sz), __s, __n);
        sz = sz.wrapping_add(__n);
        self.__set_size(sz);
        __char_traits_base::<u16, u16>::assign(p.add(sz), 0);
        self.p()
    }

    #[inline]
    pub unsafe fn push_back(&self, __c: u16) {
        let mut is_short = !self.__is_long();
        let cap: usize;
        let sz: usize;
        if is_short {
            cap = (Self::MIN_CAP as i32 - 1) as usize;
            sz = self.__get_short_size();
        } else {
            cap = self.__get_long_cap().wrapping_sub(1);
            sz = self.__get_long_size();
        }
        if sz == cap {
            self.__grow_by_without_replace(cap, 1, sz, sz, 0, 0);
            is_short = false; // the string is always long after __grow_by
        }
        let mut p: Ptr<u16>;
        if is_short {
            p = self.__get_short_pointer_mut().add(sz);
            self.__set_short_size(sz.wrapping_add(1));
        } else {
            p = self.__get_long_pointer_mut().add(sz);
            self.__set_long_size(sz.wrapping_add(1));
        }
        __char_traits_base::<u16, u16>::assign(p, __c);
        p = p.add(1);
        __char_traits_base::<u16, u16>::assign(p, 0);
    }

    #[inline]
    pub unsafe fn reserve(&self, __requested_capacity: usize) {
        if __requested_capacity > self.max_size_u16() {
            Self::__throw_length_error();
        }
        // Make sure reserve(n) never shrinks. This is technically only required in C++20
        // and later (since P0966R1), however we provide consistent behavior in all Standard
        // modes because this function is instantiated in the shared library.
        if __requested_capacity <= self.capacity::<{ Self::MIN_CAP }>() {
            return;
        }
        let _g = rt::scoped(AnnotationGuardU16::new(self.p()));
        let buffer =
            Self::__allocate_long_buffer_with_min_capacity(self.__rep.p().cast(), self.size(), __requested_capacity);
        __char_traits_base::<u16, u16>::copy(buffer.__data, self.data_mut(), buffer.__size.wrapping_add(1));
        self.__reset_internal_buffer_u16(BasicStringRepU16::from_basic_string___long(buffer));
    }
}

// operator==

#[inline]
pub unsafe fn eq(__lhs: Ptr<u16string>, __rhs: Ptr<u16string>) -> bool {
    let lhs_sz = __lhs.size();
    lhs_sz == __rhs.size() && CharTraitsU16::compare(__lhs.data(), __rhs.data(), lhs_sz) == 0
}

#[inline]
pub unsafe fn cmp(__lhs: Ptr<u16string>, __rhs: Ptr<u16string>) -> strong_ordering {
    crate::lib::string_view::cmp(__lhs.to_basic_string_view(), __rhs.to_basic_string_view())
}

// basic_string

// operator +

#[inline]
pub unsafe fn __concatenate_strings(
    ret: Ptr<u16string>,
    __alloc: allocator<u16>,
    __str1: u16string_view,
    __str2: u16string_view,
) {
    *ret.m() = u16string::with___uninitialized_size_tag::<{ u16string::MIN_CAP }>(
        rt::zeroed!(__uninitialized_size_tag),
        __str1.size().wrapping_add(__str2.size()),
        allocator_traits::select_on_container_copy_construction(__alloc),
    );
    let _r = rt::guard(ret);
    let ptr = ret.__data();
    __char_traits_base::<u16, u16>::copy(ptr, __str1.data(), __str1.size());
    __char_traits_base::<u16, u16>::copy(ptr.add(__str1.size()), __str2.data(), __str2.size());
    __char_traits_base::<u16, u16>::assign(ptr.add(__str1.size().wrapping_add(__str2.size())), 0);
    core::mem::forget(_r);
}

#[inline]
pub unsafe fn add_copy(ret: Ptr<string>, __lhs: Ptr<string>, mut __rhs: i8) {
    crate::lib::string::__concatenate_strings(
        ret,
        __lhs.get_allocator(),
        __lhs.to_basic_string_view(),
        string_view::with_value(__rhs.p(), 1),
    );
}

#[inline]
pub unsafe fn add_copy_string(ret: Ptr<string>, __lhs: Ptr<string>, __rhs: Ptr<string>) {
    *ret.m() = string::new_move(__rhs.insert(0, __lhs));
}

#[inline]
pub unsafe fn add(ret: Ptr<string>, __lhs: Ptr<string>, __rhs: i8) {
    __lhs.push_back(__rhs);
    *ret.m() = string::new_move(__lhs);
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/string.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
