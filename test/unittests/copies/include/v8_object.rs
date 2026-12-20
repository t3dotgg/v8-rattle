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
use crate::include::v8_traced_handle::BasicTracedReference_Object;
use crate::src::copies::include::v8_internal::CppHeapPointerTagRange;
use crate::test_::shared::copies::include::v8_sandbox::ReadCppHeapPointerField_void;

impl Object {
    // static
    #[inline(always)]
    pub unsafe fn Unwrap_0_void(isolate: *mut Isolate, wrapper: *const Local_Object) -> *mut rt::c_void {
        let tag_range = CppHeapPointerTagRange::new_CppHeapPointerTag(0, 0);
        let obj = ValueHelper::ValueAsAddress_Object(Local_Object::op_deref(wrapper));
        ReadCppHeapPointerField_void(isolate, obj, Internals::kJSObjectHeaderSize, tag_range)
    }

    #[inline(always)]
    pub unsafe fn Unwrap_28416_void(isolate: *mut Isolate, wrapper: *const Local_Object) -> *mut rt::c_void {
        let tag_range = CppHeapPointerTagRange::new_CppHeapPointerTag(28416, 28416);
        let obj = ValueHelper::ValueAsAddress_Object(Local_Object::op_deref(wrapper));
        ReadCppHeapPointerField_void(isolate, obj, Internals::kJSObjectHeaderSize, tag_range)
    }

    // static
    #[inline(always)]
    pub unsafe fn Unwrap_28416_void_BasicTracedReference_Object_ref(
        isolate: *mut Isolate,
        wrapper: *const BasicTracedReference_Object,
    ) -> *mut rt::c_void {
        let tag_range = CppHeapPointerTagRange::new_CppHeapPointerTag(28416, 28416);
        let obj =
            ValueHelper::ValueAsAddress_Object(IndirectHandleBase::value_Object_0(&raw const (*wrapper).base.base));
        ReadCppHeapPointerField_void(isolate, obj, Internals::kJSObjectHeaderSize, tag_range)
    }
}
