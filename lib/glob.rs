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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/glob.h

use crate::lib::x86_64_linux_gnu::bits::dirent::dirent;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct glob_t {
    pub gl_pathc: usize,
    pub gl_pathv: Ptr<Ptr<i8>>,
    pub gl_offs: usize,
    pub gl_flags: i32,
    /// If the GLOB_ALTDIRFUNC flag is set, the following functions
    /// are used instead of the normal file access functions.
    pub gl_closedir: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    pub gl_readdir: Option<unsafe extern "C" fn(*mut rt::c_void) -> *mut dirent>,
    pub gl_opendir: Option<unsafe extern "C" fn(*const i8) -> *mut rt::c_void>,
    pub gl_lstat: Option<unsafe extern "C" fn(*const i8, *mut stat) -> i32>,
    pub gl_stat: Option<unsafe extern "C" fn(*const i8, *mut stat) -> i32>,
}
