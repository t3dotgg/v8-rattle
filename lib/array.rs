// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/array

use crate::imports::__libcpp_verbose_abort_87ddb;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_bool_16 {
    pub __elems_: [bool; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i32_2 {
    pub __elems_: [i32; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i32_3 {
    pub __elems_: [i32; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i32_4 {
    pub __elems_: [i32; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i32_5 {
    pub __elems_: [i32; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i32_6 {
    pub __elems_: [i32; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u32_128 {
    pub __elems_: [u32; 128],
}

impl array_bool_16 {
    // element access:
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut bool {
        rt::check!(
            __n < 16,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut bool).add(__n)
    }
}

impl array_u32_128 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut u32 {
        rt::check!(
            __n < 128,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut u32).add(__n)
    }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const u32 {
        rt::check!(
            __n < 128,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const u32).add(__n)
    }
}
