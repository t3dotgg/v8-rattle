// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/interrupts-scope.cc, src/execution/interrupts-scope.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::{InterruptFlag, StackGuard};

/// Scope intercepts only interrupt which is part of its interrupt_mask and does
/// not affect other interrupts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptsScope {
    pub stack_guard: *mut StackGuard,
    pub prev: *mut InterruptsScope,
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
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, intercept_mask: u32, mode: InterruptsScopeMode) {
        (*this).stack_guard = std::ptr::null_mut::<StackGuard>();
        (*this).intercept_mask = intercept_mask;
        (*this).intercepted_flags = 0;
        (*this).mode = mode;
        if !matches!((*this).mode, InterruptsScopeMode::Noop) {
            (*this).stack_guard = Isolate::stack_guard(isolate);
            StackGuard::push_interrupts_scope((*this).stack_guard, this);
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !matches!((*this).mode, InterruptsScopeMode::Noop) {
            StackGuard::pop_interrupts_scope((*this).stack_guard);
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

impl PostponeInterruptsScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterruptsScope::destroy(this as *mut InterruptsScope); }
}

impl Destroy<(), (), (), 0, 0, 0> for PostponeInterruptsScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PostponeInterruptsScope::destroy(this) }
}

impl PostponeInterruptsScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, intercept_mask: u32) {
        InterruptsScope::construct(
            this as *mut InterruptsScope,
            isolate,
            intercept_mask,
            InterruptsScopeMode::PostponeInterrupts,
        );
    }
}

impl rt::Destroy for PostponeInterruptsScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PostponeInterruptsScope) { PostponeInterruptsScope::destroy(this) }
}

/// Support for overriding PostponeInterruptsScope. Interrupt is not ignored if
/// innermost scope is SafeForInterruptsScope ignoring any outer
/// PostponeInterruptsScopes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafeForInterruptsScope {
    pub base: InterruptsScope,
}

impl SafeForInterruptsScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterruptsScope::destroy(this as *mut InterruptsScope); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, intercept_mask: u32) {
        InterruptsScope::construct(
            this as *mut InterruptsScope,
            isolate,
            intercept_mask,
            InterruptsScopeMode::RunInterrupts,
        );
    }
}

impl rt::Destroy for SafeForInterruptsScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SafeForInterruptsScope) { SafeForInterruptsScope::destroy(this) }
}

impl InterruptsScope {
    /// Find the scope that intercepts this interrupt.
    /// It may be outermost PostponeInterruptsScope or innermost
    /// SafeForInterruptsScope if any.
    /// Return whether the interrupt has been intercepted.
    pub unsafe fn intercept(this: *mut Self, flag: InterruptFlag) -> bool {
        let mut last_postpone_scope: *mut Self = std::ptr::null_mut::<Self>();
        let mut current = this;
        'outer: while !current.is_null() {
            'next: {
                // We only consider scopes related to passed flag.
                if ((*current).intercept_mask & flag) == 0 {
                    break 'next;
                }
                if matches!((*current).mode, InterruptsScopeMode::RunInterrupts) {
                    // If innermost scope is RunInterrupts scope, prevent interrupt from
                    // being intercepted.
                    break 'outer;
                } else {
                    last_postpone_scope = current;
                }
            }
            current = (*current).prev;
        }
        // If there is no postpone scope for passed flag then we should not intercept.
        if last_postpone_scope.is_null() {
            return false;
        }
        (*last_postpone_scope).intercepted_flags |= flag;
        true
    }
}
