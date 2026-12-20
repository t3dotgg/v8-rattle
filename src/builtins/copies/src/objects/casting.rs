// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/casting.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object};

/// `UncheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
/// without checking the type of value.
#[inline]
pub unsafe fn UncheckedCast_Object_HeapObject(value: Tagged_HeapObject) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.ptr())
}

/// `Cast<T>(value)` casts `value` to a tagged object of type `T`, with a debug
/// check that `value` is a tagged object of type `T`. Null-valued holders are
/// allowed. Down-casts to trusted objects are not allowed to prevent mistakes.
#[inline]
pub unsafe fn Cast_Object_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Object {
    UncheckedCast_Object_HeapObject(value)
}
