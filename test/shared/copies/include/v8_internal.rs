// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-internal.h

use crate::include::v8_context::Context;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_persistent_handle::Persistent;

impl ValueHelper {
    /// Returns a handle's "value" for all kinds of abstract handles. For Local,
    /// it is equivalent to `*handle`. The variadic parameters support handle
    /// types with extra type parameters, like `Persistent<T, M>`.
    #[inline(always)]
    pub unsafe fn HandleAsValue_Persistent_c05f(handle: *const Persistent<Context>) -> *mut Context {
        IndirectHandleBase::value::<Context>(&raw const (*handle).base.base)
    }
}
