// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-internal.h

use crate::include::v8_context::Context;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{HandleHelper, ValueHelper};
use crate::include::v8_local_handle::{Local_Object, Local_Primitive, Local_Value};
use crate::include::v8_persistent_handle::Persistent_Context;

impl ValueHelper {
    // Returns a handle's "value" for all kinds of abstract handles. For Local,
    // it is equivalent to `*handle`. The variadic parameters support handle
    // types with extra type parameters, like `Persistent<T, M>`.
    #[inline(always)]
    pub unsafe fn HandleAsValue_Persistent_c05f(handle: *const Persistent_Context) -> *mut Context {
        IndirectHandleBase::value_Context_0(&raw const (*handle).base.base)
    }
}

impl HandleHelper {
    // *
    // Checks whether two handles are equal.
    // They are equal iff they are both empty or they are both non-empty and the
    // objects to which they refer are physically equal.
    //
    // If both handles refer to JS objects, this is the same as strict equality.
    // For primitives, such as numbers or strings, a `false` return value does not
    // indicate that the values aren't equal in the JavaScript sense.
    // Use `Value::StrictEquals()` to check primitives for equality.
    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Object_Local_Value(lhs: Local_Object, rhs: *const Local_Value) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Value_Local_Primitive(lhs: Local_Value, rhs: *const Local_Primitive) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }
}
