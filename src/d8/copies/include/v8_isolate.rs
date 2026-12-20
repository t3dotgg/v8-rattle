// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-isolate.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_Value;
use crate::include::v8_primitive::{String_, new_string_type};

impl Isolate {
    // *
    // Schedules a v8::Exception::Error with the given message.
    // See ThrowException for more details. Templatized to provide compile-time
    // errors in case of too long strings (see v8::String::NewFromUtf8Literal).
    #[inline]
    pub unsafe fn ThrowError_30(this: *mut Self, message: *const [i8; 30]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_30(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_31(this: *mut Self, message: *const [i8; 31]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_31(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_33(this: *mut Self, message: *const [i8; 33]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_33(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_34(this: *mut Self, message: *const [i8; 34]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_34(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_37(this: *mut Self, message: *const [i8; 37]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_37(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_38(this: *mut Self, message: *const [i8; 38]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_38(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_39(this: *mut Self, message: *const [i8; 39]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_39(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_40(this: *mut Self, message: *const [i8; 40]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_40(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_44(this: *mut Self, message: *const [i8; 44]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_44(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_45(this: *mut Self, message: *const [i8; 45]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_45(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_46(this: *mut Self, message: *const [i8; 46]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_46(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_47(this: *mut Self, message: *const [i8; 47]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_47(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_48(this: *mut Self, message: *const [i8; 48]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_48(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_50(this: *mut Self, message: *const [i8; 50]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_50(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_54(this: *mut Self, message: *const [i8; 54]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_54(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_55(this: *mut Self, message: *const [i8; 55]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_55(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_56(this: *mut Self, message: *const [i8; 56]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_56(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_59(this: *mut Self, message: *const [i8; 59]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_59(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_67(this: *mut Self, message: *const [i8; 67]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_67(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_70(this: *mut Self, message: *const [i8; 70]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_70(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_71(this: *mut Self, message: *const [i8; 71]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_71(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_76(this: *mut Self, message: *const [i8; 76]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_76(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_78(this: *mut Self, message: *const [i8; 78]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_78(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_81(this: *mut Self, message: *const [i8; 81]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_81(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_97(this: *mut Self, message: *const [i8; 97]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_97(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_999(this: *mut Self, message: *const [i8; 999]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_999(this, message, new_string_type::kNormal))
    }
}
