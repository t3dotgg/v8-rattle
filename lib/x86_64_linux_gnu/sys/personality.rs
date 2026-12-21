// Copyright (C) 2002-2020 Free Software Foundation, Inc.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/sys/personality.h

use rt::{Place as _, Ptr, Text as _};

// Taken verbatim from Linux 2.6 (include/linux/personality.h).

/// Flags for bug emulation.
/// These occupy the top three bytes.
pub type Enum = u32;
pub const UNAME26: Enum = 0x0020000;
pub const ADDR_NO_RANDOMIZE: Enum = 0x0040000;
pub const FDPIC_FUNCPTRS: Enum = 0x0080000;
pub const MMAP_PAGE_ZERO: Enum = 0x0100000;
pub const ADDR_COMPAT_LAYOUT: Enum = 0x0200000;
pub const READ_IMPLIES_EXEC: Enum = 0x0400000;
pub const ADDR_LIMIT_32BIT: Enum = 0x0800000;
pub const SHORT_INODE: Enum = 0x1000000;
pub const WHOLE_SECONDS: Enum = 0x2000000;
pub const STICKY_TIMEOUTS: Enum = 0x4000000;
pub const ADDR_LIMIT_3GB: Enum = 0x8000000;
