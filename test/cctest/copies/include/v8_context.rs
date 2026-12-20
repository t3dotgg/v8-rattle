// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-context.h

use crate::include::v8_context::Context;
use crate::include::v8_internal::{Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::src::copies::include::v8_internal::CppHeapPointerTagRange;
use crate::test_::cctest::copies::include::v8_sandbox::ReadCppHeapPointerField_TestGarbagedCollectedData;
use crate::test_::cctest::test_api::TestGarbagedCollectedData;

impl Context {
    #[inline]
    pub unsafe fn SetAlignedPointerInEmbedderData_TestGarbagedCollectedData(
        this: *mut Self,
        index: i32,
        value: *mut TestGarbagedCollectedData,
        tag: CppHeapPointerTag,
    ) {
        Self::SetAlignedPointerInEmbedderDataInternal(this, index, value as *mut rt::c_void, tag);
    }

    #[inline]
    pub unsafe fn SetAlignedPointerInEmbedderDataV2_TestGarbagedCollectedData(
        this: *mut Self,
        index: i32,
        value: *mut TestGarbagedCollectedData,
        tag: CppHeapPointerTag,
    ) {
        Self::SetAlignedPointerInEmbedderDataInternalV2(this, index, value as *mut rt::c_void, tag);
    }

    #[inline(always)]
    pub unsafe fn GetAlignedPointerFromEmbedderData_TestGarbagedCollectedData(
        this: *mut Self,
        isolate: *mut Isolate,
        index: i32,
        tag: CppHeapPointerTag,
    ) -> *mut TestGarbagedCollectedData {
        let ctx = ValueHelper::ValueAsAddress_Context(this);
        let embedder_data = Internals::ReadTaggedPointerField(ctx, Internals::kNativeContextEmbedderDataOffset);
        let value_offset: i32 = Internals::kEmbedderDataArrayHeaderSize
            .wrapping_add(Internals::kEmbedderDataSlotSize.wrapping_mul(index))
            .wrapping_add(Internals::kEmbedderDataSlotCppHeapPointerOffset);
        ReadCppHeapPointerField_TestGarbagedCollectedData(
            isolate,
            embedder_data,
            value_offset,
            CppHeapPointerTagRange::new_CppHeapPointerTag(tag, tag),
        )
    }
}
