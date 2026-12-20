// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/casting.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::handles::handles::{
    DirectHandle_Map, DirectHandle_Object, DirectHandle_PromiseCapability, DirectHandle_SharedFunctionInfo,
    Handle_JSAny, Handle_JSGlobalProxy, Handle_JSReceiver, Handle_Object, Handle_Smi,
    UncheckedCast_JSGlobalProxy_JSReceiver,
};
use crate::src::objects::casting::{
    CastTraitsImpl_Smi, CastTraitsImpl_TrustedByteArray, CastTraits_Smi, UncheckedCast_FixedDoubleArray_Object,
};
use crate::src::objects::objects::CastTraits_TrustedByteArray;
use crate::src::objects::tagged::{
    Tagged_FixedDoubleArray, Tagged_JSAny, Tagged_JSFunction, Tagged_JSGlobalObject, Tagged_JSObject,
    Tagged_JSPrototype, Tagged_Object, Tagged_TrustedByteArray, Tagged_Union_JSReceiver_Undefined,
};
use crate::test_::cctest::copies::src::handles::handles::{
    Handle_JSAnyNotSmi, UncheckedCast_529f, UncheckedCast_JSAnyNotSmi_JSAny, UncheckedCast_Map_Object,
    UncheckedCast_Object_Smi, UncheckedCast_PromiseCapability_Object_DirectHandle_Object,
};

impl CastTraitsImpl_Smi {
    #[inline]
    pub unsafe fn AllowFrom_JSAny(value: Tagged_JSAny) -> bool { CastTraits_Smi::AllowFrom(value.base) }
}

impl CastTraitsImpl_TrustedByteArray {
    #[inline]
    pub unsafe fn AllowFrom_TrustedByteArray(value: Tagged_TrustedByteArray) -> bool {
        CastTraits_TrustedByteArray::AllowFrom_Tagged_HeapObject(value.base)
    }
}

// `Is<T>(value)` checks membership in T, including reference strength.
#[inline]
pub unsafe fn Is_Smi_JSAny(value: Tagged_JSAny) -> bool { CastTraitsImpl_Smi::AllowFrom_JSAny(value) }

#[inline]
pub unsafe fn Is_TrustedByteArray_a116(value: Tagged_TrustedByteArray) -> bool {
    CastTraitsImpl_TrustedByteArray::AllowFrom_TrustedByteArray(value)
}

// `UncheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
// without checking the type of value.
#[inline]
pub unsafe fn UncheckedCast_JSFunction_JSAny(value: Tagged_JSAny) -> Tagged_JSFunction {
    Tagged_JSFunction::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSGlobalObject_JSPrototype(value: Tagged_JSPrototype) -> Tagged_JSGlobalObject {
    Tagged_JSGlobalObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSObject_355c(value: Tagged_Union_JSReceiver_Undefined) -> Tagged_JSObject {
    Tagged_JSObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedByteArray_5fa2(value: Tagged_TrustedByteArray) -> Tagged_TrustedByteArray {
    Tagged_TrustedByteArray::new_usize(value.base.base.ptr())
}

// Check if a value holder is null -- used for Cast DCHECKs, so that null
// handles pass the check.
#[inline]
pub unsafe fn NullOrIs_TrustedByteArray_98cc(value: Tagged_TrustedByteArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_TrustedByteArray_a116(value)
}

// `CheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
// with a always-on dynamic type check ensuring that `value` is a tagged object
// of type `T`. Null-valued holders are allowed.
#[inline]
pub unsafe fn CheckedCast_TrustedByteArray_ed92(
    value: Tagged_TrustedByteArray,
    loc: SourceLocation,
) -> Tagged_TrustedByteArray {
    rt::check!(NullOrIs_TrustedByteArray_98cc(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_TrustedByteArray_5fa2(value)
}

// `Cast<T>(value)` casts `value` to a tagged object of type `T`, with a debug
// check that `value` is a tagged object of type `T`. Null-valued holders are
// allowed. Down-casts to trusted objects are not allowed to prevent mistakes.
#[inline]
pub unsafe fn Cast_FixedDoubleArray_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> Tagged_FixedDoubleArray {
    UncheckedCast_FixedDoubleArray_Object(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_JSAny_Tagged(value: Tagged_JSAny, loc: SourceLocation) -> Tagged_JSFunction {
    UncheckedCast_JSFunction_JSAny(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalObject_996b(value: Tagged_JSPrototype, loc: SourceLocation) -> Tagged_JSGlobalObject {
    UncheckedCast_JSGlobalObject_JSPrototype(value)
}

#[inline]
pub unsafe fn Cast_JSGlobalProxy_JSReceiver_Handle(
    value: Handle_JSReceiver,
    loc: SourceLocation,
) -> Handle_JSGlobalProxy {
    UncheckedCast_JSGlobalProxy_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSObject_5e9d(value: Tagged_Union_JSReceiver_Undefined, loc: SourceLocation) -> Tagged_JSObject {
    UncheckedCast_JSObject_355c(value)
}

#[inline]
pub unsafe fn Cast_Map_Object_DirectHandle(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_Map {
    UncheckedCast_Map_Object(value)
}

#[inline]
pub unsafe fn Cast_Object_Smi_Handle(value: Handle_Smi, loc: SourceLocation) -> Handle_Object {
    UncheckedCast_Object_Smi(value)
}

#[inline]
pub unsafe fn Cast_5edc(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_PromiseCapability {
    UncheckedCast_PromiseCapability_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_6c22(
    value: DirectHandle_SharedFunctionInfo,
    loc: SourceLocation,
) -> DirectHandle_SharedFunctionInfo {
    UncheckedCast_529f(value)
}

#[inline]
pub unsafe fn Cast_JSAnyNotSmi_JSAny_Handle(value: Handle_JSAny, loc: SourceLocation) -> Handle_JSAnyNotSmi {
    UncheckedCast_JSAnyNotSmi_JSAny(value)
}
