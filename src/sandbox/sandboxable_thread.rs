// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/sandboxable-thread.cc, src/sandbox/sandboxable-thread.h

use std::ptr;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use rt::{Place as _, Ptr, Text as _};

///
/// A thread that can be used with the V8 Sandbox's hardware support.
///
/// This class ensures that the thread is properly set up for hardware
/// sandboxing. In general, any thread that will run JavaScript and/or
/// WebAssembly code (which run sandboxed) must be sandboxable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxableThread {
    pub base: Thread,
}

rt::derives!(SandboxableThread, base: Thread);

impl SandboxableThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, options: Ptr<ThreadOptions>) {
        Thread::construct(self, options);
        self.m().vptr = Ptr::new(rt::table!(SANDBOXABLE_THREAD_VTABLE));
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
        type_info: ptr::null(),
        slots: SandboxableThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| rt::pure_virtual(),
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { (*p0).dispatch() },
        },
    },));

impl SandboxableThread {
    /// Perform per-thread hardware sandbox initialization before calling Run().
    pub unsafe fn dispatch(&self) { self.run(); }
}
