// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/index.h

use crate::src::compiler::turboshaft::index::{
    OpIndex, V_AnyOrNone, V_BigInt, V_Context, V_FeedbackVector, V_MaybeObject, V_Object, V_Smi,
};
use crate::src::compiler::turboshaft::representations::{
    MaybeRegisterRepresentation, RegisterRepresentation, maybe_register_representation_enum,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v_traits_BytecodeArray {
    pub _empty: u8,
}

impl v_traits_BytecodeArray {
    pub const rep: RegisterRepresentation = RegisterRepresentation {
        base: MaybeRegisterRepresentation { value_: maybe_register_representation_enum::kTagged },
    };
}

// V<> represents an SSA-value that is parameterized with the type of the value.
// Types from the `Object` hierarchy can be provided as well as the abstract
// representation classes (`Word32`, ...) defined above.
// Prefer using V<> instead of a plain OpIndex where possible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_BytecodeArray {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Oddball {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_JSAnyNotNumber {
    pub base: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V_Union_FeedbackVector_Undefined {
    pub base: OpIndex,
}

impl V_BytecodeArray {
    pub const rep: RegisterRepresentation = v_traits_BytecodeArray::rep;
}

pub static V_Smi_rep_: rt::Const<RegisterRepresentation> = rt::Const::new(V_Smi::rep);

impl V_BytecodeArray {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Union_FeedbackVector_Undefined {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new() } }
}

impl V_Object {
    // V<T> is implicitly constructible from V<U> iff
    // `v_traits<T>::implicitly_constructible_from<U>::value`. This is typically
    // the case if T == U or T is a subclass of U. Different types may specify
    // different conversion rules in the corresponding `v_traits` when necessary.
    #[inline]
    pub unsafe fn new_BytecodeArray(index: V_BytecodeArray) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_Union_FeedbackVector_Undefined(index: V_Union_FeedbackVector_Undefined) -> Self {
        Self { base: index.base }
    }
}

impl V_Context {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_FeedbackVector {
    #[inline]
    pub unsafe fn Cast_Union_FeedbackVector_Undefined(index: V_Union_FeedbackVector_Undefined) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Smi {
    #[inline]
    pub unsafe fn Cast_MaybeObject(index: V_MaybeObject) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_BytecodeArray {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_Oddball {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_JSAnyNotNumber {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_MaybeObject {
    #[inline]
    pub unsafe fn Cast(index: OpIndex) -> Self { Self::new_OpIndex(index) }
}

impl V_BigInt {
    // The difference between Cast and CastIfNeeded is that Cast disallows
    // upcasting to avoid redundant Casts, whereas CastIfNeeded doesn't. In the
    // vast majority of cases, Cast should be preferred. However, in a few cases,
    // typically within templated functions, upcasting can be necessary, in which
    // case CastIfNeeded can be used.
    #[inline]
    pub unsafe fn CastIfNeeded_AnyOrNone(index: V_AnyOrNone) -> Self { Self::new_OpIndex(index.base) }
}

impl V_BytecodeArray {
    // V<T> is implicitly constructible from plain OpIndex.
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_Oddball {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}

impl V_JSAnyNotNumber {
    #[inline]
    pub unsafe fn new_OpIndex(index: OpIndex) -> Self { Self { base: index } }
}
