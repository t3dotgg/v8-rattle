// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-context.h

use crate::include::v8_context::Context;
use crate::include::v8_internal::{CppHeapPointerTagRange, Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_sandbox::{CppHeapPointerTag, read_cpp_heap_pointer_field};
use crate::test_::cctest::test_api::TestGarbagedCollectedData;

impl Context {
    #[inline]
    pub unsafe fn set_aligned_pointer_in_embedder_data(
        this: *mut Self,
        index: i32,
        value: *mut TestGarbagedCollectedData,
        tag: CppHeapPointerTag,
    ) {
        Self::set_aligned_pointer_in_embedder_data_internal(this, index, value as *mut rt::c_void, tag);
    }

    #[inline]
    pub unsafe fn set_aligned_pointer_in_embedder_data_v2(
        this: *mut Self,
        index: i32,
        value: *mut TestGarbagedCollectedData,
        tag: CppHeapPointerTag,
    ) {
        Self::set_aligned_pointer_in_embedder_data_internal_v2(this, index, value as *mut rt::c_void, tag);
    }

    #[inline(always)]
    pub unsafe fn get_aligned_pointer_from_embedder_data_isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        index: i32,
        tag: CppHeapPointerTag,
    ) -> *mut TestGarbagedCollectedData {
        let ctx = ValueHelper::value_as_address::<Self>(this);
        let embedder_data = Internals::read_tagged_pointer_field(ctx, Internals::NATIVE_CONTEXT_EMBEDDER_DATA_OFFSET);
        let value_offset = Internals::EMBEDDER_DATA_ARRAY_HEADER_SIZE
            .wrapping_add(Internals::EMBEDDER_DATA_SLOT_SIZE.wrapping_mul(index))
            .wrapping_add(Internals::EMBEDDER_DATA_SLOT_CPP_HEAP_POINTER_OFFSET);
        read_cpp_heap_pointer_field::<TestGarbagedCollectedData>(
            isolate,
            embedder_data,
            value_offset,
            CppHeapPointerTagRange::with_last(tag, tag),
        )
    }
}
