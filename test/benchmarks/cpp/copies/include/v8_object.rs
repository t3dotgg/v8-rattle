// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-object.h

use crate::include::v8_internal::{Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_Object;
use crate::include::v8_object::Object;
use crate::src::copies::include::v8_internal::CppHeapPointerTagRange;
use crate::test_::benchmarks::cpp::bindings::ManagedGlobalWrappable;
use crate::test_::benchmarks::cpp::copies::include::v8_sandbox::ReadCppHeapPointerField_ManagedGlobalWrappable;

impl Object {
    // static
    #[inline(always)]
    pub unsafe fn Unwrap_28416_ManagedGlobalWrappable(
        isolate: *mut Isolate,
        wrapper: *const Local_Object,
    ) -> *mut ManagedGlobalWrappable {
        let tag_range = CppHeapPointerTagRange::new_CppHeapPointerTag(28416, 28416);
        let obj = ValueHelper::ValueAsAddress_Object(Local_Object::op_deref(wrapper));
        ReadCppHeapPointerField_ManagedGlobalWrappable(isolate, obj, Internals::kJSObjectHeaderSize, tag_range)
    }
}
