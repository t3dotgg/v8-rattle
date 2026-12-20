// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-cpp-heap-external.h

use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_CppHeapExternal;
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::ExternalData;

impl CppHeapExternal {
    #[inline]
    pub unsafe fn New_ExternalData(
        isolate: *mut Isolate,
        value: *mut ExternalData,
        tag: CppHeapPointerTag,
    ) -> Local_CppHeapExternal {
        Self::NewImpl(isolate, value as *mut rt::c_void, tag)
    }
}
