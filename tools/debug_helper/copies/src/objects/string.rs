// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-inl.h

use crate::src::objects::instance_type::{InstanceType, STRING_REPRESENTATION_AND_ENCODING_MASK};
use crate::src::objects::string::String;
use crate::tools::debug_helper::debug_helper::TypeCheckResult;
use crate::tools::debug_helper::get_object_properties::{StringGetDispatcher, TypedObject};
use rt::{Place as _, Ptr, Text as _};

impl String {
    /// Similar to the above, but using instance type. Since there is no
    /// string to cast, the dispatcher has static methods for handling
    /// each concrete type.
    /// TODO(leszeks): Remove this, preferring DispatchToSpecificType instead.
    #[inline]
    pub unsafe fn dispatch_to_specific_type_without_cast(
        ret: Ptr<TypedObject>,
        instance_type: InstanceType,
        args: Ptr<usize>,
        args_2: Ptr<TypeCheckResult>,
    ) {
        match instance_type as u32 & STRING_REPRESENTATION_AND_ENCODING_MASK {
            8 => {
                StringGetDispatcher::handle_seq_one_byte_string(ret, *args, *args_2);
            }
            0 => {
                StringGetDispatcher::handle_seq_two_byte_string(ret, *args, *args_2);
            }
            9 | 1 => {
                StringGetDispatcher::handle_cons_string(ret, *args, *args_2);
            }
            10 => {
                StringGetDispatcher::handle_external_one_byte_string(ret, *args, *args_2);
            }
            2 => {
                StringGetDispatcher::handle_external_two_byte_string(ret, *args, *args_2);
            }
            11 | 3 => {
                StringGetDispatcher::handle_sliced_string(ret, *args, *args_2);
            }
            13 | 5 => {
                StringGetDispatcher::handle_thin_string(ret, *args, *args_2);
            }
            _ => {
                StringGetDispatcher::handle_invalid_string(ret, *args, *args_2);
            }
        }
    }
}
