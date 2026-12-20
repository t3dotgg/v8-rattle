// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/status.cc, third_party/inspector_protocol/crdtp/status.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, unique_ptr_Location, unique_ptr_PropertyPreview,
};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeHeader;
use crate::third_party::libc__::src::src::string::to_string_usize;

impl Status {
    // =============================================================================
    // Status and Error codes
    // =============================================================================

    /// Returns 7 bit US-ASCII string, either "OK" or an error message without
    /// position.
    pub unsafe fn Message(ret: *mut basic_string<i8>, this: *const Self) {
        match (*this).error {
            error::OK => {
                <basic_string<i8>>::ctor_0(ret, c"OK".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::JSON_PARSER_UNPROCESSED_INPUT_REMAINS => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"JSON: unprocessed input remains".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::JSON_PARSER_STACK_LIMIT_EXCEEDED => {
                <basic_string<i8>>::ctor_0(ret, c"JSON: stack limit exceeded".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::JSON_PARSER_NO_INPUT => {
                <basic_string<i8>>::ctor_0(ret, c"JSON: no input".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::JSON_PARSER_INVALID_TOKEN => {
                <basic_string<i8>>::ctor_0(ret, c"JSON: invalid token".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::JSON_PARSER_INVALID_NUMBER => {
                <basic_string<i8>>::ctor_0(ret, c"JSON: invalid number".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::JSON_PARSER_INVALID_STRING => {
                <basic_string<i8>>::ctor_0(ret, c"JSON: invalid string".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::JSON_PARSER_UNEXPECTED_ARRAY_END => {
                <basic_string<i8>>::ctor_0(ret, c"JSON: unexpected array end".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::JSON_PARSER_COMMA_OR_ARRAY_END_EXPECTED => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"JSON: comma or array end expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::JSON_PARSER_STRING_LITERAL_EXPECTED => {
                <basic_string<i8>>::ctor_0(ret, c"JSON: string literal expected".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::JSON_PARSER_COLON_EXPECTED => {
                <basic_string<i8>>::ctor_0(ret, c"JSON: colon expected".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::JSON_PARSER_UNEXPECTED_MAP_END => {
                <basic_string<i8>>::ctor_0(ret, c"JSON: unexpected map end".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::JSON_PARSER_COMMA_OR_MAP_END_EXPECTED => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"JSON: comma or map end expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::JSON_PARSER_VALUE_EXPECTED => {
                <basic_string<i8>>::ctor_0(ret, c"JSON: value expected".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_INVALID_INT32 => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: invalid int32".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_INVALID_DOUBLE => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: invalid double".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_INVALID_ENVELOPE => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: invalid envelope".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"CBOR: envelope contents length mismatch".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"CBOR: map or array expected in envelope".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::CBOR_INVALID_STRING8 => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: invalid string8".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_INVALID_STRING16 => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: invalid string16".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_INVALID_BINARY => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: invalid binary".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_UNSUPPORTED_VALUE => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: unsupported value".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"CBOR: unexpected EOF reading envelope".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::CBOR_INVALID_START_BYTE => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: invalid start byte".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_UNEXPECTED_EOF_EXPECTED_VALUE => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"CBOR: unexpected EOF expected value".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::CBOR_UNEXPECTED_EOF_IN_ARRAY => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: unexpected EOF in array".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_UNEXPECTED_EOF_IN_MAP => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: unexpected EOF in map".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_INVALID_MAP_KEY => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: invalid map key".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_DUPLICATE_MAP_KEY => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: duplicate map key".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_STACK_LIMIT_EXCEEDED => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: stack limit exceeded".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_TRAILING_JUNK => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: trailing junk".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_MAP_START_EXPECTED => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: map start expected".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_MAP_STOP_EXPECTED => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: map stop expected".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_ARRAY_START_EXPECTED => {
                <basic_string<i8>>::ctor_0(ret, c"CBOR: array start expected".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::CBOR_ENVELOPE_SIZE_LIMIT_EXCEEDED => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"CBOR: envelope size limit exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::MESSAGE_MUST_BE_AN_OBJECT => {
                <basic_string<i8>>::ctor_0(ret, c"Message must be an object".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"Message must have integer 'id' property".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"Message must have string 'method' property".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::MESSAGE_MAY_HAVE_STRING_SESSION_ID_PROPERTY => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"Message may have string 'sessionId' property".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::MESSAGE_MAY_HAVE_OBJECT_PARAMS_PROPERTY => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"Message may have object 'params' property".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::MESSAGE_HAS_UNKNOWN_PROPERTY => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"Message has property other than 'id', 'method', 'sessionId', 'params'".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::BINDINGS_MANDATORY_FIELD_MISSING => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"BINDINGS: mandatory field missing".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::BINDINGS_BOOL_VALUE_EXPECTED => {
                <basic_string<i8>>::ctor_0(ret, c"BINDINGS: bool value expected".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::BINDINGS_INT32_VALUE_EXPECTED => {
                <basic_string<i8>>::ctor_0(ret, c"BINDINGS: int32 value expected".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            error::BINDINGS_DOUBLE_VALUE_EXPECTED => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"BINDINGS: double value expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::BINDINGS_STRING_VALUE_EXPECTED => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"BINDINGS: string value expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::BINDINGS_STRING8_VALUE_EXPECTED => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"BINDINGS: string8 value expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::BINDINGS_BINARY_VALUE_EXPECTED => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"BINDINGS: binary value expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::BINDINGS_DICTIONARY_VALUE_EXPECTED => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"BINDINGS: dictionary value expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            error::BINDINGS_INVALID_BASE64_STRING => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"BINDINGS: invalid base64 string".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            _ => {}
        }
        // Some compilers can't figure out that we can't get here.
        <basic_string<i8>>::ctor_0(ret, c"INVALID ERROR CODE".as_ptr(), rt::zeroed!(allocator<i8>));
    }

    /// Returns a 7 bit US-ASCII string, either "OK" or an error message that
    /// includes the position.
    pub unsafe fn ToASCIIString(ret: *mut basic_string<i8>, this: *const Self) {
        if (*this).ok() {
            <basic_string<i8>>::ctor_0(ret, c"OK".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    Self::Message(t_2.p(), this);
                    t_2.live()
                },
                c" at position ".as_ptr(),
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(ret, t_1.live(), {
                to_string_usize(t_3.p(), (*this).pos);
                t_3.live()
            });
        }
    }
}

// =============================================================================
// Status and Error codes
// =============================================================================

pub type Error = i32;
pub mod error {
    pub const OK: i32 = 0;
    /// JSON parsing errors; checked when parsing / converting from JSON.
    /// See json.{h,cc}.
    pub const JSON_PARSER_UNPROCESSED_INPUT_REMAINS: i32 = 1;
    pub const JSON_PARSER_STACK_LIMIT_EXCEEDED: i32 = 2;
    pub const JSON_PARSER_NO_INPUT: i32 = 3;
    pub const JSON_PARSER_INVALID_TOKEN: i32 = 4;
    pub const JSON_PARSER_INVALID_NUMBER: i32 = 5;
    pub const JSON_PARSER_INVALID_STRING: i32 = 6;
    pub const JSON_PARSER_UNEXPECTED_ARRAY_END: i32 = 7;
    pub const JSON_PARSER_COMMA_OR_ARRAY_END_EXPECTED: i32 = 8;
    pub const JSON_PARSER_STRING_LITERAL_EXPECTED: i32 = 9;
    pub const JSON_PARSER_COLON_EXPECTED: i32 = 0x0a;
    pub const JSON_PARSER_UNEXPECTED_MAP_END: i32 = 0x0b;
    pub const JSON_PARSER_COMMA_OR_MAP_END_EXPECTED: i32 = 0x0c;
    pub const JSON_PARSER_VALUE_EXPECTED: i32 = 0x0d;
    /// CBOR parsing errors; checked when parsing / converting from CBOR.
    pub const CBOR_INVALID_INT32: i32 = 0x0e;
    pub const CBOR_INVALID_DOUBLE: i32 = 0x0f;
    pub const CBOR_INVALID_ENVELOPE: i32 = 0x10;
    pub const CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH: i32 = 0x11;
    pub const CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE: i32 = 0x12;
    pub const CBOR_INVALID_STRING8: i32 = 0x13;
    pub const CBOR_INVALID_STRING16: i32 = 0x14;
    pub const CBOR_INVALID_BINARY: i32 = 0x15;
    pub const CBOR_UNSUPPORTED_VALUE: i32 = 0x16;
    pub const CBOR_UNEXPECTED_EOF_IN_ENVELOPE: i32 = 0x17;
    pub const CBOR_INVALID_START_BYTE: i32 = 0x18;
    pub const CBOR_UNEXPECTED_EOF_EXPECTED_VALUE: i32 = 0x19;
    pub const CBOR_UNEXPECTED_EOF_IN_ARRAY: i32 = 0x1a;
    pub const CBOR_UNEXPECTED_EOF_IN_MAP: i32 = 0x1b;
    pub const CBOR_INVALID_MAP_KEY: i32 = 0x1c;
    pub const CBOR_DUPLICATE_MAP_KEY: i32 = 0x1d;
    pub const CBOR_STACK_LIMIT_EXCEEDED: i32 = 0x1e;
    pub const CBOR_TRAILING_JUNK: i32 = 0x1f;
    pub const CBOR_MAP_START_EXPECTED: i32 = 0x20;
    pub const CBOR_MAP_STOP_EXPECTED: i32 = 0x21;
    pub const CBOR_ARRAY_START_EXPECTED: i32 = 0x22;
    pub const CBOR_ENVELOPE_SIZE_LIMIT_EXCEEDED: i32 = 0x23;
    /// Message errors are constraints we place on protocol messages coming
    /// from a protocol client; these are checked in crdtp::Dispatchable
    /// (see dispatch.h) as it performs a shallow parse.
    pub const MESSAGE_MUST_BE_AN_OBJECT: i32 = 0x24;
    pub const MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY: i32 = 0x25;
    pub const MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY: i32 = 0x26;
    pub const MESSAGE_MAY_HAVE_STRING_SESSION_ID_PROPERTY: i32 = 0x27;
    pub const MESSAGE_MAY_HAVE_OBJECT_PARAMS_PROPERTY: i32 = 0x28;
    pub const MESSAGE_HAS_UNKNOWN_PROPERTY: i32 = 0x29;
    pub const BINDINGS_MANDATORY_FIELD_MISSING: i32 = 0x30;
    pub const BINDINGS_BOOL_VALUE_EXPECTED: i32 = 0x31;
    pub const BINDINGS_INT32_VALUE_EXPECTED: i32 = 0x32;
    pub const BINDINGS_DOUBLE_VALUE_EXPECTED: i32 = 0x33;
    pub const BINDINGS_STRING_VALUE_EXPECTED: i32 = 0x34;
    pub const BINDINGS_STRING8_VALUE_EXPECTED: i32 = 0x35;
    pub const BINDINGS_BINARY_VALUE_EXPECTED: i32 = 0x36;
    pub const BINDINGS_DICTIONARY_VALUE_EXPECTED: i32 = 0x37;
    pub const BINDINGS_INVALID_BASE64_STRING: i32 = 0x38;
}

/// A status value with position that can be copied. The default status
/// is OK. Usually, error status values should come with a valid position.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Status {
    pub error: Error,
    pub pos: usize,
}

impl Status {
    #[inline]
    pub unsafe fn npos() -> usize { usize::MAX }

    #[inline]
    pub unsafe fn ok(self) -> bool { self.error == error::OK }

    #[inline]
    pub unsafe fn new_Error(error: Error, pos: usize) -> Self { Self { error, pos } }

    #[inline]
    pub unsafe fn new() -> Self { Self { error: error::OK, pos: Self::npos() } }

    #[inline]
    pub unsafe fn IsMessageError(self) -> bool {
        self.error >= error::MESSAGE_MUST_BE_AN_OBJECT && self.error <= error::MESSAGE_HAS_UNKNOWN_PROPERTY
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr<T> {
    pub status_: Status,
    pub value_: T,
}

impl rt::Destroy for StatusOr<unique_ptr_Location> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<unique_ptr_Location>) {
        StatusOr::<unique_ptr_Location>::v8_crdtp_dtor_6a097(this)
    }
}

impl StatusOr<unique_ptr_Location> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_6a097(this: *mut Self) {
        unique_ptr_Location::__Cr_dtor_f66eb(&raw mut (*this).value_);
    }
}

impl rt::Destroy for StatusOr<unique_ptr_PropertyPreview> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<unique_ptr_PropertyPreview>) {
        StatusOr::<unique_ptr_PropertyPreview>::v8_crdtp_dtor_72744(this)
    }
}

impl StatusOr<unique_ptr_PropertyPreview> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_72744(this: *mut Self) {
        unique_ptr_PropertyPreview::__Cr_dtor_1e2b3(&raw mut (*this).value_);
    }
}

impl<T: Copy> StatusOr<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    #[inline]
    pub unsafe fn new(value: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>) -> Self {
        Self { status_: Status::new(), value_: __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new(value) }
    }

    #[inline]
    pub unsafe fn v8_crdtp_new_Status_ref_60d25(status: Status) -> Self {
        Self { status_: status, value_: __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new_157() }
    }

    #[inline]
    pub unsafe fn v8_crdtp_value_88c0d(this: *mut Self) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>> {
        &raw mut (*this).value_
    }
}

impl StatusOr<EnvelopeHeader> {
    #[inline]
    pub unsafe fn new_EnvelopeHeader_ref(value: EnvelopeHeader) -> Self {
        Self { status_: Status::new(), value_: value }
    }

    #[inline]
    pub unsafe fn v8_crdtp_new_Status_ref_ccc29(status: Status) -> Self {
        Self { status_: status, value_: EnvelopeHeader::new() }
    }

    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { (*this).status_.ok() }

    #[inline]
    pub unsafe fn status(this: *const Self) -> *const Status { &raw const (*this).status_ }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut EnvelopeHeader { Self::v8_crdtp_value_83156(this) }

    #[inline]
    pub unsafe fn v8_crdtp_value_83156(this: *mut Self) -> *mut EnvelopeHeader { &raw mut (*this).value_ }
}
