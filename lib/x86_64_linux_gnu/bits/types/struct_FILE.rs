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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/types/struct_FILE.h

use crate::opaque::{_IO_codecvt, _IO_marker, _IO_wide_data};

/// The tag name of this struct is _IO_FILE to preserve historic
/// C++ mangled names for functions taking FILE* arguments.
/// That name should not be used in new code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct _IO_FILE {
    pub _flags: i32,
    /// The following pointers correspond to the C++ streambuf protocol.
    pub _IO_read_ptr: *mut i8,
    pub _IO_read_end: *mut i8,
    pub _IO_read_base: *mut i8,
    pub _IO_write_base: *mut i8,
    pub _IO_write_ptr: *mut i8,
    pub _IO_write_end: *mut i8,
    pub _IO_buf_base: *mut i8,
    pub _IO_buf_end: *mut i8,
    /// The following fields are used to support backing up and undo.
    /// Pointer to start of non-current get area.
    pub _IO_save_base: *mut i8,
    /// Pointer to first valid character of backup area
    pub _IO_backup_base: *mut i8,
    /// Pointer to end of non-current get area.
    pub _IO_save_end: *mut i8,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: i32,
    pub _flags2: i32,
    /// This used to be _offset but it's too small.
    pub _old_offset: isize,
    /// 1+column number of pbase(); 0 is unknown.
    pub _cur_column: u16,
    pub _vtable_offset: i8,
    pub _shortbuf: [i8; 1],
    pub _lock: *mut rt::c_void,
    pub _offset: isize,
    /// Wide character stream stuff.
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut rt::c_void,
    pub __pad5: usize,
    pub _mode: i32,
    /// Make sure we don't get into trouble again.
    pub _unused2: [i8; 15 * size_of::<i32>() - 4 * size_of::<*mut rt::c_void>() - size_of::<usize>()],
}
