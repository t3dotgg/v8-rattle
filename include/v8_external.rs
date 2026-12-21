// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-external.h

use crate::include::v8_data::Data;
use crate::include::v8_value::Value;
use rt::{Place as _, Ptr, Text as _};

pub const EXTERNAL_POINTER_TYPE_TAG_DEFAULT: u16 = 0;

/// A JavaScript value that wraps a C++ void*. This type of value is mainly used
/// to associate C++ data structures with JavaScript objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct External {
    pub _empty: u8,
}

impl External {
    #[inline(always)]
    pub unsafe fn cast(value: Ptr<Data>) -> Ptr<Self> { value.cast() }
}

rt::derives!(External as Value);
