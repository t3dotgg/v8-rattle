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

use crate::lib::x86_64_linux_gnu::bits::types::__sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::types::stack_t::stack_t;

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
    pub fpregs: *mut _libc_fpstate,
    pub __reserved1: [u64; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ucontext_t {
    pub uc_flags: usize,
    pub uc_link: *mut ucontext_t,
    pub uc_stack: stack_t,
    pub uc_mcontext: mcontext_t,
    pub uc_sigmask: __sigset_t,
    pub __fpregs_mem: _libc_fpstate,
    pub __ssp: [u64; 4],
}
