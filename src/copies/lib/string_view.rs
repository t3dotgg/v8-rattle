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
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::lib::__string::char_traits::{char_traits_i8, char_traits_u16};
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__memory::pointer_traits::to_address_i8;
use crate::src::copies::lib::__string::char_traits::{
    __str_find_i8_usize_26d2, __str_find_i8_usize_d1d0, __str_rfind_i8_usize_4210, __str_rfind_i8_usize_bf41,
};

// TODO: This is a workaround for some vendors to carry a downstream diff to accept `nullptr` in
//       string_view constructors. This can be refactored when this exact form isn't needed anymore.
#[inline]
pub unsafe fn __char_traits_length_checked_char_traits_u16(__s: *const u16) -> usize {
    // This needs to be a single statement for C++11 constexpr
    rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:278: libc++ Hardening assertion __s != nullptr failed: null pointer passed to non-null argument of char_traits<...>::length\n".as_ptr()));
    char_traits_u16::length(__s)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct u16string_view {
    pub __data_: *const u16,
    pub __size_: usize,
}

impl u16string_view {
    #[inline]
    pub unsafe fn new_usize(__s: *const u16, __len: usize) -> Self {
        let this = Self { __data_: __s, __size_: __len };
        rt::check!(__len <= isize::MAX as usize, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:331: libc++ Hardening assertion __len <= static_cast<size_type>(numeric_limits<difference_type>::max()) failed: string_view::string_view(_CharT *, size_t): length does not fit in difference_type\n".as_ptr()));
        rt::check!(__len == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:333: libc++ Hardening assertion __len == 0 || __s != nullptr failed: string_view::string_view(_CharT *, size_t): received nullptr\n".as_ptr()));
        this
    }
}

impl string_view {
    #[inline]
    pub unsafe fn __Cr_new_i8_ptr_i8_ptr_i8_ptr_i8_ptr_340_0dac0(__begin: *mut i8, __end: *mut i8) -> Self {
        let this = Self { __data_: to_address_i8(__begin), __size_: rt::ptr_diff(__end, __begin) as usize };
        rt::check!(rt::ptr_diff(__end, __begin) >= 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:343: libc++ Hardening assertion (__end - __begin) >= 0 failed: std::string_view::string_view(iterator, sentinel) received invalid range\n".as_ptr()));
        this
    }
}

impl u16string_view {
    #[inline]
    pub unsafe fn new(__s: *const u16) -> Self {
        Self { __data_: __s, __size_: __char_traits_length_checked_char_traits_u16(__s) }
    }
}

impl string_view {
    // [string.view.iterators], iterators
    #[inline]
    pub unsafe fn __Cr_begin_const_61e5c(self) -> __wrap_iter_const_i8_ptr { self.__Cr_cbegin_const_099d7() }

    #[inline]
    pub unsafe fn __Cr_end_const_25be7(self) -> __wrap_iter_const_i8_ptr { self.__Cr_cend_const_5fcbd() }

    #[inline]
    pub unsafe fn __Cr_cbegin_const_099d7(self) -> __wrap_iter_const_i8_ptr {
        __wrap_iter_const_i8_ptr::__Cr_new_i8_ptr_4ee0c(self.__data_)
    }

    #[inline]
    pub unsafe fn __Cr_cend_const_5fcbd(self) -> __wrap_iter_const_i8_ptr {
        __wrap_iter_const_i8_ptr::__Cr_new_i8_ptr_4ee0c(self.__data_.add(self.__size_))
    }
}

impl u16string_view {
    // [string.view.capacity], capacity
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }

    #[inline]
    pub unsafe fn length(self) -> usize { self.__size_ }
}

impl string_view {
    #[inline]
    pub unsafe fn back(self) -> *const i8 {
        rt::check!(
            !self.__Cr_empty_const_13357(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string_view:429: libc++ Hardening assertion !empty() failed: string_view::back(): string is empty\n"
                    .as_ptr()
            )
        );
        self.__data_.add(self.__size_.wrapping_sub(1))
    }
}

impl u16string_view {
    #[inline]
    pub unsafe fn data(self) -> *const u16 { self.__data_ }
}

impl string_view {
    #[inline]
    pub unsafe fn __Cr_remove_prefix_usize_12681(this: *mut Self, __n: usize) {
        rt::check!(__n <= (*this).__Cr_size_const_ed89c(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:436: libc++ Hardening assertion __n <= size() failed: remove_prefix() can't remove more than size()\n".as_ptr()));
        (*this).__data_ = (*this).__data_.add(__n);
        (*this).__size_ = (*this).__size_.wrapping_sub(__n);
    }

    #[inline]
    pub unsafe fn remove_suffix(this: *mut Self, __n: usize) {
        rt::check!(__n <= (*this).__Cr_size_const_ed89c(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:442: libc++ Hardening assertion __n <= size() failed: remove_suffix() can't remove more than size()\n".as_ptr()));
        (*this).__size_ = (*this).__size_.wrapping_sub(__n);
    }
}

impl u16string_view {
    #[inline]
    pub unsafe fn compare(self, __sv: Self) -> i32 {
        let rlen: usize = self.size().min(__sv.size());
        let mut retval = char_traits_u16::compare(self.data(), __sv.data(), rlen);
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
}

impl string_view {
    #[inline]
    pub unsafe fn compare_usize_usize_string_view_usize_usize_const(
        self,
        __pos1: usize,
        __n1: usize,
        __sv: Self,
        __pos2: usize,
        __n2: usize,
    ) -> i32 {
        Self::__Cr_compare_string_view_const_7c27c(
            &self.__Cr_substr_usize_usize_const_620df(__pos1, __n1),
            __sv.__Cr_substr_usize_usize_const_620df(__pos2, __n2),
        )
    }

    // find
    #[inline]
    pub unsafe fn find_string_view(self, __s: Self, __pos: usize) -> usize {
        __str_find_i8_usize_26d2(
            self.__Cr_data_const_6cc5d(),
            self.__Cr_size_const_ed89c(),
            __s.__Cr_data_const_6cc5d(),
            __pos,
            __s.__Cr_size_const_ed89c(),
        )
    }

    #[inline]
    pub unsafe fn find(self, __c: i8, __pos: usize) -> usize {
        __str_find_i8_usize_d1d0(self.__Cr_data_const_6cc5d(), self.__Cr_size_const_ed89c(), __c, __pos)
    }

    #[inline]
    pub unsafe fn __Cr_find_i8_ptr_usize_const_47807(self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:535: libc++ Hardening assertion __s != nullptr failed: string_view::find(): received nullptr\n".as_ptr()));
        __str_find_i8_usize_26d2(
            self.__Cr_data_const_6cc5d(),
            self.__Cr_size_const_ed89c(),
            __s,
            __pos,
            char_traits_i8::__Cr_length_i8_ptr_e0c70(__s),
        )
    }

    #[inline]
    pub unsafe fn rfind(self, __c: i8, __pos: usize) -> usize {
        __str_rfind_i8_usize_4210(self.__Cr_data_const_6cc5d(), self.__Cr_size_const_ed89c(), __c, __pos)
    }

    #[inline]
    pub unsafe fn __Cr_rfind_i8_ptr_usize_const_7158e(self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:560: libc++ Hardening assertion __s != nullptr failed: string_view::rfind(): received nullptr\n".as_ptr()));
        __str_rfind_i8_usize_bf41(
            self.__Cr_data_const_6cc5d(),
            self.__Cr_size_const_ed89c(),
            __s,
            __pos,
            char_traits_i8::__Cr_length_i8_ptr_e0c70(__s),
        )
    }

    #[inline]
    pub unsafe fn find_last_of(self, __c: i8, __pos: usize) -> usize { self.rfind(__c, __pos) }

    #[inline]
    pub unsafe fn __Cr_starts_with_string_view_const_5617b(self, __s: Self) -> bool {
        self.__Cr_size_const_ed89c() >= __s.__Cr_size_const_ed89c()
            && self.__Cr_compare_usize_usize_string_view_const_bc1ec(0, __s.__Cr_size_const_ed89c(), __s) == 0
    }

    #[inline]
    pub unsafe fn __Cr_starts_with_i8_ptr_const_e23b3(this: *const Self, __s: *const i8) -> bool {
        let a_1 = Self::__Cr_new_i8_ptr_1bb49(__s);
        (*this).__Cr_starts_with_string_view_const_5617b(a_1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct u16string_view___assume_valid {
    pub _empty: u8,
}

impl u16string_view {
    #[inline]
    pub unsafe fn new___assume_valid(p1: u16string_view___assume_valid, __s: *const u16, __len: usize) -> Self {
        Self { __data_: __s, __size_: __len }
    }
}

#[inline]
pub unsafe fn op_cmp_u16_char_traits_u16(__lhs: u16string_view, __rhs: u16string_view) -> strong_ordering {
    // [string.view]/4
    let l_1 = __lhs.compare(__rhs);
    if l_1 < 0 {
        strong_ordering::less
    } else if l_1 > 0 {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}
