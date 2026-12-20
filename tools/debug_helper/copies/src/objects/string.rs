// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-inl.h

use crate::src::objects::instance_type::{InstanceType, STRING_REPRESENTATION_AND_ENCODING_MASK};
use crate::src::objects::string::String;
use crate::tools::debug_helper::debug_helper::TypeCheckResult;
use crate::tools::debug_helper::get_object_properties::{StringGetDispatcher, TypedObject};

impl String {
    /// Similar to the above, but using instance type. Since there is no
    /// string to cast, the dispatcher has static methods for handling
    /// each concrete type.
    /// TODO(leszeks): Remove this, preferring DispatchToSpecificType instead.
    #[inline]
    pub unsafe fn dispatch_to_specific_type_without_cast(
        ret: *mut TypedObject,
        instance_type: InstanceType,
        args: *mut usize,
        args_3: *mut TypeCheckResult,
    ) {
        match instance_type as u32 & STRING_REPRESENTATION_AND_ENCODING_MASK {
            8 => {
                StringGetDispatcher::handle_seq_one_byte_string(ret, *args, *args_3);
            }
            0 => {
                StringGetDispatcher::handle_seq_two_byte_string(ret, *args, *args_3);
            }
            9 | 1 => {
                StringGetDispatcher::handle_cons_string(ret, *args, *args_3);
            }
            10 => {
                StringGetDispatcher::handle_external_one_byte_string(ret, *args, *args_3);
            }
            2 => {
                StringGetDispatcher::handle_external_two_byte_string(ret, *args, *args_3);
            }
            11 | 3 => {
                StringGetDispatcher::handle_sliced_string(ret, *args, *args_3);
            }
            13 | 5 => {
                StringGetDispatcher::handle_thin_string(ret, *args, *args_3);
            }
            _ => {
                StringGetDispatcher::handle_invalid_string(ret, *args, *args_3);
            }
        }
    }
}
