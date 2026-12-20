// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/trap-handler/handler-outside-posix.cc

use crate::imports::sigemptyset;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::trap_handler::handler_inside_posix::{HandleSignal, kOobSignal};

// PLEASE READ BEFORE CHANGING THIS FILE!
//
// This file implements the support code for the out of bounds signal handler.
// Nothing in here actually runs in the signal handler, but the code here
// manipulates data structures used by the signal handler so we still need to be
// careful. In order to minimize this risk, here are some rules to follow.
//
// 1. Avoid introducing new external dependencies. The files in src/trap-handler
//    should be as self-contained as possible to make it easy to audit the code.
//
// 2. Any changes must be reviewed by someone from the crash reporting
//    or security team. Se OWNERS for suggested reviewers.
//
// For more information, see:
// https://docs.google.com/document/d/17y4kxuHFrVxAiuCP_FFtFA2HP5sNPsCD10KEx17Hz6M
//
// For the code that runs in the signal handler itself, see handler-inside.cc.

pub static g_old_handler: rt::Global<sigaction> = rt::Global::zeroed();

/// When using the default signal handler, we save the old one to restore in case
/// V8 chooses not to handle the signal.
pub static g_is_default_signal_handler_registered: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn RegisterDefaultTrapHandler() -> bool {
    if *g_is_default_signal_handler_registered.p() {
        RegisterDefaultTrapHandler_Lambda::call(&RegisterDefaultTrapHandler_Lambda { _empty: 0 });
        rt::unreachable();
    }
    rt::local!(action, sigaction);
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
