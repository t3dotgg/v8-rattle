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
use crate::lib::__memory::pointer_traits::to_address_i8;
use crate::lib::__string::char_traits::{char_traits_i32, char_traits_i8};
use crate::lib::stdexcept::{__Cr___throw_out_of_range_i8_ptr_10fbe, __Cr___throw_out_of_range_i8_ptr_e8486};

// TODO: This is a workaround for some vendors to carry a downstream diff to accept `nullptr` in
//       string_view constructors. This can be refactored when this exact form isn't needed anymore.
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
pub struct string_view {
    pub __data_: *const i8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wstring_view {
    pub __data_: *const i32,
    pub __size_: usize,
}

impl string_view {
    #[inline]
    pub unsafe fn __Cr_new_420b1() -> Self { Self { __data_: std::ptr::null::<i8>(), __size_: 0 } }

    #[inline]
    pub unsafe fn __Cr_new_41bb1() -> Self { Self { __data_: std::ptr::null::<i8>(), __size_: 0 } }

    #[inline]
    pub unsafe fn new_i8_ptr_usize(__s: *const i8, __len: usize) -> Self {
        let this = Self { __data_: __s, __size_: __len };
        rt::check!(__len <= isize::MAX as usize, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:331: libc++ Hardening assertion __len <= static_cast<size_type>(numeric_limits<difference_type>::max()) failed: string_view::string_view(_CharT *, size_t): length does not fit in difference_type\n".as_ptr()));
        rt::check!(__len == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:333: libc++ Hardening assertion __len == 0 || __s != nullptr failed: string_view::string_view(_CharT *, size_t): received nullptr\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_ptr_i8_ptr_i8_ptr_i8_ptr_340_5e3e2(__begin: *mut i8, __end: *mut i8) -> Self {
        let this = Self { __data_: to_address_i8(__begin), __size_: rt::ptr_diff(__end, __begin) as usize };
        rt::check!(rt::ptr_diff(__end, __begin) >= 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:343: libc++ Hardening assertion (__end - __begin) >= 0 failed: std::string_view::string_view(iterator, sentinel) received invalid range\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_ptr_1bb49(__s: *const i8) -> Self {
        Self { __data_: __s, __size_: __Cr___char_traits_length_checked_char_traits_i8_i8_ptr_275_49976(__s) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_ptr_5b92d(__s: *const i8) -> Self {
        Self { __data_: __s, __size_: __Cr___char_traits_length_checked_char_traits_i8_i8_ptr_275_3c551(__s) }
    }

    // [string.view.capacity], capacity
    #[inline]
    pub unsafe fn __Cr_size_const_ed89c(self) -> usize { self.__size_ }

    #[inline]
    pub unsafe fn __Cr_size_const_0a016(self) -> usize { self.__size_ }
}

impl wstring_view {
    #[inline]
    pub unsafe fn __Cr_size_const_01d27(self) -> usize { self.__size_ }
}

impl string_view {
    #[inline]
    pub unsafe fn length(self) -> usize { self.__size_ }

    #[inline]
    pub unsafe fn __Cr_empty_const_13357(self) -> bool { self.__size_ == 0 }

    // [string.view.access], element access
    #[inline]
    pub unsafe fn __Cr_op_index_usize_const_fff00(self, __pos: usize) -> *const i8 {
        rt::check!(__pos < self.__Cr_size_const_ed89c(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:417: libc++ Hardening assertion __pos < size() failed: string_view[] index out of bounds\n".as_ptr()));
        self.__data_.add(__pos)
    }

    #[inline]
    pub unsafe fn __Cr_data_const_6cc5d(self) -> *const i8 { self.__data_ }

    #[inline]
    pub unsafe fn __Cr_data_const_9698f(self) -> *const i8 { self.__data_ }
}

impl wstring_view {
    #[inline]
    pub unsafe fn __Cr_data_const_b61bd(self) -> *const i32 { self.__data_ }
}

impl string_view {
    #[inline]
    pub unsafe fn __Cr_substr_usize_usize_const_e5c3a(self, __pos: usize, __n: usize) -> Self {
        // Use the `__assume_valid` form of the constructor to avoid an unnecessary check. Any substring of a view is a
        // valid view. In particular, `size()` is known to be smaller than `numeric_limits<difference_type>::max()`, so the
        // new size is also smaller. See also https://llvm.org/PR91634.
        if __pos > self.__Cr_size_const_0a016() {
            {
                __Cr___throw_out_of_range_i8_ptr_10fbe(c"string_view::substr".as_ptr());
                return rt::nothing();
            };
        } else {
            Self::__Cr_new___assume_valid_i8_ptr_usize_0fdd8(
                rt::zeroed!(string_view___assume_valid),
                self.__Cr_data_const_9698f().add(__pos),
                __n.min(self.__Cr_size_const_0a016().wrapping_sub(__pos)),
            )
        }
    }

    #[inline]
    pub unsafe fn __Cr_substr_usize_usize_const_620df(self, __pos: usize, __n: usize) -> Self {
        // Use the `__assume_valid` form of the constructor to avoid an unnecessary check. Any substring of a view is a
        // valid view. In particular, `size()` is known to be smaller than `numeric_limits<difference_type>::max()`, so the
        // new size is also smaller. See also https://llvm.org/PR91634.
        if __pos > self.__Cr_size_const_ed89c() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"string_view::substr".as_ptr());
        } else {
            Self::__Cr_new___assume_valid_i8_ptr_usize_3fdec(
                rt::zeroed!(string_view___assume_valid),
                self.__Cr_data_const_6cc5d().add(__pos),
                __n.min(self.__Cr_size_const_ed89c().wrapping_sub(__pos)),
            )
        }
    }
}

impl wstring_view {
    #[inline]
    pub unsafe fn substr(self, __pos: usize, __n: usize) -> Self {
        // Use the `__assume_valid` form of the constructor to avoid an unnecessary check. Any substring of a view is a
        // valid view. In particular, `size()` is known to be smaller than `numeric_limits<difference_type>::max()`, so the
        // new size is also smaller. See also https://llvm.org/PR91634.
        if __pos > self.__Cr_size_const_01d27() {
            {
                __Cr___throw_out_of_range_i8_ptr_10fbe(c"string_view::substr".as_ptr());
                return rt::nothing();
            };
        } else {
            Self::new(
                rt::zeroed!(wstring_view___assume_valid),
                self.__Cr_data_const_b61bd().add(__pos),
                __n.min(self.__Cr_size_const_01d27().wrapping_sub(__pos)),
            )
        }
    }
}

impl string_view {
    #[inline]
    pub unsafe fn __Cr_compare_string_view_const_96d59(this: *const Self, __sv: Self) -> i32 {
        let rlen: usize = (*this).__Cr_size_const_0a016().min(__sv.__Cr_size_const_0a016());
        let mut retval = char_traits_i8::__Cr_compare_i8_ptr_i8_ptr_usize_13fc9(
            (*this).__Cr_data_const_9698f(),
            __sv.__Cr_data_const_9698f(),
            rlen,
        );
        if retval == 0 {
            retval = if (*this).__Cr_size_const_0a016() == __sv.__Cr_size_const_0a016() {
                0
            } else if (*this).__Cr_size_const_0a016() < __sv.__Cr_size_const_0a016() {
                -1
            } else {
                1
            };
        }
        retval
    }

    #[inline]
    pub unsafe fn __Cr_compare_string_view_const_7c27c(this: *const Self, __sv: Self) -> i32 {
        let rlen: usize = (*this).__Cr_size_const_ed89c().min(__sv.__Cr_size_const_ed89c());
        let mut retval = char_traits_i8::__Cr_compare_i8_ptr_i8_ptr_usize_8b086(
            (*this).__Cr_data_const_6cc5d(),
            __sv.__Cr_data_const_6cc5d(),
            rlen,
        );
        if retval == 0 {
            retval = if (*this).__Cr_size_const_ed89c() == __sv.__Cr_size_const_ed89c() {
                0
            } else if (*this).__Cr_size_const_ed89c() < __sv.__Cr_size_const_ed89c() {
                -1
            } else {
                1
            };
        }
        retval
    }
}

impl wstring_view {
    #[inline]
    pub unsafe fn compare(this: *const Self, __sv: Self) -> i32 {
        let rlen: usize = (*this).__Cr_size_const_01d27().min(__sv.__Cr_size_const_01d27());
        let mut retval = char_traits_i32::compare((*this).__Cr_data_const_b61bd(), __sv.__Cr_data_const_b61bd(), rlen);
        if retval == 0 {
            retval = if (*this).__Cr_size_const_01d27() == __sv.__Cr_size_const_01d27() {
                0
            } else if (*this).__Cr_size_const_01d27() < __sv.__Cr_size_const_01d27() {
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
    pub unsafe fn __Cr_compare_usize_usize_string_view_const_bc1ec(
        self,
        __pos1: usize,
        __n1: usize,
        __sv: Self,
    ) -> i32 {
        Self::__Cr_compare_string_view_const_7c27c(&self.__Cr_substr_usize_usize_const_620df(__pos1, __n1), __sv)
    }

    #[inline]
    pub unsafe fn __Cr_compare_usize_usize_string_view_const_56172(
        self,
        __pos1: usize,
        __n1: usize,
        __sv: Self,
    ) -> i32 {
        Self::__Cr_compare_string_view_const_96d59(&self.__Cr_substr_usize_usize_const_e5c3a(__pos1, __n1), __sv)
    }

    #[inline]
    pub unsafe fn __Cr_starts_with_string_view_const_2b1d5(self, __s: Self) -> bool {
        self.__Cr_size_const_0a016() >= __s.__Cr_size_const_0a016()
            && self.__Cr_compare_usize_usize_string_view_const_56172(0, __s.__Cr_size_const_0a016(), __s) == 0
    }

    #[inline]
    pub unsafe fn ends_with_string_view(self, __s: Self) -> bool {
        self.__Cr_size_const_ed89c() >= __s.__Cr_size_const_ed89c()
            && self.__Cr_compare_usize_usize_string_view_const_bc1ec(
                self.__Cr_size_const_ed89c().wrapping_sub(__s.__Cr_size_const_ed89c()),
                usize::MAX,
                __s,
            ) == 0
    }

    #[inline]
    pub unsafe fn ends_with(this: *const Self, __s: *const i8) -> bool {
        let a_1 = Self::__Cr_new_i8_ptr_1bb49(__s);
        (*this).ends_with_string_view(a_1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string_view___assume_valid {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wstring_view___assume_valid {
    pub _empty: u8,
}

impl string_view {
    #[inline]
    pub unsafe fn __Cr_new___assume_valid_i8_ptr_usize_0fdd8(
        p1: string_view___assume_valid,
        __s: *const i8,
        __len: usize,
    ) -> Self {
        Self { __data_: __s, __size_: __len }
    }

    #[inline]
    pub unsafe fn __Cr_new___assume_valid_i8_ptr_usize_3fdec(
        p1: string_view___assume_valid,
        __s: *const i8,
        __len: usize,
    ) -> Self {
        Self { __data_: __s, __size_: __len }
    }
}

impl wstring_view {
    #[inline]
    pub unsafe fn new(p1: wstring_view___assume_valid, __s: *const i32, __len: usize) -> Self {
        Self { __data_: __s, __size_: __len }
    }
}

// The dummy default template parameters are used to work around a MSVC issue with mangling, see VSO-409326 for details.
// This applies to the other sufficient overloads below for the other comparison operators.
#[inline]
pub unsafe fn op_eq_i8_char_traits_i8_1(__lhs: string_view, __rhs: string_view) -> bool {
    if __lhs.__Cr_size_const_ed89c() != __rhs.__Cr_size_const_ed89c() {
        return false;
    }
    string_view::__Cr_compare_string_view_const_7c27c(&raw const __lhs, __rhs) == 0
}

#[inline]
pub unsafe fn __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_c25cf(
    __lhs: string_view,
    __rhs: string_view,
) -> strong_ordering {
    // [string.view]/4
    let l_1 = string_view::__Cr_compare_string_view_const_96d59(&raw const __lhs, __rhs);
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
    __lhs: string_view,
    __rhs: string_view,
) -> strong_ordering {
    // [string.view]/4
    let l_1 = string_view::__Cr_compare_string_view_const_7c27c(&raw const __lhs, __rhs);
    if l_1 < 0 {
        strong_ordering::less
    } else if l_1 > 0 {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}
