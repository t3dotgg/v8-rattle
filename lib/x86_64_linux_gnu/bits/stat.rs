// Copyright (C) 1999-2020 Free Software Foundation, Inc.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/stat.h

use crate::lib::x86_64_linux_gnu::bits::types::struct_timespec::timespec;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// Versions of the `struct stat' data structure.

// i386 versions of the `xmknod' interface.

// x86-64 versions of the `xmknod' interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stat {
    pub st_dev: usize,
    pub st_ino: usize,
    pub st_nlink: usize,
    pub st_mode: u32,
    pub st_uid: u32,
    pub st_gid: u32,
    pub __pad0: i32,
    pub st_rdev: usize,
    pub st_size: isize,
    pub st_blksize: isize,
    pub st_blocks: isize,
    /// Nanosecond resolution timestamps are stored in a format
    /// equivalent to 'struct timespec'.  This is the type used
    /// whenever possible but the Unix namespace rules do not allow the
    /// identifier 'timespec' to appear in the <sys/stat.h> header.
    /// Therefore we have to handle the use of this header in strictly
    /// standard-compliant sources special.
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved: [isize; 3],
}
