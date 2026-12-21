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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/sys/utsname.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Structure describing the system and machine.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct utsname {
    /// Name of the implementation of the operating system.
    pub sysname: [i8; 65],
    /// Name of this node on the network.
    pub nodename: [i8; 65],
    /// Current release level of this implementation.
    pub release: [i8; 65],
    /// Current version level of this release.
    pub version: [i8; 65],
    /// Name of the hardware type the system is running on.
    pub machine: [i8; 65],
    // Name of the domain of this node on the network.
    pub domainname: [i8; 65],
}
