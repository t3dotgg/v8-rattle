// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-internal.h

use crate::include::v8_internal::Internals;
use rt::{Place as _, Ptr, Text as _};

impl Internals {
    #[inline(always)]
    pub unsafe fn integral_to_smi_u16(value: u16) -> usize { Self::address_to_smi(value as usize) }
}
