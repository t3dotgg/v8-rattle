// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-object.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{CppHeapPointerTagRange, Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_object::Object;
use crate::include::v8_sandbox::{cpp_heap_pointer_tag, read_cpp_heap_pointer_field};
use crate::include::v8_traced_handle::BasicTracedReference;

impl Object {
    #[inline(always)]
    pub unsafe fn unwrap_basic_traced_reference(
        isolate: *mut Isolate,
        wrapper: *const BasicTracedReference<Self>,
    ) -> *mut rt::c_void {
        let tag_range = CppHeapPointerTagRange::with_last(
            cpp_heap_pointer_tag::FIRST_V8_INTERNAL_WRAPPABLE_TAG,
            cpp_heap_pointer_tag::FIRST_V8_INTERNAL_WRAPPABLE_TAG,
        );
        let obj =
            ValueHelper::value_as_address::<Self>(IndirectHandleBase::value::<Self>(&raw const (*wrapper).base.base));
        read_cpp_heap_pointer_field::<rt::c_void>(isolate, obj, Internals::JS_OBJECT_HEADER_SIZE, tag_range)
    }
}
