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

use crate::imports::__libcpp_verbose_abort;
use crate::lib::iterator::{__wrap_iter, sub_wrap_iter_ptr_ptr___wrap_iter};
use crate::lib::memory::to_address;
use crate::lib::ranges::{DATA, SIZE};
use crate::lib::span::span;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;

impl span<i32> {
    #[inline]
    pub unsafe fn with_first_i32(__first: __wrap_iter<*mut i32>, __last: __wrap_iter<*mut i32>) -> Self {
        let this = Self {
            __data: to_address::<*mut i32>(__first),
            __size: sub_wrap_iter_ptr_ptr___wrap_iter::<i32>(__last, __first) as usize,
            _of: std::marker::PhantomData,
        };
        rt::check!(sub_wrap_iter_ptr_ptr___wrap_iter::<i32>(__last, __first) >= 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"span:448: libc++ Hardening assertion __last - __first >= 0 failed: invalid range in span's constructor (iterator, sentinel)\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn last(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:491: libc++ Hardening assertion __count <= size() failed: span<T>::last(count): count out of range\n".as_ptr()));
        Self::with_first_ptr(self.data().add(self.size()).offset((__count as isize).wrapping_neg()), __count)
    }
}

impl span<u8, *const u8> {
    #[inline]
    pub unsafe fn from_r_zone_buffer(__r: *mut ZoneBuffer) -> Self {
        Self {
            __data: DATA.call_ref::<ZoneBuffer, *mut u8>(__r),
            __size: SIZE.call_t_ref::<ZoneBuffer>(__r),
            _of: std::marker::PhantomData,
        }
    }
}

impl span<i32, *const i32> {
    #[inline]
    pub unsafe fn last(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:491: libc++ Hardening assertion __count <= size() failed: span<T>::last(count): count out of range\n".as_ptr()));
        Self::with_first(self.data().add(self.size()).offset((__count as isize).wrapping_neg()), __count)
    }
}
