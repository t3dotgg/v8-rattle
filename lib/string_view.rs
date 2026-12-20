// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/string_view

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::fast::scope;
use crate::imports::__libcpp_verbose_abort;
use crate::lib::compare::strong_ordering;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::Cmp;
use crate::lib::stdexcept::{__throw_out_of_range, __throw_out_of_range_2};
use crate::lib::string::{CharTraitsI32, CharTraitsI8, Compare, Length};
use crate::src::base::address_region;

/// TODO: This is a workaround for some vendors to carry a downstream diff to accept `nullptr` in
///       string_view constructors. This can be refactored when this exact form isn't needed anymore.
#[inline]
pub unsafe fn __char_traits_length_checked<T: Copy, _Traits: Copy>(__s: *const T) -> usize
where
    _Traits: Length<T>,
{
    // This needs to be a single statement for C++11 constexpr
    rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:278: libc++ Hardening assertion __s != nullptr failed: null pointer passed to non-null argument of char_traits<...>::length\n".as_ptr()));
    <_Traits as Length<T>>::length(__s)
}

#[inline]
pub unsafe fn __char_traits_length_checked_i8(__s: *const i8) -> usize {
    // This needs to be a single statement for C++11 constexpr
    rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:278: libc++ Hardening assertion __s != nullptr failed: null pointer passed to non-null argument of char_traits<...>::length\n".as_ptr()));
    CharTraitsI8::length(__s)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string_view<_CharT, _Traits> {
    pub __data: *const _CharT,
    pub __size: usize,
    pub _of: std::marker::PhantomData<_Traits>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assume_valid<_CharT, _Traits = CharTraitsI8> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_CharT, _Traits)>,
}

impl basic_string_view<i8, CharTraitsI8> {
    /// [string.view.cons], construct/copy
    #[inline]
    pub unsafe fn new() -> Self { Self { __data: std::ptr::null::<i8>(), __size: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn with_begin(__begin: *mut i8, __end: *mut i8) -> Self {
        let this =
            Self { __data: __begin, __size: rt::ptr_diff(__end, __begin) as usize, _of: std::marker::PhantomData };
        rt::check!(rt::ptr_diff(__end, __begin) >= 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:343: libc++ Hardening assertion (__end - __begin) >= 0 failed: std::string_view::string_view(iterator, sentinel) received invalid range\n".as_ptr()));
        this
    }

    /// [string.view.iterators], iterators
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter<*const i8> { self.cbegin() }

    #[inline]
    pub unsafe fn end(self) -> __wrap_iter<*const i8> { self.cend() }

    #[inline]
    pub unsafe fn cbegin(self) -> __wrap_iter<*const i8> { __wrap_iter::<*const i8>::with_x(self.__data) }

    #[inline]
    pub unsafe fn cend(self) -> __wrap_iter<*const i8> {
        __wrap_iter::<*const i8>::with_x(self.__data.add(self.__size))
    }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size == 0 }

    /// [string.view.access], element access
    #[inline]
    pub unsafe fn index(self, __pos: usize) -> *const i8 {
        rt::check!(__pos < self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:417: libc++ Hardening assertion __pos < size() failed: string_view[] index out of bounds\n".as_ptr()));
        self.__data.add(__pos)
    }

    /// [string.view.modifiers], modifiers:
    #[inline]
    pub unsafe fn remove_prefix(this: *mut Self, __n: usize) {
        rt::check!(__n <= (*this).size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:436: libc++ Hardening assertion __n <= size() failed: remove_prefix() can't remove more than size()\n".as_ptr()));
        (*this).__data = (*this).__data.add(__n);
        (*this).__size = (*this).__size.wrapping_sub(__n);
    }
}

impl<_CharT: Copy, _Traits: Copy> basic_string_view<_CharT, _Traits> {
    #[inline]
    pub unsafe fn with_s(__s: *const _CharT, __len: usize) -> Self {
        let this = Self { __data: __s, __size: __len, _of: std::marker::PhantomData };
        // Allocations must fit in `ptrdiff_t` for pointer arithmetic to work. If `__len` exceeds it, the input
        // range could not have been valid. Most likely the caller underflowed some arithmetic and inadvertently
        // passed in a negative length.
        rt::check!(__len <= isize::MAX as usize, __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:331: libc++ Hardening assertion __len <= static_cast<size_type>(numeric_limits<difference_type>::max()) failed: string_view::string_view(_CharT *, size_t): length does not fit in difference_type\n".as_ptr()));
        rt::check!(__len == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:333: libc++ Hardening assertion __len == 0 || __s != nullptr failed: string_view::string_view(_CharT *, size_t): received nullptr\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn from_s(__s: *const _CharT) -> Self
    where
        _Traits: Length<_CharT>,
    {
        Self {
            __data: __s,
            __size: __char_traits_length_checked::<_CharT, _Traits>(__s),
            _of: std::marker::PhantomData,
        }
    }

    /// [string.view.capacity], capacity
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size }

    #[inline]
    pub unsafe fn length(self) -> usize { self.__size }

    #[inline]
    pub unsafe fn data(self) -> *const _CharT { self.__data }

    #[inline]
    pub unsafe fn substr(self, __pos: usize, __n: usize) -> Self {
        // Use the `__assume_valid` form of the constructor to avoid an unnecessary check. Any substring of a view is a
        // valid view. In particular, `size()` is known to be smaller than `numeric_limits<difference_type>::max()`, so the
        // new size is also smaller. See also https://llvm.org/PR91634.
        if __pos > self.size() {
            {
                __throw_out_of_range(c"string_view::substr".as_ptr());
                return rt::nothing();
            };
        } else {
            Self::with___assume_valid(
                rt::zeroed::<__assume_valid<_CharT, _Traits>>(),
                self.data().add(__pos),
                __n.min(self.size().wrapping_sub(__pos)),
            )
        }
    }

    #[inline]
    pub unsafe fn compare(self, __sv: Self) -> i32
    where
        _Traits: Compare<_CharT>,
    {
        let rlen = self.size().min(__sv.size());
        let mut retval = <_Traits as Compare<_CharT>>::compare(self.data(), __sv.data(), rlen);
        // first __rlen chars matched
        if retval == 0 {
            retval = if self.size() == __sv.size() {
                0
            } else if self.size() < __sv.size() {
                -1
            } else {
                1
            };
        }
        retval
    }

    /// This is the same as the pointer and length constructor, but without the additional hardening checks. It is intended
    /// for use within the class, when the class invariants already guarantee the resulting object is valid. The compiler
    /// usually cannot eliminate the redundant checks because it does not know class invariants.
    #[inline]
    pub unsafe fn with___assume_valid(p1: __assume_valid<_CharT, _Traits>, __s: *const _CharT, __len: usize) -> Self {
        Self { __data: __s, __size: __len, _of: std::marker::PhantomData }
    }
}

impl basic_string_view<i8, CharTraitsI8> {
    #[inline]
    pub unsafe fn from_s_i8(__s: *const i8) -> Self {
        Self { __data: __s, __size: __char_traits_length_checked_i8(__s), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn substr_i8(self, __pos: usize, __n: usize) -> Self {
        // Use the `__assume_valid` form of the constructor to avoid an unnecessary check. Any substring of a view is a
        // valid view. In particular, `size()` is known to be smaller than `numeric_limits<difference_type>::max()`, so the
        // new size is also smaller. See also https://llvm.org/PR91634.
        if __pos > self.size() {
            __throw_out_of_range_2(c"string_view::substr".as_ptr());
        } else {
            Self::with___assume_valid(
                rt::zeroed!(__assume_valid<i8>),
                self.data().add(__pos),
                __n.min(self.size().wrapping_sub(__pos)),
            )
        }
    }

    #[inline]
    pub unsafe fn compare_i8(self, __sv: Self) -> i32 {
        let rlen: usize = self.size().min(__sv.size());
        let mut retval: i32 = CharTraitsI8::compare(self.data(), __sv.data(), rlen);
        // first __rlen chars matched
        if retval == 0 {
            retval = if self.size() == __sv.size() {
                0
            } else if self.size() < __sv.size() {
                -1
            } else {
                1
            };
        }
        retval
    }

    #[inline]
    pub unsafe fn compare_usize(self, __pos1: usize, __n1: usize, __sv: Self) -> i32 {
        self.substr(__pos1, __n1).compare_i8(__sv)
    }

    #[inline]
    pub unsafe fn compare_usize_2(self, __pos1: usize, __n1: usize, __sv: Self) -> i32 {
        self.substr_i8(__pos1, __n1).compare(__sv)
    }

    #[inline]
    pub unsafe fn starts_with(self, __s: Self) -> bool {
        self.size() >= __s.size() && self.compare_usize(0, __s.size(), __s) == 0
    }

    #[inline]
    pub unsafe fn ends_with(self, __s: Self) -> bool {
        self.size() >= __s.size() && self.compare_usize_2(self.size().wrapping_sub(__s.size()), usize::MAX, __s) == 0
    }

    #[inline]
    pub unsafe fn ends_with_str(self, __s: *const i8) -> bool { self.ends_with(Self::from_s(__s)) }
}

impl basic_string_view<i32, CharTraitsI32> {
    #[inline]
    pub unsafe fn compare_i32(this: *const Self, __sv: Self) -> i32 {
        let rlen: usize = (*this).size().min(__sv.size());
        let mut retval: i32 = CharTraitsI32::compare((*this).data(), __sv.data(), rlen);
        // first __rlen chars matched
        if retval == 0 {
            retval = if (*this).size() == __sv.size() {
                0
            } else if (*this).size() < __sv.size() {
                -1
            } else {
                1
            };
        }
        retval
    }
}

impl scope::New for basic_string_view<i8, CharTraitsI8> {
    #[inline(always)]
    unsafe fn new() -> Self { basic_string_view::<i8, CharTraitsI8>::new() }
}

impl<_CharT: Copy, _Traits: Copy> address_region::New<*const _CharT, usize> for basic_string_view<_CharT, _Traits> {
    #[inline(always)]
    unsafe fn new(__s: *const _CharT, __len: usize) -> Self { basic_string_view::<_CharT, _Traits>::with_s(__s, __len) }
}

pub trait New<_It>: Sized {
    unsafe fn new(__begin: _It, __end: _It) -> basic_string_view<i8, CharTraitsI8>;
}

impl New<*mut i8> for basic_string_view<i8, CharTraitsI8> {
    #[inline(always)]
    unsafe fn new(__begin: *mut i8, __end: *mut i8) -> Self {
        basic_string_view::<i8, CharTraitsI8>::with_begin(__begin, __end)
    }
}

#[cfg(feature = "tests")]
impl New<*const i8> for basic_string_view<i8, CharTraitsI8> {
    #[inline(always)]
    unsafe fn new(__begin: *const i8, __end: *const i8) -> Self {
        basic_string_view::<i8, CharTraitsI8>::with_begin_str(__begin, __end)
    }
}

#[cfg(feature = "tests")]
impl New<__wrap_iter<*mut i8>> for basic_string_view<i8, CharTraitsI8> {
    #[inline(always)]
    unsafe fn new(__begin: __wrap_iter<*mut i8>, __end: __wrap_iter<*mut i8>) -> Self {
        basic_string_view::<i8, CharTraitsI8>::with_begin_i8(__begin, __end)
    }
}

#[cfg(feature = "tests")]
impl New<__wrap_iter<*const i8>> for basic_string_view<i8, CharTraitsI8> {
    #[inline(always)]
    unsafe fn new(__begin: __wrap_iter<*const i8>, __end: __wrap_iter<*const i8>) -> Self {
        basic_string_view::<i8, CharTraitsI8>::with_begin_str___wrap_iter(__begin, __end)
    }
}

impl<_CharT: Copy, _Traits: Copy> modules_fuzztest::New<*const _CharT, false, (), (), (), false>
    for basic_string_view<_CharT, _Traits>
where
    _Traits: Length<_CharT>,
{
    #[inline(always)]
    unsafe fn new(__s: *const _CharT) -> Self { basic_string_view::<_CharT, _Traits>::from_s(__s) }
}

// [string.view.comparison]

/// The dummy default template parameters are used to work around a MSVC issue with mangling, see VSO-409326 for details.
/// This applies to the other sufficient overloads below for the other comparison operators.
#[inline]
pub unsafe fn eq(__lhs: basic_string_view<i8, CharTraitsI8>, __rhs: basic_string_view<i8, CharTraitsI8>) -> bool {
    if __lhs.size() != __rhs.size() {
        return false;
    }
    __lhs.compare(__rhs) == 0
}

#[inline]
pub unsafe fn cmp_i8(
    __lhs: basic_string_view<i8, CharTraitsI8>,
    __rhs: basic_string_view<i8, CharTraitsI8>,
) -> strong_ordering {
    // [string.view]/4
    let l = __lhs.compare_i8(__rhs);
    if l < 0 {
        strong_ordering::LESS
    } else if l > 0 {
        strong_ordering::GREATER
    } else {
        strong_ordering::EQUAL
    }
}

#[inline]
pub unsafe fn cmp<_CharT: Copy, _Traits: Copy>(
    __lhs: basic_string_view<_CharT, _Traits>,
    __rhs: basic_string_view<_CharT, _Traits>,
) -> strong_ordering
where
    _Traits: Compare<_CharT>,
{
    // [string.view]/4
    let l = __lhs.compare(__rhs);
    if l < 0 {
        strong_ordering::LESS
    } else if l > 0 {
        strong_ordering::GREATER
    } else {
        strong_ordering::EQUAL
    }
}

impl<_CharT: Copy, _Traits: Copy> Cmp<_CharT, _Traits> for basic_string_view<_CharT, _Traits>
where
    _Traits: Compare<_CharT>,
{
    #[inline(always)]
    unsafe fn cmp(__lhs: Self, __rhs: Self) -> strong_ordering { cmp::<_CharT, _Traits>(__lhs, __rhs) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashStringView {
    pub _empty: u8,
}
