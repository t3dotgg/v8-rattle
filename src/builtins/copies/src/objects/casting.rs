// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/casting.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::objects::casting::UncheckedCast_HeapNumber_Number;
use crate::src::objects::tagged::{
    Tagged_ArgumentsMarker, Tagged_BasicBlockCountersMarker, Tagged_ExceptionHole, Tagged_False, Tagged_HashTableHole,
    Tagged_HeapNumber, Tagged_HeapObject, Tagged_Hole, Tagged_InternalizedString, Tagged_Null, Tagged_Number,
    Tagged_Object, Tagged_OptimizedOut, Tagged_PromiseHole, Tagged_PropertyCellHole, Tagged_SelfReferenceMarker,
    Tagged_SeqOneByteString, Tagged_StaleRegister, Tagged_TdzHole, Tagged_TerminationException, Tagged_TheHole,
    Tagged_True, Tagged_Undefined, Tagged_UninitializedHole,
};

// `UncheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
// without checking the type of value.
#[inline]
pub unsafe fn UncheckedCast_ArgumentsMarker_Hole(value: Tagged_Hole) -> Tagged_ArgumentsMarker {
    Tagged_ArgumentsMarker::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_BasicBlockCountersMarker_Hole(value: Tagged_Hole) -> Tagged_BasicBlockCountersMarker {
    Tagged_BasicBlockCountersMarker::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_ExceptionHole_Hole(value: Tagged_Hole) -> Tagged_ExceptionHole {
    Tagged_ExceptionHole::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_False_HeapObject(value: Tagged_HeapObject) -> Tagged_False {
    Tagged_False::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HashTableHole_Hole(value: Tagged_Hole) -> Tagged_HashTableHole {
    Tagged_HashTableHole::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_InternalizedString_HeapObject(value: Tagged_HeapObject) -> Tagged_InternalizedString {
    Tagged_InternalizedString::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Null_HeapObject(value: Tagged_HeapObject) -> Tagged_Null {
    Tagged_Null::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Object_HeapObject(value: Tagged_HeapObject) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_OptimizedOut_Hole(value: Tagged_Hole) -> Tagged_OptimizedOut {
    Tagged_OptimizedOut::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PromiseHole_Hole(value: Tagged_Hole) -> Tagged_PromiseHole {
    Tagged_PromiseHole::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_PropertyCellHole_Hole(value: Tagged_Hole) -> Tagged_PropertyCellHole {
    Tagged_PropertyCellHole::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SelfReferenceMarker_Hole(value: Tagged_Hole) -> Tagged_SelfReferenceMarker {
    Tagged_SelfReferenceMarker::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_SeqOneByteString_d6d5(value: Tagged_InternalizedString) -> Tagged_SeqOneByteString {
    Tagged_SeqOneByteString::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_StaleRegister_Hole(value: Tagged_Hole) -> Tagged_StaleRegister {
    Tagged_StaleRegister::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TdzHole_Hole(value: Tagged_Hole) -> Tagged_TdzHole {
    Tagged_TdzHole::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TerminationException_Hole(value: Tagged_Hole) -> Tagged_TerminationException {
    Tagged_TerminationException::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TheHole_Hole(value: Tagged_Hole) -> Tagged_TheHole {
    Tagged_TheHole::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_True_HeapObject(value: Tagged_HeapObject) -> Tagged_True {
    Tagged_True::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Undefined_HeapObject(value: Tagged_HeapObject) -> Tagged_Undefined {
    Tagged_Undefined::new(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_UninitializedHole_Hole(value: Tagged_Hole) -> Tagged_UninitializedHole {
    Tagged_UninitializedHole::new(value.base.base.ptr())
}

// `Cast<T>(value)` casts `value` to a tagged object of type `T`, with a debug
// check that `value` is a tagged object of type `T`. Null-valued holders are
// allowed. Down-casts to trusted objects are not allowed to prevent mistakes.
#[inline]
pub unsafe fn Cast_HeapNumber_Number_Tagged(value: Tagged_Number, loc: SourceLocation) -> Tagged_HeapNumber {
    UncheckedCast_HeapNumber_Number(value)
}

#[inline]
pub unsafe fn Cast_Object_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_Object {
    UncheckedCast_Object_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_SeqOneByteString_cd1d(
    value: Tagged_InternalizedString,
    loc: SourceLocation,
) -> Tagged_SeqOneByteString {
    UncheckedCast_SeqOneByteString_d6d5(value)
}
