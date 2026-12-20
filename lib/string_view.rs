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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__string::char_traits::{char_traits_i32, char_traits_i8};
use crate::lib::stdexcept::{__Cr___throw_out_of_range_i8_ptr_10fbe, __Cr___throw_out_of_range_i8_ptr_e8486};

/// TODO: This is a workaround for some vendors to carry a downstream diff to accept `nullptr` in
///       string_view constructors. This can be refactored when this exact form isn't needed anymore.
#[inline]
pub unsafe fn __Cr___char_traits_length_checked_char_traits_i8_i8_ptr_275_3c551(__s: *const i8) -> usize {
    // This needs to be a single statement for C++11 constexpr
    rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:278: libc++ Hardening assertion __s != nullptr failed: null pointer passed to non-null argument of char_traits<...>::length\n".as_ptr()));
    char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s)
}

#[inline]
pub unsafe fn __Cr___char_traits_length_checked_char_traits_i8_i8_ptr_275_49976(__s: *const i8) -> usize {
    // This needs to be a single statement for C++11 constexpr
    rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:278: libc++ Hardening assertion __s != nullptr failed: null pointer passed to non-null argument of char_traits<...>::length\n".as_ptr()));
    char_traits_i8::__Cr_length_i8_ptr_e0c70(__s)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string_view<_CharT, _Traits> {
    pub __data_: *const _CharT,
    pub __size_: usize,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl basic_string_view<i8, char_traits_i8> {
    /// [string.view.cons], construct/copy
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<i8>(), __size_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn new_i8_ptr_i8_ptr_340(__begin: *mut i8, __end: *mut i8) -> Self {
        let this =
            Self { __data_: __begin, __size_: rt::ptr_diff(__end, __begin) as usize, _of: std::marker::PhantomData };
        rt::check!(rt::ptr_diff(__end, __begin) >= 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:343: libc++ Hardening assertion (__end - __begin) >= 0 failed: std::string_view::string_view(iterator, sentinel) received invalid range\n".as_ptr()));
        this
    }

    /// [string.view.iterators], iterators
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter<*const i8> { self.cbegin() }

    #[inline]
    pub unsafe fn end(self) -> __wrap_iter<*const i8> { self.cend() }

    #[inline]
    pub unsafe fn cbegin(self) -> __wrap_iter<*const i8> { __wrap_iter::<*const i8>::new_T(self.__data_) }

    #[inline]
    pub unsafe fn cend(self) -> __wrap_iter<*const i8> {
        __wrap_iter::<*const i8>::new_T(self.__data_.add(self.__size_))
    }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size_ == 0 }

    /// [string.view.access], element access
    #[inline]
    pub unsafe fn op_index(self, __pos: usize) -> *const i8 {
        rt::check!(__pos < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:417: libc++ Hardening assertion __pos < size() failed: string_view[] index out of bounds\n".as_ptr()));
        self.__data_.add(__pos)
    }

    /// [string.view.modifiers], modifiers:
    #[inline]
    pub unsafe fn remove_prefix(this: *mut Self, __n: usize) {
        rt::check!(__n <= (*this).size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:436: libc++ Hardening assertion __n <= size() failed: remove_prefix() can't remove more than size()\n".as_ptr()));
        (*this).__data_ = (*this).__data_.add(__n);
        (*this).__size_ = (*this).__size_.wrapping_sub(__n);
    }
}

impl<_CharT: Copy, _Traits: Copy> basic_string_view<_CharT, _Traits> {
    #[inline]
    pub unsafe fn new_T(__s: *const _CharT, __len: usize) -> Self {
        let this = Self { __data_: __s, __size_: __len, _of: std::marker::PhantomData };
        // Allocations must fit in `ptrdiff_t` for pointer arithmetic to work. If `__len` exceeds it, the input
        // range could not have been valid. Most likely the caller underflowed some arithmetic and inadvertently
        // passed in a negative length.
        rt::check!(__len <= isize::MAX as usize, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:331: libc++ Hardening assertion __len <= static_cast<size_type>(numeric_limits<difference_type>::max()) failed: string_view::string_view(_CharT *, size_t): length does not fit in difference_type\n".as_ptr()));
        rt::check!(__len == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:333: libc++ Hardening assertion __len == 0 || __s != nullptr failed: string_view::string_view(_CharT *, size_t): received nullptr\n".as_ptr()));
        this
    }

    /// [string.view.capacity], capacity
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }

    #[inline]
    pub unsafe fn length(self) -> usize { self.__size_ }

    #[inline]
    pub unsafe fn data(self) -> *const _CharT { self.__data_ }

    #[inline]
    pub unsafe fn __Cr_substr_usize_usize_const_c71a1(self, __pos: usize, __n: usize) -> Self {
        // Use the `__assume_valid` form of the constructor to avoid an unnecessary check. Any substring of a view is a
        // valid view. In particular, `size()` is known to be smaller than `numeric_limits<difference_type>::max()`, so the
        // new size is also smaller. See also https://llvm.org/PR91634.
        if __pos > self.size() {
            {
                __Cr___throw_out_of_range_i8_ptr_10fbe(c"string_view::substr".as_ptr());
                return rt::nothing();
            };
        } else {
            Self::new___assume_valid(
                rt::zeroed::<basic_string_view___assume_valid<_CharT, _Traits>>(),
                self.data().add(__pos),
                __n.min(self.size().wrapping_sub(__pos)),
            )
        }
    }

    /// This is the same as the pointer and length constructor, but without the additional hardening checks. It is intended
    /// for use within the class, when the class invariants already guarantee the resulting object is valid. The compiler
    /// usually cannot eliminate the redundant checks because it does not know class invariants.
    #[inline]
    pub unsafe fn new___assume_valid(
        p1: basic_string_view___assume_valid<_CharT, _Traits>,
        __s: *const _CharT,
        __len: usize,
    ) -> Self {
        Self { __data_: __s, __size_: __len, _of: std::marker::PhantomData }
    }
}

impl basic_string_view<i8, char_traits_i8> {
    #[inline]
    pub unsafe fn __Cr_new_i8_ptr_1bb49(__s: *const i8) -> Self {
        Self {
            __data_: __s,
            __size_: __Cr___char_traits_length_checked_char_traits_i8_i8_ptr_275_49976(__s),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_ptr_5b92d(__s: *const i8) -> Self {
        Self {
            __data_: __s,
            __size_: __Cr___char_traits_length_checked_char_traits_i8_i8_ptr_275_3c551(__s),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_substr_usize_usize_const_620df(self, __pos: usize, __n: usize) -> Self {
        // Use the `__assume_valid` form of the constructor to avoid an unnecessary check. Any substring of a view is a
        // valid view. In particular, `size()` is known to be smaller than `numeric_limits<difference_type>::max()`, so the
        // new size is also smaller. See also https://llvm.org/PR91634.
        if __pos > self.size() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"string_view::substr".as_ptr());
        } else {
            Self::new___assume_valid(
                rt::zeroed!(basic_string_view___assume_valid<i8>),
                self.data().add(__pos),
                __n.min(self.size().wrapping_sub(__pos)),
            )
        }
    }

    #[inline]
    pub unsafe fn __Cr_compare_string_view_const_7c27c(self, __sv: Self) -> i32 {
        let rlen = self.size().min(__sv.size());
        let mut retval = char_traits_i8::__Cr_compare_i8_ptr_i8_ptr_usize_8b086(self.data(), __sv.data(), rlen);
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
    pub unsafe fn __Cr_compare_string_view_const_96d59(self, __sv: Self) -> i32 {
        let rlen: usize = self.size().min(__sv.size());
        let mut retval: i32 = char_traits_i8::__Cr_compare_i8_ptr_i8_ptr_usize_13fc9(self.data(), __sv.data(), rlen);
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
    pub unsafe fn __Cr_compare_usize_usize_string_view_const_56172(
        self,
        __pos1: usize,
        __n1: usize,
        __sv: Self,
    ) -> i32 {
        self.__Cr_substr_usize_usize_const_c71a1(__pos1, __n1).__Cr_compare_string_view_const_96d59(__sv)
    }

    #[inline]
    pub unsafe fn __Cr_compare_usize_usize_string_view_const_bc1ec(
        self,
        __pos1: usize,
        __n1: usize,
        __sv: Self,
    ) -> i32 {
        self.__Cr_substr_usize_usize_const_620df(__pos1, __n1).__Cr_compare_string_view_const_7c27c(__sv)
    }

    #[inline]
    pub unsafe fn __Cr_starts_with_string_view_const_2b1d5(self, __s: Self) -> bool {
        self.size() >= __s.size() && self.__Cr_compare_usize_usize_string_view_const_56172(0, __s.size(), __s) == 0
    }

    #[inline]
    pub unsafe fn ends_with_string_view(self, __s: Self) -> bool {
        self.size() >= __s.size()
            && self.__Cr_compare_usize_usize_string_view_const_bc1ec(
                self.size().wrapping_sub(__s.size()),
                usize::MAX,
                __s,
            ) == 0
    }

    #[inline]
    pub unsafe fn ends_with(self, __s: *const i8) -> bool {
        self.ends_with_string_view(Self::__Cr_new_i8_ptr_1bb49(__s))
    }
}

impl basic_string_view<i32, char_traits_i32> {
    #[inline]
    pub unsafe fn compare_wstring_view(this: *const Self, __sv: Self) -> i32 {
        let rlen: usize = (*this).size().min(__sv.size());
        let mut retval: i32 = char_traits_i32::compare((*this).data(), __sv.data(), rlen);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string_view___assume_valid<_CharT, _Traits = char_traits_i8> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_CharT, _Traits)>,
}

// [string.view.comparison]

/// The dummy default template parameters are used to work around a MSVC issue with mangling, see VSO-409326 for details.
/// This applies to the other sufficient overloads below for the other comparison operators.
#[inline]
pub unsafe fn op_eq_i8_char_traits_i8_1(
    __lhs: basic_string_view<i8, char_traits_i8>,
    __rhs: basic_string_view<i8, char_traits_i8>,
) -> bool {
    if __lhs.size() != __rhs.size() {
        return false;
    }
    __lhs.__Cr_compare_string_view_const_7c27c(__rhs) == 0
}

#[inline]
pub unsafe fn __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_c25cf(
    __lhs: basic_string_view<i8, char_traits_i8>,
    __rhs: basic_string_view<i8, char_traits_i8>,
) -> strong_ordering {
    // [string.view]/4
    let l_1 = __lhs.__Cr_compare_string_view_const_96d59(__rhs);
    if l_1 < 0 {
        strong_ordering::less
    } else if l_1 > 0 {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_26d96(
    __lhs: basic_string_view<i8, char_traits_i8>,
    __rhs: basic_string_view<i8, char_traits_i8>,
) -> strong_ordering {
    // [string.view]/4
    let l_1 = __lhs.__Cr_compare_string_view_const_7c27c(__rhs);
    if l_1 < 0 {
        strong_ordering::less
    } else if l_1 > 0 {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_string_view {
    pub _empty: u8,
}
