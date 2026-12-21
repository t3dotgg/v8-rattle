// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/descriptor-array.h

use crate::src::objects::descriptor_array::DescriptorArray;
use rt::{Place as _, Text as _, offset_of};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

impl DescriptorArray {
    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }
}
