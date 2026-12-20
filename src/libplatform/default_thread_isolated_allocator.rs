// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-thread-isolated-allocator.cc, src/libplatform/default-thread-isolated-allocator.h

use crate::imports::{address_of_pkey_alloc, pkey_alloc, pkey_free, uname};
use crate::include::v8_platform::{ThreadIsolatedAllocator, ThreadIsolatedAllocator_Type, thread_isolated_allocator_type};
use crate::lib::x86_64_linux_gnu::sys::utsname::utsname;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::platform::memory_protection_key::pkey_alloc_plain;

pub unsafe fn KernelHasPkruFix() -> bool {
    // PKU was broken on Linux kernels before 5.13 (see
    // https://lore.kernel.org/all/20210623121456.399107624@linutronix.de/).
    // A fix is also included in the 5.4.182 and 5.10.103 versions ("x86/fpu:
    // Correct pkru/xstate inconsistency" by Brian Geffon <bgeffon@google.com>).
    // Thus check the kernel version we are running on, and bail out if does not
    // contain the fix.
    rt::local!(uname_buffer, utsname);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, uname(uname_buffer));
    rt::check!(_cmp, V8_Fatal, c"0 == uname(&uname_buffer)");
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

pub unsafe fn PkeyAlloc() -> i32 {
    if !rt::if_defined(address_of_pkey_alloc(), Some(pkey_alloc_plain as unsafe fn(u32, u32) -> i32)).is_some() {
        return -1;
    }
    if PkeyAlloc_kernel_has_pkru_fix_guard.begin() {
        *PkeyAlloc_kernel_has_pkru_fix.p() = KernelHasPkruFix();
        PkeyAlloc_kernel_has_pkru_fix_guard.end();
    }
    if !*PkeyAlloc_kernel_has_pkru_fix.p() {
        return -1;
    }
    pkey_alloc(0, 2)
}

pub static PkeyAlloc_kernel_has_pkru_fix: rt::Global<bool> = rt::Global::zeroed();

pub static PkeyAlloc_kernel_has_pkru_fix_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn PkeyFree(pkey: i32) -> i32 { pkey_free(pkey) }

impl DefaultThreadIsolatedAllocator {
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ThreadIsolatedAllocator) = ThreadIsolatedAllocator::new();
        (*this).base.vptr = &raw const DefaultThreadIsolatedAllocator_VTABLE.0.0.slots as *const rt::Table;
        (*this).pkey_ = PkeyAlloc();
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DefaultThreadIsolatedAllocator_VTABLE.0.0.slots as *const rt::Table;
        if (*this).pkey_ != -1 {
            PkeyFree((*this).pkey_);
        }
        ThreadIsolatedAllocator::dtor(this as *mut ThreadIsolatedAllocator);
    }

    /// TODO(sroettger): this should return thread isolated (e.g. pkey-tagged) memory
    ///                  for testing.
    pub unsafe fn Allocate(this: *mut Self, size: usize) -> *mut rt::c_void { rt::malloc(size) }

    pub unsafe fn Free(this: *mut Self, object: *mut rt::c_void) { rt::free(object); }

    pub unsafe fn Type(this: *const Self) -> ThreadIsolatedAllocator_Type { thread_isolated_allocator_type::kPkey }

    pub unsafe fn Pkey(this: *const Self) -> i32 { (*this).pkey_ }

    pub unsafe fn Valid(this: *const Self) -> bool { (*this).pkey_ != -1 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultThreadIsolatedAllocator {
    pub base: ThreadIsolatedAllocator,
    pub pkey_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultThreadIsolatedAllocator_vtable {
    pub destroy: unsafe fn(*mut DefaultThreadIsolatedAllocator),
    pub delete: unsafe fn(*mut DefaultThreadIsolatedAllocator),
    pub Allocate: unsafe fn(*mut DefaultThreadIsolatedAllocator, usize) -> *mut rt::c_void,
    pub Free: unsafe fn(*mut DefaultThreadIsolatedAllocator, *mut rt::c_void),
    pub Type: unsafe fn(*const DefaultThreadIsolatedAllocator) -> ThreadIsolatedAllocator_Type,
    pub Pkey: unsafe fn(*const DefaultThreadIsolatedAllocator) -> i32,
}

pub static DefaultThreadIsolatedAllocator_VTABLE: rt::Const<(rt::VTable<DefaultThreadIsolatedAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultThreadIsolatedAllocator_vtable {
            destroy: DefaultThreadIsolatedAllocator::dtor,
            delete: |p0| unsafe {
                DefaultThreadIsolatedAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Allocate: DefaultThreadIsolatedAllocator::Allocate,
            Free: DefaultThreadIsolatedAllocator::Free,
            Type: DefaultThreadIsolatedAllocator::Type,
            Pkey: DefaultThreadIsolatedAllocator::Pkey,
        },
    },));
