// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-thread-isolated-allocator.cc, src/libplatform/default-thread-isolated-allocator.h

use std::ptr;
use crate::imports;
use crate::imports::{address_of_pkey_alloc, uname};
use crate::include::v8_platform::{ThreadIsolatedAllocator, ThreadIsolatedAllocatorType};
use crate::lib::x86_64_linux_gnu::sys::utsname::utsname;
use crate::src::base::logging::check_eq;
use crate::src::base::platform::memory_protection_key::pkey_alloc_plain;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultThreadIsolatedAllocator {
    pub base: ThreadIsolatedAllocator,
    pub pkey: i32,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultThreadIsolatedAllocatorVtable {
    pub destroy: unsafe fn(*mut DefaultThreadIsolatedAllocator),
    pub delete: unsafe fn(*mut DefaultThreadIsolatedAllocator),
    pub allocate: unsafe fn(*mut DefaultThreadIsolatedAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe fn(*mut DefaultThreadIsolatedAllocator, *mut rt::c_void),
    pub type_: unsafe fn(*const DefaultThreadIsolatedAllocator) -> i32,
    pub pkey: unsafe fn(*const DefaultThreadIsolatedAllocator) -> i32,
}

#[cfg(not(feature = "libv8.so"))]
pub static DEFAULT_THREAD_ISOLATED_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<DefaultThreadIsolatedAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DefaultThreadIsolatedAllocatorVtable {
            destroy: DefaultThreadIsolatedAllocator::destroy,
            delete: |p0| unsafe {
                DefaultThreadIsolatedAllocator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate: DefaultThreadIsolatedAllocator::allocate,
            free: DefaultThreadIsolatedAllocator::free,
            type_: |p0| unsafe { DefaultThreadIsolatedAllocator::type_(p0) as i32 },
            pkey: DefaultThreadIsolatedAllocator::pkey,
        },
    },));

pub unsafe fn kernel_has_pkru_fix() -> bool {
    // PKU was broken on Linux kernels before 5.13 (see
    // https://lore.kernel.org/all/20210623121456.399107624@linutronix.de/).
    // A fix is also included in the 5.4.182 and 5.10.103 versions ("x86/fpu:
    // Correct pkru/xstate inconsistency" by Brian Geffon <bgeffon@google.com>).
    // Thus check the kernel version we are running on, and bail out if does not
    // contain the fix.
    rt::local!(uname_buffer, utsname);
    check_eq!(0, uname(uname_buffer), c"0 == uname(&uname_buffer)");
    let mut kernel: i32 = 0;
    let mut major: i32 = 0;
    let mut minor: i32 = 0;
    // Conservatively return if the release does not match the format we expect.
    if rt::sscanf(
        &raw mut (*uname_buffer).release as *const i8,
        c"%d.%d.%d".as_ptr(),
        rt::va!(&raw mut kernel, &raw mut major, &raw mut minor),
    ) != 3
    {
        return false;
    }
    // anything >= 5.13
    // 5.4 >= 5.4.182
    // 5.10 >= 5.10.103
    kernel > 5
        || (kernel == 5 && major >= 13)
        || (kernel == 5 && major == 4 && minor >= 182)
        || (kernel == 5 && major == 10 && minor >= 103)
}

pub unsafe fn pkey_alloc() -> i32 {
    if rt::if_defined(address_of_pkey_alloc(), Some(pkey_alloc_plain as unsafe fn(u32, u32) -> i32)).is_none() {
        return -1;
    }
    if KERNEL_HAS_PKRU_FIX_GUARD.begin() {
        *KERNEL_HAS_PKRU_FIX.p() = kernel_has_pkru_fix();
        KERNEL_HAS_PKRU_FIX_GUARD.end();
    }
    if !*KERNEL_HAS_PKRU_FIX.p() {
        return -1;
    }
    imports::pkey_alloc(0, 2)
}

pub static KERNEL_HAS_PKRU_FIX: rt::Global<bool> = rt::Global::zeroed();

pub static KERNEL_HAS_PKRU_FIX_GUARD: rt::StaticGuard = rt::StaticGuard::new();

// DCHECK(pkey_free);
pub unsafe fn pkey_free(pkey: i32) -> i32 { imports::pkey_free(pkey) }

impl DefaultThreadIsolatedAllocator {
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ThreadIsolatedAllocator) = ThreadIsolatedAllocator::new();
        (*this).base.vptr = rt::table!(DEFAULT_THREAD_ISOLATED_ALLOCATOR_VTABLE);
        (*this).pkey = pkey_alloc();
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DEFAULT_THREAD_ISOLATED_ALLOCATOR_VTABLE);
        if (*this).pkey != -1 {
            pkey_free((*this).pkey);
        }
        ThreadIsolatedAllocator::destroy(this as *mut ThreadIsolatedAllocator);
    }

    /// TODO(sroettger): this should return thread isolated (e.g. pkey-tagged) memory
    ///                  for testing.
    pub unsafe fn allocate(this: *mut Self, size: usize) -> *mut rt::c_void { rt::malloc(size) }

    pub unsafe fn free(this: *mut Self, object: *mut rt::c_void) { rt::free(object); }

    pub unsafe fn type_(this: *const Self) -> ThreadIsolatedAllocatorType { ThreadIsolatedAllocatorType::Pkey }

    pub unsafe fn pkey(this: *const Self) -> i32 { (*this).pkey }

    pub unsafe fn valid(this: *const Self) -> bool { (*this).pkey != -1 }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/libplatform/default_thread_isolated_allocator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
