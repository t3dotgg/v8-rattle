// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-object.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{Internals, TagRange, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::PersistentBase;
use crate::include::v8_sandbox::{CppHeapPointerTag, ReadCppHeapPointerField};
use crate::include::v8_traced_handle::BasicTracedReference;
use crate::test_::cctest::test_api::TestGarbagedCollectedData;

impl Object {
    #[inline(always)]
    pub unsafe fn GetPointerFromInternalField_TestGarbagedCollectedData_PersistentBase_Object_ref(
        isolate: *mut Isolate,
        object: *const PersistentBase<Self>,
        index: i32,
        tag: CppHeapPointerTag,
    ) -> *mut TestGarbagedCollectedData {
        Self::GetPointerFromInternalField_TestGarbagedCollectedData(
            IndirectHandleBase::value::<Self>(object as *const IndirectHandleBase),
            isolate,
            index,
            tag,
        )
    }

    #[inline(always)]
    pub unsafe fn GetPointerFromInternalField_TestGarbagedCollectedData_BasicTracedReference_Object_ref(
        isolate: *mut Isolate,
        object: *const BasicTracedReference<Self>,
        index: i32,
        tag: CppHeapPointerTag,
    ) -> *mut TestGarbagedCollectedData {
        Self::GetPointerFromInternalField_TestGarbagedCollectedData(
            IndirectHandleBase::value::<Self>(&raw const (*object).base.base),
            isolate,
            index,
            tag,
        )
    }

    /// *
    /// Sets a pointer to a GarbageCollected object in an internal field. To
    /// retrieve such a field, GetPointerFromInternalField must be used, everything
    /// else leads to undefined behavior.
    #[inline]
    pub unsafe fn SetPointerInInternalField_TestGarbagedCollectedData(
        this: *mut Self,
        index: i32,
        value: *mut TestGarbagedCollectedData,
        tag: CppHeapPointerTag,
    ) {
        Self::SetPointerInInternalFieldInternal(this, index, value as *mut rt::c_void, tag);
    }

    /// *
    /// Gets a pointer to a GarbageCollected object from an internal field. This
    /// field must have been set by SetPointerInInternalField, everything else
    /// leads to undefined behavior.
    #[inline(always)]
    pub unsafe fn GetPointerFromInternalField_TestGarbagedCollectedData(
        this: *mut Self,
        isolate: *mut Isolate,
        index: i32,
        tag: CppHeapPointerTag,
    ) -> *mut TestGarbagedCollectedData {
        let obj = ValueHelper::ValueAsAddress::<Self>(this);
        // Fast path: If the object is a plain JSObject, which is the common case, we
        // know where to find the internal fields and can return the value directly.
        let instance_type = Internals::GetInstanceType(obj);
        if Internals::CanHaveInternalField(instance_type) {
            let offset = Internals::kJSAPIObjectWithEmbedderSlotsHeaderSize
                .wrapping_add(Internals::kEmbedderDataSlotSize.wrapping_mul(index))
                .wrapping_add(Internals::kEmbedderDataSlotCppHeapPointerOffset);
            return ReadCppHeapPointerField::<TestGarbagedCollectedData>(
                isolate,
                obj,
                offset,
                TagRange::new_T(tag, tag),
            );
        }
        Self::SlowGetPointerFromInternalField(this, isolate, index, tag) as *mut TestGarbagedCollectedData
    }
}
