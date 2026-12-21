// Define __sigval_t.
// Copyright (C) 1997-2020 Free Software Foundation, Inc.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/types/__sigval_t.h

use rt::{Place as _, Ptr, Text as _};

// Type for data associated with a signal.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sigval {
    pub sival_ptr: Ptr<rt::c_void>,
}

impl sigval {
    #[inline(always)]
    pub unsafe fn sival_int(&self) -> Ptr<i32> { Ptr::new(&raw const self.sival_ptr as *mut i32) }
}
