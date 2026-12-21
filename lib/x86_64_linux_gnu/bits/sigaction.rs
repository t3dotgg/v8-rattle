// The proper definitions for Linux's sigaction.
// Copyright (C) 1993-2020 Free Software Foundation, Inc.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/sigaction.h

use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;
use rt::{Place as _, Ptr, Text as _};

/// Structure describing the action to be taken when a signal arrives.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sigaction {
    // Signal handler.
    pub __sigaction_handler: SigactionUnion,
    /// Additional set of signals to be blocked.
    pub sa_mask: __sigset_t,
    /// Special flags.
    pub sa_flags: i32,
    /// Restore handler.
    pub sa_restorer: Option<unsafe extern "C" fn()>,
}

// Signal handler.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SigactionUnion {
    /// Used if SA_SIGINFO is not set.
    pub sa_handler: Option<unsafe extern "C" fn(i32)>,
}

impl SigactionUnion {
    /// Used if SA_SIGINFO is set.
    #[inline(always)]
    pub unsafe fn sa_sigaction(&self) -> Ptr<Option<unsafe extern "C" fn(i32, *mut siginfo_t, *mut rt::c_void)>> {
        Ptr::new(&raw const self.sa_handler as *mut Option<unsafe extern "C" fn(i32, *mut siginfo_t, *mut rt::c_void)>)
    }
}
