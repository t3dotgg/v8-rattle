// Declaration of common pthread types for all architectures.
// Copyright (C) 2017-2020 Free Software Foundation, Inc.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/pthreadtypes.h

use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "v8")]
use crate::lib::x86_64_linux_gnu::bits::struct_mutex::__pthread_mutex_s;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::x86_64_linux_gnu::bits::thread_shared_types::__pthread_cond_s;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pthread_mutexattr_t {
    pub __align: i32,
}

impl pthread_mutexattr_t {
    #[inline(always)]
    pub unsafe fn __size(&self) -> Ptr<[i8; 4]> { Ptr::new(&raw const self.__align as *mut [i8; 4]) }
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct pthread_attr_t {
    pub __size: [i8; 56],
}

impl pthread_attr_t {
    #[inline(always)]
    pub unsafe fn __align(&self) -> Ptr<isize> { Ptr::new(&raw const self.__size as *mut isize) }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct pthread_mutex_t {
    pub __data: __pthread_mutex_s,
}

#[cfg(feature = "v8")]
impl pthread_mutex_t {
    #[inline(always)]
    pub unsafe fn __size(&self) -> Ptr<[i8; 40]> { Ptr::new(&raw const self.__data as *mut [i8; 40]) }

    #[inline(always)]
    pub unsafe fn __align(&self) -> Ptr<isize> { Ptr::new(&raw const self.__data as *mut isize) }
}

#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct pthread_cond_t {
    pub __data: __pthread_cond_s,
}

#[cfg(feature = "testing")]
impl pthread_cond_t {
    #[inline(always)]
    pub unsafe fn __size(&self) -> Ptr<[i8; 48]> { Ptr::new(&raw const self.__data as *mut [i8; 48]) }

    #[inline(always)]
    pub unsafe fn __align(&self) -> Ptr<i64> { Ptr::new(&raw const self.__data as *mut i64) }
}
