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
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_cf9af, __wrap_iter};
use crate::lib::__memory::pointer_traits::to_address;
use crate::lib::__ranges::data::data;
use crate::lib::__ranges::size::size;
use crate::lib::__vector::vector::vector_i32;
use crate::lib::array::__Cr_array_389e5;
use crate::lib::span::__Cr_span_af3c9;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;

impl __Cr_span_af3c9<i32, *mut i32> {
    #[inline]
    pub unsafe fn new_7c8f(__first: __wrap_iter<*mut i32>, __last: __wrap_iter<*mut i32>) -> Self {
        let this = Self {
            __data_: to_address::<*mut i32>(__first),
            __size_: __Cr_op_sub_T_T_218_cf9af::<i32>(__last, __first) as usize,
            _of: std::marker::PhantomData,
        };
        rt::check!(__Cr_op_sub_T_T_218_cf9af::<i32>(__last, __first) >= 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:448: libc++ Hardening assertion __last - __first >= 0 failed: invalid range in span's constructor (iterator, sentinel)\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn new_i32_0(__arr: *mut __Cr_array_389e5<i32, 4>) -> Self {
        Self { __data_: __Cr_array_389e5::<i32, 4>::data(__arr), __size_: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_vector_i32_ref(__r: *mut vector_i32) -> Self {
        Self {
            __data_: data.__data_call_T_const_54_2b195::<i32>(__r),
            __size_: size.__size_call_T_const_83_1567f::<i32>(__r),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_last_usize_const_313b2(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:491: libc++ Hardening assertion __count <= size() failed: span<T>::last(count): count out of range\n".as_ptr()));
        Self::__Cr_new_T_usize_439_06eeb(
            self.data().add(self.size()).offset((__count as isize).wrapping_neg()),
            __count,
        )
    }
}

impl __Cr_span_af3c9<u8, *const u8> {
    #[inline]
    pub unsafe fn new_ZoneBuffer_ref(__r: *mut ZoneBuffer) -> Self {
        Self {
            __data_: data.call_ZoneBuffer_ref(__r),
            __size_: size.call_ZoneBuffer_ref(__r),
            _of: std::marker::PhantomData,
        }
    }
}

impl __Cr_span_af3c9<i32, *const i32> {
    #[inline]
    pub unsafe fn __Cr_last_usize_const_4ad58(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:491: libc++ Hardening assertion __count <= size() failed: span<T>::last(count): count out of range\n".as_ptr()));
        Self::__Cr_new_T_usize_439_c8865(
            self.data().add(self.size()).offset((__count as isize).wrapping_neg()),
            __count,
        )
    }
}
