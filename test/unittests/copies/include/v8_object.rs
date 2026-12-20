// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-object.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{Internals, TagRange, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_object::Object;
use crate::include::v8_sandbox::ReadCppHeapPointerField;
use crate::include::v8_traced_handle::BasicTracedReference;

impl Object {
    // static
    #[inline(always)]
    pub unsafe fn Unwrap_28416_void(
        isolate: *mut Isolate,
        wrapper: *const BasicTracedReference<Self>,
    ) -> *mut rt::c_void {
        let tag_range = TagRange::new_T(28416, 28416);
        let obj =
            ValueHelper::ValueAsAddress::<Self>(IndirectHandleBase::value::<Self>(&raw const (*wrapper).base.base));
        ReadCppHeapPointerField::<rt::c_void>(isolate, obj, Internals::kJSObjectHeaderSize, tag_range)
    }
}
