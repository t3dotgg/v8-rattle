// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-json.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// A JSON Parser and Stringifier.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSON {
    pub _empty: u8,
}
