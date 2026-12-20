// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-internal.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{HandleHelper, ValueHelper};
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_traced_handle::{TracedReference, TracedReferenceBase};

impl ValueHelper {
    /// Returns a handle's "value" for all kinds of abstract handles. For Local,
    /// it is equivalent to `*handle`. The variadic parameters support handle
    /// types with extra type parameters, like `Persistent<T, M>`.
    #[inline(always)]
    pub unsafe fn handle_as_value_traced_reference(handle: *const TracedReference<Object>) -> *mut Object {
        IndirectHandleBase::value::<Object>(&raw const (*handle).base.base.base)
    }
}

impl HandleHelper {
    /// *
    /// Checks whether two handles are equal.
    /// They are equal iff they are both empty or they are both non-empty and the
    /// objects to which they refer are physically equal.
    ///
    /// If both handles refer to JS objects, this is the same as strict equality.
    /// For primitives, such as numbers or strings, a `false` return value does not
    /// indicate that the values aren't equal in the JavaScript sense.
    /// Use `Value::strict_equals()` to check primitives for equality.
    #[inline(always)]
    pub unsafe fn equal_handles_object(lhs: TracedReferenceBase, rhs: *const Local<Object>) -> bool {
        if lhs.base.is_empty() {
            return (*rhs).base.base.is_empty();
        }
        if (*rhs).base.base.is_empty() {
            return false;
        }
        lhs.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn equal_handles_traced_reference_base(
        lhs: TracedReferenceBase,
        rhs: *const TracedReferenceBase,
    ) -> bool {
        if lhs.base.is_empty() {
            return (*rhs).base.is_empty();
        }
        if (*rhs).base.is_empty() {
            return false;
        }
        lhs.base.ptr() == (*rhs).base.ptr()
    }
}
