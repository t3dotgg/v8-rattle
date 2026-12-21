// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-local-handle.h

use std::marker::PhantomData;
use crate::include::v8_local_handle::{Local, LocalBase};
use crate::include::v8_primitive::{Int32, Integer};
use rt::{Place as _, Ptr, Text as _};

impl Local<Integer> {
    /// Constructor for handling automatic up casting.
    /// Ex. Local<Object> can be passed when Local<Value> is expected but not
    /// the other way round.
    #[inline(always)]
    pub unsafe fn from_local_int32(that: Local<Int32>) -> Self {
        Self { base: LocalBase::from_local_base(that.base), _of: PhantomData }
    }
}

impl Local<Int32> {
    /// Cast a handle to a subclass, e.g. Local<Value> to Local<Object>.
    /// This is only valid if the handle actually refers to a value of the
    /// target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn cast_integer(that: Local<Integer>) -> Self {
        Self::with_other(LocalBase::<Int32>::from_local_base(that.base))
    }
}
