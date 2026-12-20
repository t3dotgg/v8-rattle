// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/sandboxable-thread.cc, src/sandbox/sandboxable-thread.h

use crate::src::base::platform::platform::{Thread, ThreadOptions, ThreadVtable};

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

impl SandboxableThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, options: *const ThreadOptions) {
        Thread::construct(this as *mut Thread, options);
        (*this).base.vptr = &raw const SANDBOXABLE_THREAD_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxableThreadVtable {
    pub destroy: unsafe fn(*mut SandboxableThread),
    pub delete: unsafe fn(*mut SandboxableThread),
    pub run: unsafe fn(*mut SandboxableThread),
    pub notify_started_and_dispatch: unsafe fn(*mut SandboxableThread),
    pub dispatch: unsafe fn(*mut SandboxableThread),
}

pub static SANDBOXABLE_THREAD_VTABLE: rt::Const<(rt::VTable<SandboxableThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SandboxableThreadVtable {
            destroy: SandboxableThread::destroy,
            delete: |p0| unsafe {
                SandboxableThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| rt::pure_virtual(),
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: SandboxableThread::dispatch,
        },
    },));

impl SandboxableThread {
    /// Perform per-thread hardware sandbox initialization before calling Run().
    pub unsafe fn dispatch(this: *mut Self) { ((**(this as *const *const ThreadVtable)).run)(this as *mut Thread); }
}
