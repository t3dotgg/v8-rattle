// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-object.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{CppHeapPointerTagRange, Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::PersistentBase;
use crate::include::v8_sandbox::{CppHeapPointerTag, read_cpp_heap_pointer_field};
use crate::include::v8_traced_handle::BasicTracedReference;
use crate::test_::cctest::test_api::TestGarbagedCollectedData;

impl Object {
    #[inline(always)]
    pub unsafe fn get_pointer_from_internal_field_object(
        isolate: *mut Isolate,
        object: *const PersistentBase<Self>,
        index: i32,
        tag: CppHeapPointerTag,
    ) -> *mut TestGarbagedCollectedData {
        Self::get_pointer_from_internal_field(
            IndirectHandleBase::value::<Self>(object as *const IndirectHandleBase),
            isolate,
            index,
            tag,
        )
    }

    #[inline(always)]
    pub unsafe fn get_pointer_from_internal_field_object_basic_traced_reference(
        isolate: *mut Isolate,
        object: *const BasicTracedReference<Self>,
        index: i32,
        tag: CppHeapPointerTag,
    ) -> *mut TestGarbagedCollectedData {
        Self::get_pointer_from_internal_field(
            IndirectHandleBase::value::<Self>(&raw const (*object).base.base),
            isolate,
            index,
            tag,
        )
    }

    /// Sets a pointer to a GarbageCollected object in an internal field. To
    /// retrieve such a field, get_pointer_from_internal_field must be used, everything
    /// else leads to undefined behavior.
    #[inline]
    pub unsafe fn set_pointer_in_internal_field(
        this: *mut Self,
        index: i32,
        value: *mut TestGarbagedCollectedData,
        tag: CppHeapPointerTag,
    ) {
        Self::set_pointer_in_internal_field_internal(this, index, value as *mut rt::c_void, tag);
    }

    /// Gets a pointer to a GarbageCollected object from an internal field. This
    /// field must have been set by set_pointer_in_internal_field, everything else
    /// leads to undefined behavior.
    #[inline(always)]
    pub unsafe fn get_pointer_from_internal_field(
        this: *mut Self,
        isolate: *mut Isolate,
        index: i32,
        tag: CppHeapPointerTag,
    ) -> *mut TestGarbagedCollectedData {
        let obj = ValueHelper::value_as_address::<Self>(this);
        // Fast path: If the object is a plain JSObject, which is the common case, we
        // know where to find the internal fields and can return the value directly.
        let instance_type = Internals::get_instance_type(obj);
        if Internals::can_have_internal_field(instance_type) {
            let offset = Internals::JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_HEADER_SIZE
                .wrapping_add(Internals::EMBEDDER_DATA_SLOT_SIZE.wrapping_mul(index))
                .wrapping_add(Internals::EMBEDDER_DATA_SLOT_CPP_HEAP_POINTER_OFFSET);
            return read_cpp_heap_pointer_field::<TestGarbagedCollectedData>(
                isolate,
                obj,
                offset,
                CppHeapPointerTagRange::with_last(tag, tag),
            );
        }
        Self::slow_get_pointer_from_internal_field(this, isolate, index, tag) as *mut TestGarbagedCollectedData
    }
}
