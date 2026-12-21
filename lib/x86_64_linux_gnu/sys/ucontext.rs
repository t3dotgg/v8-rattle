// Copyright (C) 2001-2020 Free Software Foundation, Inc.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/sys/ucontext.h

use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::types::stack_t::stack_t;
use rt::{Place as _, Ptr, Text as _};

/// Number of each register in the `gregset_t' array.
pub type Enum = u32;
pub const REG_R8: Enum = 0;
pub const REG_R9: Enum = 1;
pub const REG_R10: Enum = 2;
pub const REG_R11: Enum = 3;
pub const REG_R12: Enum = 4;
pub const REG_R13: Enum = 5;
pub const REG_R14: Enum = 6;
pub const REG_R15: Enum = 7;
pub const REG_RDI: Enum = 8;
pub const REG_RSI: Enum = 9;
pub const REG_RBP: Enum = 10;
pub const REG_RBX: Enum = 11;
pub const REG_RDX: Enum = 12;
pub const REG_RAX: Enum = 13;
pub const REG_RCX: Enum = 14;
pub const REG_RSP: Enum = 15;
pub const REG_RIP: Enum = 16;
pub const REG_EFL: Enum = 17;
pub const REG_CSGSFS: Enum = 18;
pub const REG_ERR: Enum = 19;
pub const REG_TRAPNO: Enum = 20;
pub const REG_OLDMASK: Enum = 21;
pub const REG_CR2: Enum = 22;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _libc_fpxreg {
    pub significand: [u16; 4],
    pub exponent: u16,
    pub __glibc_reserved1: [u16; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _libc_xmmreg {
    pub element: [u32; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _libc_fpstate {
    /// 64-bit FXSAVE format.
    pub cwd: u16,
    pub swd: u16,
    pub ftw: u16,
    pub fop: u16,
    pub rip: usize,
    pub rdp: usize,
    pub mxcsr: u32,
    pub mxcr_mask: u32,
    pub _st: [_libc_fpxreg; 8],
    pub _xmm: [_libc_xmmreg; 16],
    pub __glibc_reserved1: [u32; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct mcontext_t {
    pub gregs: [i64; 23],
    /// Note that fpregs is a pointer.
    pub fpregs: Ptr<_libc_fpstate>,
    pub __reserved1: [u64; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ucontext_t {
    pub uc_flags: usize,
    pub uc_link: Ptr<ucontext_t>,
    pub uc_stack: stack_t,
    pub uc_mcontext: mcontext_t,
    pub uc_sigmask: __sigset_t,
    pub __fpregs_mem: _libc_fpstate,
    pub __ssp: [u64; 4],
}
