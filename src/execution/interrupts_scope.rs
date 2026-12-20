// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/interrupts-scope.cc, src/execution/interrupts-scope.h

use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::{StackGuard, StackGuard_InterruptFlag};

impl InterruptsScope {
    /// Find the scope that intercepts this interrupt.
    /// It may be outermost PostponeInterruptsScope or innermost
    /// SafeForInterruptsScope if any.
    /// Return whether the interrupt has been intercepted.
    pub unsafe fn Intercept(this: *mut Self, flag: StackGuard_InterruptFlag) -> bool {
        let mut last_postpone_scope: *mut Self = std::ptr::null_mut::<Self>();
        let mut current = this;
        'outer: while !current.is_null() {
            'next: {
                // We only consider scopes related to passed flag.
                if ((*current).intercept_mask_ & flag) == 0 {
                    break 'next;
                }
                if (*current).mode_ == Self::kRunInterrupts {
                    // If innermost scope is kRunInterrupts scope, prevent interrupt from
                    // being intercepted.
                    break 'outer;
                } else {
                    last_postpone_scope = current;
                }
            }
            current = (*current).prev_;
        }
        // If there is no postpone scope for passed flag then we should not intercept.
        if last_postpone_scope.is_null() {
            return false;
        }
        (*last_postpone_scope).intercepted_flags_ |= flag;
        true
    }
}

/// Scope intercepts only interrupt which is part of its interrupt_mask and does
/// not affect other interrupts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterruptsScope {
    pub stack_guard_: *mut StackGuard,
    pub prev_: *mut InterruptsScope,
    pub intercept_mask_: u32,
    pub intercepted_flags_: u32,
    pub mode_: InterruptsScope_Mode,
}

pub type InterruptsScope_Mode = u8;
impl InterruptsScope {
    pub const kPostponeInterrupts: InterruptsScope_Mode = 0;
    pub const kRunInterrupts: InterruptsScope_Mode = 1;
    pub const kNoop: InterruptsScope_Mode = 2;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, intercept_mask: u32, mode: InterruptsScope_Mode) {
        (*this).stack_guard_ = std::ptr::null_mut::<StackGuard>();
        (*this).intercept_mask_ = intercept_mask;
        (*this).intercepted_flags_ = 0;
        (*this).mode_ = mode;
        if (*this).mode_ != Self::kNoop {
            (*this).stack_guard_ = Isolate::stack_guard(isolate);
            StackGuard::PushInterruptsScope((*this).stack_guard_, this);
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).mode_ != Self::kNoop {
            StackGuard::PopInterruptsScope((*this).stack_guard_);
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

impl rt::Destroy for PostponeInterruptsScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PostponeInterruptsScope) { PostponeInterruptsScope::dtor(this) }
}

impl PostponeInterruptsScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterruptsScope::dtor(this as *mut InterruptsScope); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, intercept_mask: u32) {
        InterruptsScope::ctor(
            this as *mut InterruptsScope,
            isolate,
            intercept_mask,
            InterruptsScope::kPostponeInterrupts,
        );
    }
}

/// Support for overriding PostponeInterruptsScope. Interrupt is not ignored if
/// innermost scope is SafeForInterruptsScope ignoring any outer
/// PostponeInterruptsScopes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafeForInterruptsScope {
    pub base: InterruptsScope,
}

impl rt::Destroy for SafeForInterruptsScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SafeForInterruptsScope) { SafeForInterruptsScope::dtor(this) }
}

impl SafeForInterruptsScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterruptsScope::dtor(this as *mut InterruptsScope); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, intercept_mask: u32) {
        InterruptsScope::ctor(this as *mut InterruptsScope, isolate, intercept_mask, InterruptsScope::kRunInterrupts);
    }
}
