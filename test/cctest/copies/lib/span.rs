// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/span

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_local_handle::Local_Value;
use crate::lib::span::span_i8;
use crate::lib::string::string;
use crate::src::copies::lib::array::{array_Local_Value_1, array_i8_10, array_i8_30, array_i8_40};
use crate::src::copies::lib::span::{span_Local_Value, span_u8};
use crate::test_::cctest::copies::lib::__memory::pointer_traits::{
    to_address_const_i8_ptr, to_address_const_string, to_address_string,
};
use crate::test_::cctest::copies::lib::array::{
    array_Local_Value_10, array_Local_Value_2, array_Local_Value_4, array_Local_Value_6, array_i8_1000, array_i8_16,
    array_i8_200, array_i8_221,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_i8_ptr {
    pub __data_: *mut *const i8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_const_string {
    pub __data_: *const string,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_string {
    pub __data_: *mut string,
    pub __size_: usize,
}

impl span_Local_Value {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null_mut::<Local_Value>(), __size_: 0 } }
}

impl span_const_i8_ptr {
    #[inline]
    pub unsafe fn new_i8_ptr_ptr(__first: *mut *const i8, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_i8_ptr(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_i8_ptr(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_const_string {
    #[inline]
    pub unsafe fn new_const_string_ptr(__first: *const string, __count: usize) -> Self {
        let this = Self { __data_: to_address_const_string(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_const_string(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_string {
    #[inline]
    pub unsafe fn new_string_ptr(__first: *mut string, __count: usize) -> Self {
        let this = Self { __data_: to_address_string(__first), __size_: __count };
        rt::check!(__count == 0 || !to_address_string(__first).is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl span_u8 {
    #[inline]
    pub unsafe fn new_64(__arr: *mut [u8; 64]) -> Self { Self { __data_: __arr as *mut u8, __size_: 64 } }
}

impl span_i8 {
    #[inline]
    pub unsafe fn new_i8_1000(__arr: *mut array_i8_1000) -> Self {
        Self { __data_: array_i8_1000::data(__arr), __size_: 1000 }
    }

    #[inline]
    pub unsafe fn new_i8_10(__arr: *mut array_i8_10) -> Self { Self { __data_: array_i8_10::data(__arr), __size_: 10 } }

    #[inline]
    pub unsafe fn new_i8_16(__arr: *mut array_i8_16) -> Self { Self { __data_: array_i8_16::data(__arr), __size_: 16 } }

    #[inline]
    pub unsafe fn new_i8_200(__arr: *mut array_i8_200) -> Self {
        Self { __data_: array_i8_200::data(__arr), __size_: 200 }
    }

    #[inline]
    pub unsafe fn new_i8_221(__arr: *mut array_i8_221) -> Self {
        Self { __data_: array_i8_221::data(__arr), __size_: 221 }
    }

    #[inline]
    pub unsafe fn new_i8_30(__arr: *mut array_i8_30) -> Self { Self { __data_: array_i8_30::data(__arr), __size_: 30 } }

    #[inline]
    pub unsafe fn new_i8_40(__arr: *mut array_i8_40) -> Self { Self { __data_: array_i8_40::data(__arr), __size_: 40 } }
}

impl span_Local_Value {
    #[inline]
    pub unsafe fn new_Local_Value_10(__arr: *mut array_Local_Value_10) -> Self {
        Self { __data_: array_Local_Value_10::data(__arr), __size_: 10 }
    }

    #[inline]
    pub unsafe fn new_Local_Value_1(__arr: *mut array_Local_Value_1) -> Self {
        Self { __data_: array_Local_Value_1::data(__arr), __size_: 1 }
    }

    #[inline]
    pub unsafe fn new_Local_Value_2(__arr: *mut array_Local_Value_2) -> Self {
        Self { __data_: array_Local_Value_2::data(__arr), __size_: 2 }
    }

    #[inline]
    pub unsafe fn new_Local_Value_4(__arr: *mut array_Local_Value_4) -> Self {
        Self { __data_: array_Local_Value_4::data(__arr), __size_: 4 }
    }

    #[inline]
    pub unsafe fn new_Local_Value_6(__arr: *mut array_Local_Value_6) -> Self {
        Self { __data_: array_Local_Value_6::data(__arr), __size_: 6 }
    }
}

impl span_const_i8_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_string {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_string {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl span_const_i8_ptr {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut *const i8 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_Local_Value {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *mut Local_Value {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_string {
    #[inline]
    pub unsafe fn data(self) -> *const string { self.__data_ }
}

impl span_string {
    #[inline]
    pub unsafe fn data(self) -> *mut string { self.__data_ }
}
