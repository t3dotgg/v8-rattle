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

use crate::opaque::{IOCodecvt, IOMarker, IOWideData};
use rt::{Place as _, Ptr, Text as _};

/// The tag name of this struct is _IO_FILE to preserve historic
/// C++ mangled names for functions taking FILE* arguments.
/// That name should not be used in new code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IOFILE {
    pub _flags: i32,
    /// The following pointers correspond to the C++ streambuf protocol.
    pub _io_read_ptr: Ptr<i8>,
    pub _io_read_end: Ptr<i8>,
    pub _io_read_base: Ptr<i8>,
    pub _io_write_base: Ptr<i8>,
    pub _io_write_ptr: Ptr<i8>,
    pub _io_write_end: Ptr<i8>,
    pub _io_buf_base: Ptr<i8>,
    pub _io_buf_end: Ptr<i8>,
    /// The following fields are used to support backing up and undo.
    /// Pointer to start of non-current get area.
    pub _io_save_base: Ptr<i8>,
    /// Pointer to first valid character of backup area
    pub _io_backup_base: Ptr<i8>,
    /// Pointer to end of non-current get area.
    pub _io_save_end: Ptr<i8>,
    pub _markers: Ptr<IOMarker>,
    pub _chain: Ptr<IOFILE>,
    pub _fileno: i32,
    pub _flags2: i32,
    /// This used to be _offset but it's too small.
    pub _old_offset: isize,
    /// 1+column number of pbase(); 0 is unknown.
    pub _cur_column: u16,
    pub _vtable_offset: i8,
    pub _shortbuf: [i8; 1],
    pub _lock: Ptr<rt::c_void>,
    pub _offset: isize,
    /// Wide character stream stuff.
    pub _codecvt: Ptr<IOCodecvt>,
    pub _wide_data: Ptr<IOWideData>,
    pub _freeres_list: Ptr<IOFILE>,
    pub _freeres_buf: Ptr<rt::c_void>,
    pub __pad5: usize,
    pub _mode: i32,
    /// Make sure we don't get into trouble again.
    pub _unused2: [i8; 15 * size_of::<i32>() - 4 * size_of::<Ptr<rt::c_void>>() - size_of::<usize>()],
}
