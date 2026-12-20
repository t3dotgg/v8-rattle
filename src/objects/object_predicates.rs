// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/object-predicates-inl.h, src/objects/object-predicates.h

use crate::instance_types;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{
    HeapObject, is_bigint_heap_object, is_heap_number_heap_object, is_js_object_heap_object, is_wasm_object_heap_object,
};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_impl::TaggedImpl;

#[inline(always)]
pub unsafe fn is_object(obj: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>) -> bool {
    obj.is_object_strong()
}

#[inline(always)]
pub unsafe fn is_smi(obj: TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>) -> bool { obj.is_smi() }

/// TODO(leszeks): These exist both as free functions and members of Tagged. They
/// probably want to be cleaned up at some point.
#[inline(always)]
pub unsafe fn is_smi_object(obj: TaggedObject) -> bool { obj.base.is_smi() }

#[inline(always)]
pub unsafe fn is_smi_smi(obj: TaggedSmi) -> bool { true }

#[inline(always)]
pub unsafe fn is_heap_object(obj: TaggedObject) -> bool { obj.base.is_heap_object_strong() }

#[inline(always)]
pub unsafe fn is_heap_object_heap_object(obj: TaggedHeapObject) -> bool { obj.is_heap_object() }

#[inline(always)]
pub unsafe fn is_zero(obj: TaggedObject) -> bool { obj.base.eq(Smi::zero().base) }

/// Same, but only permits JS objects.
#[inline(always)]
pub unsafe fn is_js_object_that_can_be_tracked_as_prototype(obj: TaggedObject) -> bool {
    is_heap_object(obj)
        && is_js_object_that_can_be_tracked_as_prototype_heap_object(cast::<
            TaggedObject,
            TaggedHeapObject,
            HeapObject,
            Object,
        >(obj))
}

#[inline(always)]
pub unsafe fn is_js_object_that_can_be_tracked_as_prototype_heap_object(obj: TaggedHeapObject) -> bool {
    is_js_object_heap_object(obj) && !HeapLayout::in_writable_shared_space(obj)
}

/// Returns true for JS and Wasm objects not on the shared heap.
#[inline(always)]
pub unsafe fn is_any_object_that_can_be_tracked_as_prototype(obj: TaggedObject) -> bool {
    is_heap_object(obj)
        && is_any_object_that_can_be_tracked_as_prototype_heap_object(cast::<
            TaggedObject,
            TaggedHeapObject,
            HeapObject,
            Object,
        >(obj))
}

#[inline(always)]
pub unsafe fn is_any_object_that_can_be_tracked_as_prototype_heap_object(obj: TaggedHeapObject) -> bool {
    (is_js_object_heap_object(obj) || is_wasm_object_heap_object(obj)) && !HeapLayout::in_writable_shared_space(obj)
}

#[inline(always)]
pub unsafe fn is_number(obj: TaggedObject) -> bool {
    if is_smi_object(obj) {
        return true;
    }
    is_heap_number_heap_object(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(obj))
}

#[inline(always)]
pub unsafe fn is_numeric(obj: TaggedObject) -> bool {
    if is_smi_object(obj) {
        return true;
    }
    let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(obj);
    is_heap_number_heap_object(heap_object) || is_bigint_heap_object(heap_object)
}

/// Returns whether the object is safe to share across Isolates.
#[inline]
pub unsafe fn is_shared(obj: TaggedObject) -> bool {
    // Smis are trivially shared.
    if is_smi_object(obj) {
        return true;
    }
    let object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(obj);
    // RO objects are shared when the RO space is shared.
    if HeapLayout::in_read_only_space(object) {
        return true;
    }
    // Check if this object is already shared.
    let instance_type = Map::instance_type(HeapObject::map(object.arrow()).arrow());
    match instance_type {
        instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE
        | instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE
        | instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE
        | instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE
        | instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE
        | instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => true,
        instance_types::WASM_STRUCT_TYPE | instance_types::WASM_ARRAY_TYPE => HeapLayout::in_any_shared_space(object),
        instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE
        | instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE
        | instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
        | instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
        | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
        | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE => {
            if FlagValues::SHARED_STRING_TABLE.to_bool() {
                return true;
            }
            false
        }
        instance_types::HEAP_NUMBER_TYPE => HeapLayout::in_writable_shared_space(object),
        _ => false,
    }
}
