// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-object.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_Object;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::PersistentBase_Object;
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::include::v8_traced_handle::BasicTracedReference_Object;
use crate::src::copies::include::v8_internal::CppHeapPointerTagRange;
use crate::test_::cctest::copies::include::v8_sandbox::{
    ReadCppHeapPointerField_TestGarbagedCollectedData, ReadCppHeapPointerField_Wrapper,
};
use crate::test_::cctest::test_api::TestGarbagedCollectedData;
use crate::test_::cctest::test_api_array_buffer::TestArrayBuffer_DetachCallback_Wrapped_Wrapper;

impl Object {
    #[inline(always)]
    pub unsafe fn GetPointerFromInternalField_TestGarbagedCollectedData_PersistentBase_Object_ref(
        isolate: *mut Isolate,
        object: *const PersistentBase_Object,
        index: i32,
        tag: CppHeapPointerTag,
    ) -> *mut TestGarbagedCollectedData {
        Self::GetPointerFromInternalField_TestGarbagedCollectedData(
            IndirectHandleBase::value_Object_0(object as *const IndirectHandleBase),
            isolate,
            index,
            tag,
        )
    }

    #[inline(always)]
    pub unsafe fn GetPointerFromInternalField_TestGarbagedCollectedData_BasicTracedReference_Object_ref(
        isolate: *mut Isolate,
        object: *const BasicTracedReference_Object,
        index: i32,
        tag: CppHeapPointerTag,
    ) -> *mut TestGarbagedCollectedData {
        Self::GetPointerFromInternalField_TestGarbagedCollectedData(
            IndirectHandleBase::value_Object_0(&raw const (*object).base.base),
            isolate,
            index,
            tag,
        )
    }

    // *
    // Sets a pointer to a GarbageCollected object in an internal field. To
    // retrieve such a field, GetPointerFromInternalField must be used, everything
    // else leads to undefined behavior.
    #[inline]
    pub unsafe fn SetPointerInInternalField_TestGarbagedCollectedData(
        this: *mut Self,
        index: i32,
        value: *mut TestGarbagedCollectedData,
        tag: CppHeapPointerTag,
    ) {
        Self::SetPointerInInternalFieldInternal(this, index, value as *mut rt::c_void, tag);
    }

    #[inline(always)]
    pub unsafe fn GetPointerFromInternalField_TestGarbagedCollectedData(
        this: *mut Self,
        isolate: *mut Isolate,
        index: i32,
        tag: CppHeapPointerTag,
    ) -> *mut TestGarbagedCollectedData {
        let obj = ValueHelper::ValueAsAddress_Object(this);
        // Fast path: If the object is a plain JSObject, which is the common case, we
        // know where to find the internal fields and can return the value directly.
        let instance_type = Internals::GetInstanceType(obj);
        if Internals::CanHaveInternalField(instance_type) {
            let offset: i32 = Internals::kJSAPIObjectWithEmbedderSlotsHeaderSize
                .wrapping_add(Internals::kEmbedderDataSlotSize.wrapping_mul(index))
                .wrapping_add(Internals::kEmbedderDataSlotCppHeapPointerOffset);
            return ReadCppHeapPointerField_TestGarbagedCollectedData(
                isolate,
                obj,
                offset,
                CppHeapPointerTagRange::new_CppHeapPointerTag(tag, tag),
            );
        }
        Self::SlowGetPointerFromInternalField(this, isolate, index, tag) as *mut TestGarbagedCollectedData
    }

    // static
    #[inline(always)]
    pub unsafe fn Unwrap_28416_Wrapper(
        isolate: *mut Isolate,
        wrapper: *const Local_Object,
    ) -> *mut TestArrayBuffer_DetachCallback_Wrapped_Wrapper {
        let tag_range = CppHeapPointerTagRange::new_CppHeapPointerTag(28416, 28416);
        let obj = ValueHelper::ValueAsAddress_Object(Local_Object::op_deref(wrapper));
        ReadCppHeapPointerField_Wrapper(isolate, obj, Internals::kJSObjectHeaderSize, tag_range)
    }
}
