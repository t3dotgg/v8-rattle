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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/pthread.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Mutex types.
pub type Enum = u32;
pub const PTHREAD_MUTEX_TIMED_NP: Enum = 0;
pub const PTHREAD_MUTEX_RECURSIVE_NP: Enum = 1;
pub const PTHREAD_MUTEX_ERRORCHECK_NP: Enum = 2;
pub const PTHREAD_MUTEX_ADAPTIVE_NP: Enum = 3;
pub const PTHREAD_MUTEX_NORMAL: Enum = PTHREAD_MUTEX_TIMED_NP;
pub const PTHREAD_MUTEX_RECURSIVE: Enum = PTHREAD_MUTEX_RECURSIVE_NP;
pub const PTHREAD_MUTEX_ERRORCHECK: Enum = PTHREAD_MUTEX_ERRORCHECK_NP;
pub const PTHREAD_MUTEX_DEFAULT: Enum = PTHREAD_MUTEX_NORMAL;
pub const PTHREAD_MUTEX_FAST_NP: Enum = PTHREAD_MUTEX_TIMED_NP;

/// Compare two thread identifiers.
/// Optimizations.
#[inline]
pub unsafe fn pthread_equal(__thread1: usize, __thread2: usize) -> i32 { (__thread1 == __thread2) as i32 }
