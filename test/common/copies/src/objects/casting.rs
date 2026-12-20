// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/casting.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::handles::handles::{Handle, UncheckedCast};
use crate::src::objects::casting::{Is_d866, internal_CastTraitsImpl_c3f95, internal_UncheckedCast_T_244_43efd};
use crate::src::objects::objects::{CastTraits_WasmCapiFunctionData, Object};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Union_Smi_TrustedObject, internal_Tagged_c3d49};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::wasm::wasm_objects::{WasmCapiFunctionData, WasmExportedFunctionData};
use crate::test_::common::copies::src::handles::handles::Is_String__Object;

impl internal_CastTraitsImpl_c3f95<WasmCapiFunctionData> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_TrustedObject_Tagged_Union_Smi_TrustedObject_166_3416e(
        value: Tagged_Union_Smi_TrustedObject,
    ) -> bool {
        CastTraits_WasmCapiFunctionData::AllowFrom(value.base)
    }
}

/// `Is<T>(value)` checks membership in T, including reference strength.
#[inline]
pub unsafe fn Is_f561(value: Tagged_Union_Smi_TrustedObject) -> bool {
    internal_CastTraitsImpl_c3f95::<WasmCapiFunctionData>::internal_AllowFrom_Union_Smi_TrustedObject_Tagged_Union_Smi_TrustedObject_166_3416e(value)
}

/// `TryCast<T>(value, &out)` casts `value` to a tagged object of type `T` and
/// writes the value to `out`, returning true if the cast succeeded and false if
/// it failed.
#[inline]
pub unsafe fn TryCast_String__Object_Handle(value: Handle<Object>, out: *mut Handle<String_>) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_String__Object(value) {
        return false;
    }
    *out = UncheckedCast::<Object, String_>(value);
    true
}

#[inline]
pub unsafe fn TryCast_a155(
    value: Tagged_Union_Smi_TrustedObject,
    out: *mut internal_Tagged_c3d49<WasmCapiFunctionData, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_f561(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, TrustedObject>, WasmCapiFunctionData>(value);
    true
}

/// Check if a value holder is null -- used for Cast DCHECKs, so that null
/// handles pass the check.
#[inline]
pub unsafe fn NullOrIs_97d5(value: Tagged_Union_Smi_TrustedObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_d866(value)
}

/// `SbxCast<T>(value)` casts `value` to a tagged object of trusted type `T`,
/// with a sandbox-only dynamic type check ensuring that `value` is a tagged
/// object of type `T`. This is required for security when the object was
/// obtained from an untrusted source AND the TPT tag is shared among multiple
/// types (1:N mapping). Null-valued holders are allowed.
#[inline]
pub unsafe fn SbxCast_0230(
    value: Tagged_Union_Smi_TrustedObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<WasmExportedFunctionData, Tagged_HeapObject> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(NullOrIs_97d5(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, TrustedObject>, WasmExportedFunctionData>(value)
}
