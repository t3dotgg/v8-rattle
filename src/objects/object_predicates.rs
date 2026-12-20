// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/object-predicates-inl.h, src/objects/object-predicates.h

use crate::instance_types;
use crate::include::v8_source_location::SourceLocation;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::casting::Cast_HeapObject_Object_Tagged;
use crate::src::objects::heap_object::{
    HeapObject, IsBigInt_Tagged_HeapObject, IsHeapNumber_Tagged_HeapObject, IsJSObject_Tagged_HeapObject,
    IsWasmObject_Tagged_HeapObject,
};
use crate::src::objects::map::Map;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi};
use crate::src::objects::tagged_impl::TaggedImpl;

#[inline(always)]
pub unsafe fn IsZero(obj: Tagged_Object) -> bool { obj.base.op_eq::<1>(Smi::zero().base) }

/// Same, but only permits JS objects.
#[inline(always)]
pub unsafe fn IsJSObjectThatCanBeTrackedAsPrototype(obj: Tagged_Object) -> bool {
    IsHeapObject(obj)
        && IsJSObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject(Cast_HeapObject_Object_Tagged(
            obj,
            SourceLocation::CurrentIfDebug(),
        ))
}

#[inline(always)]
pub unsafe fn IsJSObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    IsJSObject_Tagged_HeapObject(obj) && !HeapLayout::InWritableSharedSpace(obj)
}

/// Returns true for JS and Wasm objects not on the shared heap.
#[inline(always)]
pub unsafe fn IsAnyObjectThatCanBeTrackedAsPrototype(obj: Tagged_Object) -> bool {
    IsHeapObject(obj)
        && IsAnyObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject(Cast_HeapObject_Object_Tagged(
            obj,
            SourceLocation::CurrentIfDebug(),
        ))
}

#[inline(always)]
pub unsafe fn IsAnyObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    (IsJSObject_Tagged_HeapObject(obj) || IsWasmObject_Tagged_HeapObject(obj))
        && !HeapLayout::InWritableSharedSpace(obj)
}

#[inline(always)]
pub unsafe fn IsNumber(obj: Tagged_Object) -> bool {
    if IsSmi_Tagged_Object(obj) {
        return true;
    }
    IsHeapNumber_Tagged_HeapObject(Cast_HeapObject_Object_Tagged(obj, SourceLocation::CurrentIfDebug()))
}

#[inline(always)]
pub unsafe fn IsNumeric(obj: Tagged_Object) -> bool {
    if IsSmi_Tagged_Object(obj) {
        return true;
    }
    let heap_object = Cast_HeapObject_Object_Tagged(obj, SourceLocation::CurrentIfDebug());
    IsHeapNumber_Tagged_HeapObject(heap_object) || IsBigInt_Tagged_HeapObject(heap_object)
}

/// Returns whether the object is safe to share across Isolates.
#[inline]
pub unsafe fn IsShared(obj: Tagged_Object) -> bool {
    // Smis are trivially shared.
    if IsSmi_Tagged_Object(obj) {
        return true;
    }
    let object = Cast_HeapObject_Object_Tagged(obj, SourceLocation::CurrentIfDebug());
    // RO objects are shared when the RO space is shared.
    if HeapLayout::InReadOnlySpace(object) {
        return true;
    }
    // Check if this object is already shared.
    let instance_type = Map::instance_type(HeapObject::map(object.op_arrow()).op_arrow());
    match instance_type {
        instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE
        | instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE
        | instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE
        | instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE
        | instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE
        | instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => true,
        instance_types::WASM_STRUCT_TYPE | instance_types::WASM_ARRAY_TYPE => HeapLayout::InAnySharedSpace(object),
        instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE
        | instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE
        | instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
        | instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
        | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
        | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
            if FlagValues::shared_string_table.to_bool() {
                return true;
            }
            false
        }
        instance_types::HEAP_NUMBER_TYPE => HeapLayout::InWritableSharedSpace(object),
        _ => false,
    }
}

#[inline(always)]
pub unsafe fn IsObject_1_usize(obj: TaggedImpl<1, usize>) -> bool {
    obj.IsObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
}

#[inline(always)]
pub unsafe fn IsSmi_0_usize(obj: TaggedImpl<0, usize>) -> bool { obj.internal_IsSmi_const_be119() }

/// TODO(leszeks): These exist both as free functions and members of Tagged. They
/// probably want to be cleaned up at some point.
#[inline(always)]
pub unsafe fn IsSmi_Tagged_Object(obj: Tagged_Object) -> bool { obj.base.internal_IsSmi_const_be119() }

#[inline(always)]
pub unsafe fn IsSmi(obj: Tagged_Smi) -> bool { true }

#[inline(always)]
pub unsafe fn IsHeapObject(obj: Tagged_Object) -> bool {
    obj.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
}

#[inline(always)]
pub unsafe fn IsHeapObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool { obj.IsHeapObject() }
