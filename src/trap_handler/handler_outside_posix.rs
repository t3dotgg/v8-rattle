// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/trap-handler/handler-outside-posix.cc

use crate::imports::sigemptyset;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::trap_handler::handler_inside_posix::{OOB_SIGNAL, handle_signal_plain};
use rt::{Place as _, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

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

pub static G_OLD_HANDLER: rt::Global<sigaction> = rt::Global::zeroed();

/// When using the default signal handler, we save the old one to restore in case
/// V8 chooses not to handle the signal.
pub static G_IS_DEFAULT_SIGNAL_HANDLER_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn register_default_trap_handler() -> bool {
    if !!*G_IS_DEFAULT_SIGNAL_HANDLER_REGISTERED.p() {
        RegisterDefaultTrapHandlerClosure { _empty: 0 }.call();
        rt::unreachable();
    }
    rt::local!(action, sigaction);
    *action.__sigaction_handler.sa_sigaction().m() =
        rt::c_callback(Some(handle_signal_plain as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
    // Use SA_ONSTACK so that iff an alternate signal stack was registered via
    // sigaltstack, that one is used for handling the signal instead of the
    // default stack. This can be useful if for example the stack pointer is
    // corrupted or a stack overflow is triggered as that may cause the trap
    // handler to crash if it runs on the default stack. We assume that other
    // parts, e.g. Asan or the v8 sandbox testing infrastructure, will register
    // the alternate stack if necessary.
    action.m().sa_flags = 4 | 0x08000000;
    sigemptyset(action.sa_mask.p().raw());
    // {sigaction} installs a new custom segfault handler. On success, it returns
    // 0. If we get a nonzero value, we report an error to the caller by returning
    // false.
    if rt::sigaction(OOB_SIGNAL, action.raw() as *mut rt::c_void, G_OLD_HANDLER.p().raw() as *mut rt::c_void) != 0 {
        return false;
    }
    *G_IS_DEFAULT_SIGNAL_HANDLER_REGISTERED.p().m() = true;
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterDefaultTrapHandlerClosure {
    pub _empty: u8,
}

impl RegisterDefaultTrapHandlerClosure {
    #[inline]
    pub unsafe fn call(&self) {
        rt::debug_break();
        rt::trap();
    }
}

pub unsafe fn remove_trap_handler() {
    if *G_IS_DEFAULT_SIGNAL_HANDLER_REGISTERED.p() {
        if rt::sigaction(OOB_SIGNAL, G_OLD_HANDLER.p().raw() as *mut rt::c_void, ptr::null_mut::<rt::c_void>()) == 0 {
            *G_IS_DEFAULT_SIGNAL_HANDLER_REGISTERED.p().m() = false;
        }
    }
}
