// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-inl.h

use crate::src::objects::instance_type::{InstanceType, kStringRepresentationAndEncodingMask};
use crate::src::objects::string::String_;
use crate::tools::debug_helper::debug_helper::TypeCheckResult;
use crate::tools::debug_helper::get_object_properties::{GetTypedObjectForString_StringGetDispatcher, TypedObject};

impl String_ {
    /// Similar to the above, but using instance type. Since there is no
    /// string to cast, the dispatcher has static methods for handling
    /// each concrete type.
    /// TODO(leszeks): Remove this, preferring DispatchToSpecificType instead.
    #[inline]
    pub unsafe fn DispatchToSpecificTypeWithoutCast_224d(
        ret: *mut TypedObject,
        instance_type: InstanceType,
        args: *mut usize,
        args_3: *mut TypeCheckResult,
    ) {
        match instance_type as u32 & kStringRepresentationAndEncodingMask {
            8 => {
                GetTypedObjectForString_StringGetDispatcher::HandleSeqOneByteString(ret, *args, *args_3);
            }
            0 => {
                GetTypedObjectForString_StringGetDispatcher::HandleSeqTwoByteString(ret, *args, *args_3);
            }
            9 | 1 => {
                GetTypedObjectForString_StringGetDispatcher::HandleConsString(ret, *args, *args_3);
            }
            10 => {
                GetTypedObjectForString_StringGetDispatcher::HandleExternalOneByteString(ret, *args, *args_3);
            }
            2 => {
                GetTypedObjectForString_StringGetDispatcher::HandleExternalTwoByteString(ret, *args, *args_3);
            }
            11 | 3 => {
                GetTypedObjectForString_StringGetDispatcher::HandleSlicedString(ret, *args, *args_3);
            }
            13 | 5 => {
                GetTypedObjectForString_StringGetDispatcher::HandleThinString(ret, *args, *args_3);
            }
            _ => {
                GetTypedObjectForString_StringGetDispatcher::HandleInvalidString(ret, *args, *args_3);
            }
        }
    }
}
