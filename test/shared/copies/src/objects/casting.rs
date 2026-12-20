// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/casting.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::handles::handles::{Handle_HeapNumber, Handle_Object, UncheckedCast_HeapNumber_Object};

// `Cast<T>(value)` casts `value` to a tagged object of type `T`, with a debug
// check that `value` is a tagged object of type `T`. Null-valued holders are
// allowed. Down-casts to trusted objects are not allowed to prevent mistakes.
#[inline]
pub unsafe fn Cast_HeapNumber_Object_Handle(value: Handle_Object, loc: SourceLocation) -> Handle_HeapNumber {
    UncheckedCast_HeapNumber_Object(value)
}
