// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-internal.h

use crate::include::v8_internal::ValueHelper;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_promise::Promise;
use rt::{Place as _, Ptr, Text as _};

impl ValueHelper {
    /// Returns a handle's "value" for all kinds of abstract handles. For Local,
    /// it is equivalent to `*handle`. The variadic parameters support handle
    /// types with extra type parameters, like `Persistent<T, M>`.
    #[inline(always)]
    pub unsafe fn handle_as_value_global(handle: Ptr<Global<Promise>>) -> Ptr<Promise> { handle.value::<Promise>() }
}
