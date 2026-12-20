// Common threading primitives definitions for both POSIX and C11.
// Copyright (C) 2017-2020 Free Software Foundation, Inc.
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
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/thread-shared-types.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __pthread_internal_list {
    pub __prev: *mut __pthread_internal_list,
    pub __next: *mut __pthread_internal_list,
}

// Arch-specific mutex definitions.  A generic implementation is provided
// by sysdeps/nptl/bits/struct_mutex.h.  If required, an architecture
// can override it by defining:
//
// 1. struct __pthread_mutex_s (used on both pthread_mutex_t and mtx_t
// definition).  It should contains at least the internal members
// defined in the generic version.
//
// 2. __LOCK_ALIGNMENT for any extra attribute for internal lock used with
// atomic operations.
//
// 3. The macro __PTHREAD_MUTEX_INITIALIZER used for static initialization.
// It should initialize the mutex internal flag.

// Arch-sepecific read-write lock definitions.  A generic implementation is
// provided by struct_rwlock.h.  If required, an architecture can override it
// by defining:
//
// 1. struct __pthread_rwlock_arch_t (used on pthread_rwlock_t definition).
// It should contain at least the internal members defined in the
// generic version.
//
// 2. The macro __PTHREAD_RWLOCK_INITIALIZER used for static initialization.
// It should initialize the rwlock internal type.

// Common definition of pthread_cond_t.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __pthread_cond_s {
    pub __wseq: u64,
    pub __g1_start: u64,
    pub __g_refs: [u32; 2],
    pub __g_size: [u32; 2],
    pub __g1_orig_size: u32,
    pub __wrefs: u32,
    pub __g_signals: [u32; 2],
}

impl __pthread_cond_s {
    #[inline(always)]
    pub unsafe fn __wseq32(&self) -> *mut __pthread_cond_s_Union_Struct_97 {
        &raw const *self as *mut __pthread_cond_s_Union_Struct_97
    }

    #[inline(always)]
    pub unsafe fn __g1_start32(&self) -> *mut __pthread_cond_s_Union_Struct_106 {
        (&raw const *self as *mut u8).add(8) as *mut __pthread_cond_s_Union_Struct_106
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __pthread_cond_s_Union_Struct_97 {
    pub __low: u32,
    pub __high: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __pthread_cond_s_Union_Struct_106 {
    pub __low: u32,
    pub __high: u32,
}
