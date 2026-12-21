// Copyright (C) 2002-2020 Free Software Foundation, Inc.
// This file is part of the GNU C Library.
// Contributed by Ulrich Drepper <drepper@redhat.com>, 2002.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/semaphore.h

use rt::{Place as _, Ptr, Text as _};

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct sem_t {
    pub __size: [i8; 32],
}

impl sem_t {
    #[inline(always)]
    pub unsafe fn __align(&self) -> Ptr<isize> { Ptr::new(&raw const self.__size as *mut isize) }
}
