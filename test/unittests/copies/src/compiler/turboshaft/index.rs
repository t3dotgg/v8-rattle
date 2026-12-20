// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/index.h

use crate::src::compiler::turboshaft::index::{
    ConstOrV_Smi_Tagged_Smi, OpIndex, OptionalOpIndex, OptionalV_EagerFrameState, V_BigInt, V_ConsString,
    V_EagerFrameState, V_HeapObject, V_Number, V_Object, V_Smi, V_Undefined, V_WasmStruct, V_bf85,
};
use crate::src::copies::lib::__optional::optional::optional_Tagged_Smi;
use crate::src::objects::tagged::Tagged_Smi;

impl V_Object {
    // V<T> is implicitly constructible from V<U> iff
    // `v_traits<T>::implicitly_constructible_from<U>::value`. This is typically
    // the case if T == U or T is a subclass of U. Different types may specify
    // different conversion rules in the corresponding `v_traits` when necessary.
    #[inline]
    pub unsafe fn new_ConsString(index: V_ConsString) -> Self { Self { base: index.base } }

    #[inline]
    pub unsafe fn new_WasmStruct(index: V_WasmStruct) -> Self { Self { base: index.base } }
}

impl V_bf85 {
    #[inline]
    pub unsafe fn new_WasmStruct(index: V_WasmStruct) -> Self { Self { base: index.base } }
}

impl V_Undefined {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_OpIndex(OpIndex::Invalid()) }
}

impl V_BigInt {
    #[inline]
    pub unsafe fn Cast_HeapObject(index: V_HeapObject) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Smi {
    #[inline]
    pub unsafe fn Cast_HeapObject(index: V_HeapObject) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Undefined {
    #[inline]
    pub unsafe fn Cast_HeapObject(index: V_HeapObject) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_Number {
    #[inline]
    pub unsafe fn Cast_HeapObject(index: V_HeapObject) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

impl V_bf85 {
    #[inline]
    pub unsafe fn Cast_Object(index: V_Object) -> Self {
        // Eager frame states cannot be used for LazyDeopt and vice-versa.
        Self::new_OpIndex(index.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalV_Object {
    pub base: OptionalOpIndex,
}

impl OptionalV_Object {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OptionalOpIndex::new() } }

    #[inline]
    pub unsafe fn new_BigInt(index: V_BigInt) -> Self { Self { base: OptionalOpIndex::new_OpIndex(index.base) } }

    #[inline]
    pub unsafe fn new_Smi(index: V_Smi) -> Self { Self { base: OptionalOpIndex::new_OpIndex(index.base) } }

    #[inline]
    pub unsafe fn new_Undefined(index: V_Undefined) -> Self { Self { base: OptionalOpIndex::new_OpIndex(index.base) } }

    #[inline]
    pub unsafe fn value(self) -> V_Object { V_Object::Cast(self.base.value()) }
}

impl OptionalV_EagerFrameState {
    #[inline]
    pub unsafe fn value_or_invalid(self) -> V_EagerFrameState { V_EagerFrameState::Cast(self.base.value_or_invalid()) }
}

impl ConstOrV_Smi_Tagged_Smi {
    #[inline]
    pub unsafe fn new(value: Tagged_Smi) -> Self {
        Self { constant_value_: optional_Tagged_Smi::new_Tagged_Smi_ref_0(value), value_: V_Smi::new() }
    }
}
