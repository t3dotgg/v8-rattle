// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/casting.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::__optional::optional::optional_DisallowSandboxAccess;
use crate::src::handles::handles::{
    DirectHandle_Object, DirectHandle_WasmExportedFunction, Handle_HeapObject, Handle_JSAny, Handle_JSObject,
    Handle_JSReceiver, Handle_JSWeakMap, Handle_Null, Handle_Object, Handle_String_, Handle_WasmExportedFunction,
    Handle_WasmGlobalObject, Handle_WasmInstanceObject, Handle_WasmMemoryObject, Handle_WasmModuleObject,
    Handle_WasmNull, Handle_WasmTableObject, UncheckedCast_JSReceiver_JSObject, UncheckedCast_JSReceiver_JSReceiver,
    UncheckedCast_String__Object, UncheckedCast_WasmGlobalObject_Object, UncheckedCast_WasmMemoryObject_JSReceiver,
    UncheckedCast_WasmMemoryObject_Object, UncheckedCast_WasmModuleObject_JSReceiver,
    UncheckedCast_WasmTableObject_Object,
};
use crate::src::objects::casting::{Is_d866, UncheckedCast_7970};
use crate::src::objects::objects::CastTraits_WasmCapiFunctionData;
use crate::src::objects::tagged::{
    Tagged_CppGCManagedBase, Tagged_JSFunction, Tagged_JSReceiver, Tagged_Null, Tagged_Object,
    Tagged_Union_JSReceiver_Undefined, Tagged_Union_Smi_TrustedObject, Tagged_WasmCapiFunction,
    Tagged_WasmCapiFunctionData, Tagged_WasmExportedFunctionData, Tagged_WasmExternalFunction, Tagged_WasmNull,
};
use crate::test_::common::copies::src::handles::handles::{
    DirectHandle_WasmExternalFunction, Is_String__Object, UncheckedCast_HeapObject_Null,
    UncheckedCast_HeapObject_WasmNull, UncheckedCast_JSWeakMap_Object, UncheckedCast_WasmExportedFunction_JSAny,
    UncheckedCast_WasmExportedFunction_Object_DirectHandle_Object,
    UncheckedCast_WasmExternalFunction_Object_DirectHandle_Object, UncheckedCast_WasmGlobalObject_JSReceiver,
    UncheckedCast_WasmInstanceObject_JSReceiver, UncheckedCast_WasmTableObject_JSReceiver,
};
use crate::test_::common::copies::src::objects::tagged::{
    Tagged_CppGCManaged_FuncData, Tagged_CppGCManaged_ManagedData, Tagged_ReadOnly_ContextCell,
    Tagged_ReadOnly_FeedbackCell, Tagged_ReadOnly_FeedbackMetadata, Tagged_ReadOnly_OrderedNameDictionary,
    Tagged_ReadOnly_PromiseHole, Tagged_ReadOnly_PropertyCellHole, Tagged_ReadOnly_StaleRegister,
    Tagged_ReadOnly_UninitializedHole, Tagged_ad52, Tagged_ba1b, Tagged_eaed,
};

// CastTraitsImpl<T>::AllowFrom accepts any tagged source and checks membership
// in T, including reference strength. This is what Is<T> and the Cast family
// call. Do not specialize for object types; the primary template forwards to
// CastTraits<T>. Only structural targets (Weak, Union, ClearedWeakValue)
// specialize it.
//
// The static source type is kept as narrow as possible: Tagged<Union<...>> of
// heap objects only derives from Tagged<HeapObject>, so overload resolution
// picks the HeapObject overload of CastTraits<T>::AllowFrom and skips the Smi
// check.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_WasmCapiFunctionData {
    pub _empty: u8,
}

impl CastTraitsImpl_WasmCapiFunctionData {
    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_TrustedObject(value: Tagged_Union_Smi_TrustedObject) -> bool {
        CastTraits_WasmCapiFunctionData::AllowFrom(value.base)
    }
}

// `Is<T>(value)` checks membership in T, including reference strength.
#[inline]
pub unsafe fn Is_f561(value: Tagged_Union_Smi_TrustedObject) -> bool {
    CastTraitsImpl_WasmCapiFunctionData::AllowFrom_Union_Smi_TrustedObject(value)
}

// `UncheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
// without checking the type of value.
#[inline]
pub unsafe fn UncheckedCast_15b0(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_FuncData {
    Tagged_CppGCManaged_FuncData::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CppGCManaged_FuncData_Object(value: Tagged_Object) -> Tagged_CppGCManaged_FuncData {
    Tagged_CppGCManaged_FuncData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_831a(value: Tagged_CppGCManagedBase) -> Tagged_CppGCManaged_ManagedData {
    Tagged_CppGCManaged_ManagedData::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_CppGCManaged_ManagedData_Object(value: Tagged_Object) -> Tagged_CppGCManaged_ManagedData {
    Tagged_CppGCManaged_ManagedData::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_JSFunction_d23d(value: Tagged_Union_JSReceiver_Undefined) -> Tagged_JSFunction {
    Tagged_JSFunction::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Object_Null(value: Tagged_Null) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Object_WasmNull(value: Tagged_WasmNull) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_7de3(value: Tagged_Object) -> Tagged_eaed { Tagged_eaed::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_90ad(value: Tagged_Object) -> Tagged_ad52 { Tagged_ad52::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_ContextCell_Object(value: Tagged_Object) -> Tagged_ReadOnly_ContextCell {
    Tagged_ReadOnly_ContextCell::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_FeedbackCell_Object(value: Tagged_Object) -> Tagged_ReadOnly_FeedbackCell {
    Tagged_ReadOnly_FeedbackCell::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_FeedbackMetadata_Object(value: Tagged_Object) -> Tagged_ReadOnly_FeedbackMetadata {
    Tagged_ReadOnly_FeedbackMetadata::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_2e1a(value: Tagged_Object) -> Tagged_ba1b { Tagged_ba1b::new(value.base.ptr()) }

#[inline]
pub unsafe fn UncheckedCast_0a86(value: Tagged_Object) -> Tagged_ReadOnly_OrderedNameDictionary {
    Tagged_ReadOnly_OrderedNameDictionary::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_PromiseHole_Object(value: Tagged_Object) -> Tagged_ReadOnly_PromiseHole {
    Tagged_ReadOnly_PromiseHole::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_PropertyCellHole_Object(value: Tagged_Object) -> Tagged_ReadOnly_PropertyCellHole {
    Tagged_ReadOnly_PropertyCellHole::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ReadOnly_StaleRegister_Object(value: Tagged_Object) -> Tagged_ReadOnly_StaleRegister {
    Tagged_ReadOnly_StaleRegister::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_90d0(value: Tagged_Object) -> Tagged_ReadOnly_UninitializedHole {
    Tagged_ReadOnly_UninitializedHole::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmCapiFunction_JSFunction(value: Tagged_JSFunction) -> Tagged_WasmCapiFunction {
    Tagged_WasmCapiFunction::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_a6a8(value: Tagged_Union_Smi_TrustedObject) -> Tagged_WasmCapiFunctionData {
    Tagged_WasmCapiFunctionData::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_WasmExternalFunction_JSReceiver(value: Tagged_JSReceiver) -> Tagged_WasmExternalFunction {
    Tagged_WasmExternalFunction::new(value.base.base.ptr())
}

// `TryCast<T>(value, &out)` casts `value` to a tagged object of type `T` and
// writes the value to `out`, returning true if the cast succeeded and false if
// it failed.
#[inline]
pub unsafe fn TryCast_String__Object_Handle(value: Handle_Object, out: *mut Handle_String_) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_String__Object(value) {
        return false;
    }
    *out = UncheckedCast_String__Object(value);
    true
}

#[inline]
pub unsafe fn TryCast_a155(value: Tagged_Union_Smi_TrustedObject, out: *mut Tagged_WasmCapiFunctionData) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_f561(value) {
        return false;
    }
    *out = UncheckedCast_a6a8(value);
    true
}

// Check if a value holder is null -- used for Cast DCHECKs, so that null
// handles pass the check.
#[inline]
pub unsafe fn NullOrIs_97d5(value: Tagged_Union_Smi_TrustedObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_d866(value)
}

// `SbxCast<T>(value)` casts `value` to a tagged object of trusted type `T`,
// with a sandbox-only dynamic type check ensuring that `value` is a tagged
// object of type `T`. This is required for security when the object was
// obtained from an untrusted source AND the TPT tag is shared among multiple
// types (1:N mapping). Null-valued holders are allowed.
#[inline]
pub unsafe fn SbxCast_0230(
    value: Tagged_Union_Smi_TrustedObject,
    loc: SourceLocation,
) -> Tagged_WasmExportedFunctionData {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(NullOrIs_97d5(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_7970(value)
}

// `Cast<T>(value)` casts `value` to a tagged object of type `T`, with a debug
// check that `value` is a tagged object of type `T`. Null-valued holders are
// allowed. Down-casts to trusted objects are not allowed to prevent mistakes.
#[inline]
pub unsafe fn Cast_7fed(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_CppGCManaged_FuncData {
    UncheckedCast_15b0(value)
}

#[inline]
pub unsafe fn Cast_b14c(value: Tagged_Object, loc: SourceLocation) -> Tagged_CppGCManaged_FuncData {
    UncheckedCast_CppGCManaged_FuncData_Object(value)
}

#[inline]
pub unsafe fn Cast_ac25(value: Tagged_CppGCManagedBase, loc: SourceLocation) -> Tagged_CppGCManaged_ManagedData {
    UncheckedCast_831a(value)
}

#[inline]
pub unsafe fn Cast_0b2e(value: Tagged_Object, loc: SourceLocation) -> Tagged_CppGCManaged_ManagedData {
    UncheckedCast_CppGCManaged_ManagedData_Object(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_Null_Handle(value: Handle_Null, loc: SourceLocation) -> Handle_HeapObject {
    UncheckedCast_HeapObject_Null(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_WasmNull_Handle(value: Handle_WasmNull, loc: SourceLocation) -> Handle_HeapObject {
    UncheckedCast_HeapObject_WasmNull(value)
}

#[inline]
pub unsafe fn Cast_JSFunction_61d8(value: Tagged_Union_JSReceiver_Undefined, loc: SourceLocation) -> Tagged_JSFunction {
    UncheckedCast_JSFunction_d23d(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_JSObject_Handle(value: Handle_JSObject, loc: SourceLocation) -> Handle_JSReceiver {
    UncheckedCast_JSReceiver_JSObject(value)
}

#[inline]
pub unsafe fn Cast_JSReceiver_JSReceiver_Handle(value: Handle_JSReceiver, loc: SourceLocation) -> Handle_JSReceiver {
    UncheckedCast_JSReceiver_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_JSWeakMap_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_JSWeakMap {
    UncheckedCast_JSWeakMap_Object(value)
}

#[inline]
pub unsafe fn Cast_Object_Null_Tagged(value: Tagged_Null, loc: SourceLocation) -> Tagged_Object {
    UncheckedCast_Object_Null(value)
}

#[inline]
pub unsafe fn Cast_Object_WasmNull_Tagged(value: Tagged_WasmNull, loc: SourceLocation) -> Tagged_Object {
    UncheckedCast_Object_WasmNull(value)
}

#[inline]
pub unsafe fn Cast_WasmCapiFunction_85a2(value: Tagged_JSFunction, loc: SourceLocation) -> Tagged_WasmCapiFunction {
    UncheckedCast_WasmCapiFunction_JSFunction(value)
}

#[inline]
pub unsafe fn Cast_976b(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_WasmExportedFunction {
    UncheckedCast_WasmExportedFunction_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_c53b(value: Handle_JSAny, loc: SourceLocation) -> Handle_WasmExportedFunction {
    UncheckedCast_WasmExportedFunction_JSAny(value)
}

#[inline]
pub unsafe fn Cast_0faa(value: Tagged_JSReceiver, loc: SourceLocation) -> Tagged_WasmExternalFunction {
    UncheckedCast_WasmExternalFunction_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_fc3d(value: DirectHandle_Object, loc: SourceLocation) -> DirectHandle_WasmExternalFunction {
    UncheckedCast_WasmExternalFunction_Object_DirectHandle_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmGlobalObject_da10(value: Handle_JSReceiver, loc: SourceLocation) -> Handle_WasmGlobalObject {
    UncheckedCast_WasmGlobalObject_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_WasmGlobalObject_Object_Handle(
    value: Handle_Object,
    loc: SourceLocation,
) -> Handle_WasmGlobalObject {
    UncheckedCast_WasmGlobalObject_Object(value)
}

#[inline]
pub unsafe fn Cast_6816(value: Handle_JSReceiver, loc: SourceLocation) -> Handle_WasmInstanceObject {
    UncheckedCast_WasmInstanceObject_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_WasmMemoryObject_a62f(value: Handle_JSReceiver, loc: SourceLocation) -> Handle_WasmMemoryObject {
    UncheckedCast_WasmMemoryObject_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_WasmMemoryObject_Object_Handle(
    value: Handle_Object,
    loc: SourceLocation,
) -> Handle_WasmMemoryObject {
    UncheckedCast_WasmMemoryObject_Object(value)
}

#[inline]
pub unsafe fn Cast_WasmModuleObject_c917(value: Handle_JSReceiver, loc: SourceLocation) -> Handle_WasmModuleObject {
    UncheckedCast_WasmModuleObject_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_WasmTableObject_d73a(value: Handle_JSReceiver, loc: SourceLocation) -> Handle_WasmTableObject {
    UncheckedCast_WasmTableObject_JSReceiver(value)
}

#[inline]
pub unsafe fn Cast_WasmTableObject_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_WasmTableObject {
    UncheckedCast_WasmTableObject_Object(value)
}
