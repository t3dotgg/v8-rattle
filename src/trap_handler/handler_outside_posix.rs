// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/trap-handler/handler-outside-posix.cc

use crate::imports::sigemptyset;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::trap_handler::handler_inside_posix::{HandleSignal, kOobSignal};

pub static g_old_handler: rt::Global<sigaction> = rt::Global::zeroed();

// When using the default signal handler, we save the old one to restore in case
// V8 chooses not to handle the signal.
pub static g_is_default_signal_handler_registered: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn RegisterDefaultTrapHandler() -> bool {
    if *g_is_default_signal_handler_registered.p() {
        RegisterDefaultTrapHandler_Lambda::call(&RegisterDefaultTrapHandler_Lambda { _empty: 0 });
        rt::unreachable();
    }
    rt::large!(action, sigaction);
    *(*action).__sigaction_handler.sa_sigaction() =
        rt::c_callback(Some(HandleSignal as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
    // Use SA_ONSTACK so that iff an alternate signal stack was registered via
    // sigaltstack, that one is used for handling the signal instead of the
    // default stack. This can be useful if for example the stack pointer is
    // corrupted or a stack overflow is triggered as that may cause the trap
    // handler to crash if it runs on the default stack. We assume that other
    // parts, e.g. Asan or the v8 sandbox testing infrastructure, will register
    // the alternate stack if necessary.
    (*action).sa_flags = 4 | 0x08000000;
    sigemptyset(&raw mut (*action).sa_mask);
    // {sigaction} installs a new custom segfault handler. On success, it returns
    // 0. If we get a nonzero value, we report an error to the caller by returning
    // false.
    if rt::sigaction(kOobSignal, action as *const rt::c_void, g_old_handler.p() as *mut rt::c_void) != 0 {
        return false;
    }
    *g_is_default_signal_handler_registered.p() = true;
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterDefaultTrapHandler_Lambda {
    pub _empty: u8,
}

impl RegisterDefaultTrapHandler_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}

pub unsafe fn RemoveTrapHandler() {
    if *g_is_default_signal_handler_registered.p() {
        if rt::sigaction(kOobSignal, g_old_handler.p() as *const rt::c_void, std::ptr::null_mut::<rt::c_void>()) == 0 {
            *g_is_default_signal_handler_registered.p() = false;
        }
    }
}
