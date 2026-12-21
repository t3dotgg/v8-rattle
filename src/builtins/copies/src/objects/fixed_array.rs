// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/fixed-array.h

use crate::src::objects::dictionary::{NameDictionary, SimpleNameDictionary};
use crate::src::objects::fixed_array::{FixedArray, WeakFixedArray};
use crate::src::objects::transitions::TransitionArray;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

impl FixedArray {
    #[inline]
    pub unsafe fn offset_of_data_start_name_dictionary() -> i32 {
        offset_of!(NameDictionary, base.base.base.base.base.flexible_array_member_data) as i32
    }

    #[inline]
    pub unsafe fn offset_of_data_start_simple_name_dictionary() -> i32 {
        offset_of!(SimpleNameDictionary, base.base.base.base.flexible_array_member_data) as i32
    }
}

impl WeakFixedArray {
    #[inline]
    pub unsafe fn offset_of_data_start_transition_array() -> i32 {
        offset_of!(TransitionArray, base.flexible_array_member_data) as i32
    }
}
