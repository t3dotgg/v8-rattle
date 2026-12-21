// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/interrupts-scope.cc, src/execution/interrupts-scope.h

use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::{InterruptFlag, StackGuard};
use rt::{Place as _, Ptr, Text as _};

/// Scope intercepts only interrupt which is part of its interrupt_mask and does
/// not affect other interrupts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptsScope {
    pub stack_guard: Ptr<StackGuard>,
    pub prev: Ptr<InterruptsScope>,
    pub intercept_mask: u32,
    pub intercepted_flags: u32,
    pub mode: InterruptsScopeMode,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InterruptsScopeMode {
    PostponeInterrupts,
    RunInterrupts,
    Noop,
}

impl InterruptsScope {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, intercept_mask: u32, mode: InterruptsScopeMode) {
        self.m().stack_guard = Ptr::null();
        self.m().intercept_mask = intercept_mask;
        self.m().intercepted_flags = 0;
        self.m().mode = mode;
        if !matches!(self.mode, InterruptsScopeMode::Noop) {
            self.m().stack_guard = isolate.stack_guard();
            self.stack_guard.push_interrupts_scope(self.p());
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !matches!(self.mode, InterruptsScopeMode::Noop) {
            self.stack_guard.pop_interrupts_scope();
        }
    }
}

/// Support for temporarily postponing interrupts. When the outermost
/// postpone scope is left the interrupts will be re-enabled and any
/// interrupts that occurred while in the scope will be taken into
/// account.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostponeInterruptsScope {
    pub base: InterruptsScope,
}

rt::derives!(PostponeInterruptsScope, base: InterruptsScope);

impl PostponeInterruptsScope {
    #[inline]
    pub unsafe fn destroy(&self) { InterruptsScope::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, intercept_mask: u32) {
        InterruptsScope::construct(self, isolate, intercept_mask, InterruptsScopeMode::PostponeInterrupts);
    }
}

impl rt::Destroy for PostponeInterruptsScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PostponeInterruptsScope) { PostponeInterruptsScope::destroy(&*this) }
}

/// Support for overriding PostponeInterruptsScope. Interrupt is not ignored if
/// innermost scope is SafeForInterruptsScope ignoring any outer
/// PostponeInterruptsScopes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafeForInterruptsScope {
    pub base: InterruptsScope,
}

rt::derives!(SafeForInterruptsScope, base: InterruptsScope);

impl SafeForInterruptsScope {
    #[inline]
    pub unsafe fn destroy(&self) { InterruptsScope::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, intercept_mask: u32) {
        InterruptsScope::construct(self, isolate, intercept_mask, InterruptsScopeMode::RunInterrupts);
    }
}

impl rt::Destroy for SafeForInterruptsScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SafeForInterruptsScope) { SafeForInterruptsScope::destroy(&*this) }
}

impl InterruptsScope {
    /// Find the scope that intercepts this interrupt.
    /// It may be outermost PostponeInterruptsScope or innermost
    /// SafeForInterruptsScope if any.
    /// Return whether the interrupt has been intercepted.
    pub unsafe fn intercept(&self, flag: InterruptFlag) -> bool {
        let mut last_postpone_scope: Ptr<Self> = Ptr::null();
        let mut current = self.p();
        'outer: while !current.is_null() {
            'next: {
                // We only consider scopes related to passed flag.
                if (current.intercept_mask & flag) == 0 {
                    break 'next;
                }
                if matches!(current.mode, InterruptsScopeMode::RunInterrupts) {
                    // If innermost scope is RunInterrupts scope, prevent interrupt from
                    // being intercepted.
                    break 'outer;
                } else {
                    rt::dcheck!(matches!(current.mode, InterruptsScopeMode::PostponeInterrupts));
                    last_postpone_scope = current;
                }
            }
            current = current.prev;
        }
        // If there is no postpone scope for passed flag then we should not intercept.
        if last_postpone_scope.is_null() {
            return false;
        }
        last_postpone_scope.m().intercepted_flags |= flag;
        true
    }
}
