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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/setjmp.h

use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;
use rt::{Place as _, Ptr, Text as _};

/// Calling environment, plus possibly a saved signal mask.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __jmp_buf_tag {
    /// NOTE: The machine-dependent definitions of `__sigsetjmp'
    /// assume that a `jmp_buf' begins with a `__jmp_buf' and that
    /// `__mask_was_saved' follows it.  Do not move these members
    /// or add others before it.
    pub __jmpbuf: [isize; 8],
    pub __mask_was_saved: i32,
    pub __saved_mask: __sigset_t,
}
