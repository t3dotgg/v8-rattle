// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-promise.h

use crate::src::objects::contexts::Context;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltins {
    pub _empty: u8,
}

pub type PromiseBuiltins_PromiseResolvingFunctionContextSlot = u32;
impl PromiseBuiltins {
    /// The promise which resolve/reject callbacks fulfill, or Undefined
    /// if already resolved.
    pub const kPromiseIfNotResolvedSlot: PromiseBuiltins_PromiseResolvingFunctionContextSlot =
        Context::MIN_CONTEXT_SLOTS;
    /// Whether to trigger a debug event or not. Used in catch
    /// prediction.
    pub const kDebugEventSlot: PromiseBuiltins_PromiseResolvingFunctionContextSlot =
        Self::kPromiseIfNotResolvedSlot + 1;
    pub const kPromiseContextLength: PromiseBuiltins_PromiseResolvingFunctionContextSlot = Self::kDebugEventSlot + 1;
}

/// TODO(bmeurer): Move this to a proper context map in contexts.h?
/// Similar to the AwaitContext that we introduced for await closures.
pub type PromiseBuiltins_PromiseAllResolveElementContextSlots = u32;
impl PromiseBuiltins {
    /// Remaining elements count
    pub const kPromiseAllResolveElementRemainingSlot: PromiseBuiltins_PromiseAllResolveElementContextSlots =
        Context::MIN_CONTEXT_SLOTS;
    /// Promise capability from Promise.all
    pub const kPromiseAllResolveElementCapabilitySlot: PromiseBuiltins_PromiseAllResolveElementContextSlots =
        Self::kPromiseAllResolveElementRemainingSlot + 1;
    /// Values array from Promise.all
    pub const kPromiseAllResolveElementValuesSlot: PromiseBuiltins_PromiseAllResolveElementContextSlots =
        Self::kPromiseAllResolveElementCapabilitySlot + 1;
    pub const kPromiseAllResolveElementLength: PromiseBuiltins_PromiseAllResolveElementContextSlots =
        Self::kPromiseAllResolveElementValuesSlot + 1;
}

pub type PromiseBuiltins_PromiseAnyRejectElementContextSlots = u32;
impl PromiseBuiltins {
    /// Remaining elements count
    pub const kPromiseAnyRejectElementRemainingSlot: PromiseBuiltins_PromiseAnyRejectElementContextSlots =
        Context::MIN_CONTEXT_SLOTS;
    /// Promise capability from Promise.any
    pub const kPromiseAnyRejectElementCapabilitySlot: PromiseBuiltins_PromiseAnyRejectElementContextSlots =
        Self::kPromiseAnyRejectElementRemainingSlot + 1;
    /// errors array from Promise.any
    pub const kPromiseAnyRejectElementErrorsSlot: PromiseBuiltins_PromiseAnyRejectElementContextSlots =
        Self::kPromiseAnyRejectElementCapabilitySlot + 1;
    pub const kPromiseAnyRejectElementLength: PromiseBuiltins_PromiseAnyRejectElementContextSlots =
        Self::kPromiseAnyRejectElementErrorsSlot + 1;
}

pub type PromiseBuiltins_FunctionContextSlot = u32;
impl PromiseBuiltins {
    pub const kCapabilitySlot: PromiseBuiltins_FunctionContextSlot = Context::MIN_CONTEXT_SLOTS;
    pub const kCapabilitiesContextLength: PromiseBuiltins_FunctionContextSlot = Self::kCapabilitySlot + 1;
}

/// This is used by the Promise.prototype.finally builtin to store
/// onFinally callback and the Promise constructor.
/// TODO(gsathya): For native promises we can create a variant of
/// this without extra space for the constructor to save memory.
pub type PromiseBuiltins_PromiseFinallyContextSlot = u32;
impl PromiseBuiltins {
    pub const kOnFinallySlot: PromiseBuiltins_PromiseFinallyContextSlot = Context::MIN_CONTEXT_SLOTS;
    pub const kConstructorSlot: PromiseBuiltins_PromiseFinallyContextSlot = Self::kOnFinallySlot + 1;
    pub const kPromiseFinallyContextLength: PromiseBuiltins_PromiseFinallyContextSlot = Self::kConstructorSlot + 1;
}

/// This is used by the ThenFinally and CatchFinally builtins to
/// store the value to return or reason to throw.
pub type PromiseBuiltins_PromiseValueThunkOrReasonContextSlot = u32;
impl PromiseBuiltins {
    pub const kValueSlot: PromiseBuiltins_PromiseValueThunkOrReasonContextSlot = Context::MIN_CONTEXT_SLOTS;
    pub const kPromiseValueThunkOrReasonContextLength: PromiseBuiltins_PromiseValueThunkOrReasonContextSlot =
        Self::kValueSlot + 1;
}
