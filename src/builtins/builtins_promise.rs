// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-promise.h

use crate::src::objects::contexts::ContextField;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltins {
    pub _empty: u8,
}

pub type PromiseResolvingFunctionContextSlot = u32;
impl PromiseBuiltins {
    /// The promise which resolve/reject callbacks fulfill, or Undefined
    /// if already resolved.
    pub const PROMISE_IF_NOT_RESOLVED_SLOT: PromiseResolvingFunctionContextSlot =
        ContextField::MIN_CONTEXT_SLOTS as u32;
    /// Whether to trigger a debug event or not. Used in catch
    /// prediction.
    pub const DEBUG_EVENT_SLOT: PromiseResolvingFunctionContextSlot = Self::PROMISE_IF_NOT_RESOLVED_SLOT + 1;
    pub const PROMISE_CONTEXT_LENGTH: PromiseResolvingFunctionContextSlot = Self::DEBUG_EVENT_SLOT + 1;
}

/// TODO(bmeurer): Move this to a proper context map in contexts.h?
/// Similar to the AwaitContext that we introduced for await closures.
pub type PromiseAllResolveElementContextSlots = u32;
impl PromiseBuiltins {
    /// Remaining elements count
    pub const PROMISE_ALL_RESOLVE_ELEMENT_REMAINING_SLOT: PromiseAllResolveElementContextSlots =
        ContextField::MIN_CONTEXT_SLOTS as u32;
    /// Promise capability from Promise.all
    pub const PROMISE_ALL_RESOLVE_ELEMENT_CAPABILITY_SLOT: PromiseAllResolveElementContextSlots =
        Self::PROMISE_ALL_RESOLVE_ELEMENT_REMAINING_SLOT + 1;
    /// Values array from Promise.all
    pub const PROMISE_ALL_RESOLVE_ELEMENT_VALUES_SLOT: PromiseAllResolveElementContextSlots =
        Self::PROMISE_ALL_RESOLVE_ELEMENT_CAPABILITY_SLOT + 1;
    pub const PROMISE_ALL_RESOLVE_ELEMENT_LENGTH: PromiseAllResolveElementContextSlots =
        Self::PROMISE_ALL_RESOLVE_ELEMENT_VALUES_SLOT + 1;
}

pub type PromiseAnyRejectElementContextSlots = u32;
impl PromiseBuiltins {
    /// Remaining elements count
    pub const PROMISE_ANY_REJECT_ELEMENT_REMAINING_SLOT: PromiseAnyRejectElementContextSlots =
        ContextField::MIN_CONTEXT_SLOTS as u32;
    /// Promise capability from Promise.any
    pub const PROMISE_ANY_REJECT_ELEMENT_CAPABILITY_SLOT: PromiseAnyRejectElementContextSlots =
        Self::PROMISE_ANY_REJECT_ELEMENT_REMAINING_SLOT + 1;
    /// errors array from Promise.any
    pub const PROMISE_ANY_REJECT_ELEMENT_ERRORS_SLOT: PromiseAnyRejectElementContextSlots =
        Self::PROMISE_ANY_REJECT_ELEMENT_CAPABILITY_SLOT + 1;
    pub const PROMISE_ANY_REJECT_ELEMENT_LENGTH: PromiseAnyRejectElementContextSlots =
        Self::PROMISE_ANY_REJECT_ELEMENT_ERRORS_SLOT + 1;
}

pub type FunctionContextSlot = u32;
impl PromiseBuiltins {
    pub const CAPABILITY_SLOT: FunctionContextSlot = ContextField::MIN_CONTEXT_SLOTS as u32;
    pub const CAPABILITIES_CONTEXT_LENGTH: FunctionContextSlot = Self::CAPABILITY_SLOT + 1;
}

/// This is used by the Promise.prototype.finally builtin to store
/// onFinally callback and the Promise constructor.
/// TODO(gsathya): For native promises we can create a variant of
/// this without extra space for the constructor to save memory.
pub type PromiseFinallyContextSlot = u32;
impl PromiseBuiltins {
    pub const ON_FINALLY_SLOT: PromiseFinallyContextSlot = ContextField::MIN_CONTEXT_SLOTS as u32;
    pub const CONSTRUCTOR_SLOT: PromiseFinallyContextSlot = Self::ON_FINALLY_SLOT + 1;
    pub const PROMISE_FINALLY_CONTEXT_LENGTH: PromiseFinallyContextSlot = Self::CONSTRUCTOR_SLOT + 1;
}

/// This is used by the ThenFinally and CatchFinally builtins to
/// store the value to return or reason to throw.
pub type PromiseValueThunkOrReasonContextSlot = u32;
impl PromiseBuiltins {
    pub const VALUE_SLOT: PromiseValueThunkOrReasonContextSlot = ContextField::MIN_CONTEXT_SLOTS as u32;
    pub const PROMISE_VALUE_THUNK_OR_REASON_CONTEXT_LENGTH: PromiseValueThunkOrReasonContextSlot = Self::VALUE_SLOT + 1;
}
