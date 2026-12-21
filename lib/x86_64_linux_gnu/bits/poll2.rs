// Checking macros for poll functions.
// Copyright (C) 2012-2020 Free Software Foundation, Inc.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/poll2.h

use crate::imports::__poll_alias;
use crate::lib::x86_64_linux_gnu::sys::poll::pollfd;
use rt::{Place as _, Ptr, Text as _};

/// Poll the file descriptors described by the NFDS structures starting at
/// FDS.  If TIMEOUT is nonzero and not -1, allow TIMEOUT milliseconds for
/// an event to occur; if TIMEOUT is -1, block until an event occurs.
/// Returns the number of file descriptors with events, zero if timed out,
/// or -1 for errors.
///
/// This function is a cancellation point and therefore not marked with
/// __THROW.
#[inline(always)]
pub unsafe fn poll(__fds: *mut pollfd, __nfds: usize, __timeout: i32) -> i32 {
    let __fds = Ptr::new(__fds);
    __poll_alias(__fds.raw(), __nfds, __timeout)
}
