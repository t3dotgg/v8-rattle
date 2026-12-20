// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/sandboxable-thread.cc, src/sandbox/sandboxable-thread.h

use crate::src::base::platform::platform::{Thread, Thread_Options, Thread_vtable};

impl SandboxableThread {
    /// Perform per-thread hardware sandbox initialization before calling Run().
    pub unsafe fn Dispatch(this: *mut Self) { ((**(this as *const *const Thread_vtable)).Run)(this as *mut Thread); }
}

///
/// A thread that can be used with the V8 Sandbox's hardware support.
///
/// This class ensures that the thread is properly set up for hardware
/// sandboxing. In general, any thread that will run JavaScript and/or
/// WebAssembly code (which run sandboxed) must be sandboxable.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxableThread {
    pub base: Thread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxableThread_vtable {
    pub destroy: unsafe fn(*mut SandboxableThread),
    pub delete: unsafe fn(*mut SandboxableThread),
    pub Run: unsafe fn(*mut SandboxableThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut SandboxableThread),
    pub Dispatch: unsafe fn(*mut SandboxableThread),
}

pub static SandboxableThread_VTABLE: rt::Const<(rt::VTable<SandboxableThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SandboxableThread_vtable {
            destroy: SandboxableThread::dtor,
            delete: |p0| unsafe {
                SandboxableThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| rt::pure_virtual(),
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: SandboxableThread::Dispatch,
        },
    },));

impl SandboxableThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, options: *const Thread_Options) {
        Thread::ctor(this as *mut Thread, options);
        (*this).base.vptr = &raw const SandboxableThread_VTABLE.0.0.slots as *const rt::Table;
    }
}
