// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/casting.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::objects::casting::{internal_NullOrIs_T_329_01f15, internal_UncheckedCast_T_244_a746d};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};

/// `CheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
/// with a always-on dynamic type check ensuring that `value` is a tagged object
/// of type `T`. Null-valued holders are allowed.
#[inline]
pub unsafe fn CheckedCast_TrustedByteArray_ed92(
    value: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_01f15::<TrustedByteArray>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<TrustedByteArray, TrustedByteArray>(value)
}
