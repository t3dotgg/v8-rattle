// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-cpp-heap-external.h

use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_CppHeapExternal;
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::src::copies::include::v8_internal::CppHeapPointerTagRange;
use crate::test_::cctest::test_api::TestGarbagedCollectedData;

impl CppHeapExternal {
    #[inline]
    pub unsafe fn New_TestGarbagedCollectedData(
        isolate: *mut Isolate,
        value: *mut TestGarbagedCollectedData,
        tag: CppHeapPointerTag,
    ) -> Local_CppHeapExternal {
        Self::NewImpl(isolate, value as *mut rt::c_void, tag)
    }

    #[inline]
    pub unsafe fn Value_TestGarbagedCollectedData(
        this: *const Self,
        isolate: *mut Isolate,
        tag_range: CppHeapPointerTagRange,
    ) -> *mut TestGarbagedCollectedData {
        Self::ValueImpl(this, isolate, tag_range) as *mut TestGarbagedCollectedData
    }
}
