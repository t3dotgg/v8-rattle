// Copyright (C) 1991-2020 Free Software Foundation, Inc.
// This file is part of the GNU C Library.
//
// The GNU C Library is free software; you can redistribute it and/or
// modify it under the terms of the GNU Lesser General Public
// License as published by the Free Software Foundation; either
// version 2.1 of the License, or (at your option) any later version.
//
// The GNU C Library is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
// Lesser General Public License for more details.
//
// You should have received a copy of the GNU Lesser General Public
// License along with the GNU C Library; if not, see
// <https://www.gnu.org/licenses/>.
//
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/string.h, third_party/libc++/src/include/__string/char_traits.h, third_party/libc++/src/include/__string/constexpr_c_functions.h, third_party/libc++/src/include/string
// What libv8.so has in another form than lib/string.rs, or alone.

use super::*;
use crate::lib::functional::EqWithLhs;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;

#[inline]
pub unsafe fn __constexpr_memmove_fn(
    __dest: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __src: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __n: __element_count,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<Option<unsafe extern "C" fn(*mut Isolate)>>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_fn_const(
    __dest: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __src: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    __n: __element_count,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<Option<unsafe extern "C" fn(*mut Isolate)>>()),
    );
    __dest
}

rt::forward!(*const string as EqWithLhs<string>: eq(__lhs: Self, __rhs: Self) -> bool = eq);

rt::forward!(*const string as EqWithLhs<i8>: eq(__lhs: Self, __rhs: *const i8) -> bool = eq_str);
