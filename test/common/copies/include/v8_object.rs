// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-object.h

use crate::include::v8_internal::ValueHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::{Object, ObjectWrappable};
use crate::include::v8_sandbox::cpp_heap_pointer_tag;
use rt::{Place as _, Ptr, Text as _};

impl Object {
    /// Wraps a JS wrapper with a C++ instance.
    ///
    /// \param tag The pointer tag that should be used for storing this object.
    /// Future `Unwrap()` operations must provide a matching tag.
    /// \param isolate The Isolate for the `wrapper` object.
    /// \param wrapper The JS wrapper object.
    /// \param wrappable The C++ object instance that is wrapped by the JS object.
    #[inline(always)]
    pub unsafe fn wrap_first_v8_internal_wrappable_tag(
        isolate: Ptr<Isolate>,
        wrapper: Ptr<Local<Self>>,
        wrappable: Ptr<ObjectWrappable>,
    ) {
        let obj = ValueHelper::value_as_address((*wrapper).deref());
        Self::wrap_usize(isolate, obj, cpp_heap_pointer_tag::FIRST_V8_INTERNAL_WRAPPABLE_TAG, wrappable.cast());
    }
}
