// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/status.cc, third_party/inspector_protocol/crdtp/status.h

use crate::lib::memory::{Call, allocator, default_delete, unique_ptr};
use crate::lib::string::{add_string, add_string_string, string};
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeHeader;
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::{Place as _, Ptr, Text as _};

// =============================================================================
// Status and Error codes
// =============================================================================

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Error {
    OK = 0,
    /// JSON parsing errors; checked when parsing / converting from JSON.
    /// See json.{h,cc}.
    JSON_PARSER_UNPROCESSED_INPUT_REMAINS = 1,
    JSON_PARSER_STACK_LIMIT_EXCEEDED = 2,
    JSON_PARSER_NO_INPUT = 3,
    JSON_PARSER_INVALID_TOKEN = 4,
    JSON_PARSER_INVALID_NUMBER = 5,
    JSON_PARSER_INVALID_STRING = 6,
    JSON_PARSER_UNEXPECTED_ARRAY_END = 7,
    JSON_PARSER_COMMA_OR_ARRAY_END_EXPECTED = 8,
    JSON_PARSER_STRING_LITERAL_EXPECTED = 9,
    JSON_PARSER_COLON_EXPECTED = 0x0a,
    JSON_PARSER_UNEXPECTED_MAP_END = 0x0b,
    JSON_PARSER_COMMA_OR_MAP_END_EXPECTED = 0x0c,
    JSON_PARSER_VALUE_EXPECTED = 0x0d,
    /// CBOR parsing errors; checked when parsing / converting from CBOR.
    CBOR_INVALID_INT32 = 0x0e,
    CBOR_INVALID_DOUBLE = 0x0f,
    CBOR_INVALID_ENVELOPE = 0x10,
    CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH = 0x11,
    CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE = 0x12,
    CBOR_INVALID_STRING8 = 0x13,
    CBOR_INVALID_STRING16 = 0x14,
    CBOR_INVALID_BINARY = 0x15,
    CBOR_UNSUPPORTED_VALUE = 0x16,
    CBOR_UNEXPECTED_EOF_IN_ENVELOPE = 0x17,
    CBOR_INVALID_START_BYTE = 0x18,
    CBOR_UNEXPECTED_EOF_EXPECTED_VALUE = 0x19,
    CBOR_UNEXPECTED_EOF_IN_ARRAY = 0x1a,
    CBOR_UNEXPECTED_EOF_IN_MAP = 0x1b,
    CBOR_INVALID_MAP_KEY = 0x1c,
    CBOR_DUPLICATE_MAP_KEY = 0x1d,
    CBOR_STACK_LIMIT_EXCEEDED = 0x1e,
    CBOR_TRAILING_JUNK = 0x1f,
    CBOR_MAP_START_EXPECTED = 0x20,
    CBOR_MAP_STOP_EXPECTED = 0x21,
    CBOR_ARRAY_START_EXPECTED = 0x22,
    CBOR_ENVELOPE_SIZE_LIMIT_EXCEEDED = 0x23,
    /// Message errors are constraints we place on protocol messages coming
    /// from a protocol client; these are checked in crdtp::Dispatchable
    /// (see dispatch.h) as it performs a shallow parse.
    MESSAGE_MUST_BE_AN_OBJECT = 0x24,
    MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY = 0x25,
    MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY = 0x26,
    MESSAGE_MAY_HAVE_STRING_SESSION_ID_PROPERTY = 0x27,
    MESSAGE_MAY_HAVE_OBJECT_PARAMS_PROPERTY = 0x28,
    MESSAGE_HAS_UNKNOWN_PROPERTY = 0x29,
    BINDINGS_MANDATORY_FIELD_MISSING = 0x30,
    BINDINGS_BOOL_VALUE_EXPECTED = 0x31,
    BINDINGS_INT32_VALUE_EXPECTED = 0x32,
    BINDINGS_DOUBLE_VALUE_EXPECTED = 0x33,
    BINDINGS_STRING_VALUE_EXPECTED = 0x34,
    BINDINGS_STRING8_VALUE_EXPECTED = 0x35,
    BINDINGS_BINARY_VALUE_EXPECTED = 0x36,
    BINDINGS_DICTIONARY_VALUE_EXPECTED = 0x37,
    BINDINGS_INVALID_BASE64_STRING = 0x38,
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
    pub unsafe fn ok(self) -> bool { matches!(self.error, Error::OK) }

    #[inline]
    pub unsafe fn with_error(error: Error, pos: usize) -> Self { Self { error, pos } }

    #[inline]
    pub unsafe fn new() -> Self { Self { error: Error::OK, pos: Self::npos() } }

    #[inline]
    pub unsafe fn is_message_error(self) -> bool {
        self.error as i32 >= Error::MESSAGE_MUST_BE_AN_OBJECT as i32
            && self.error as i32 <= Error::MESSAGE_HAS_UNKNOWN_PROPERTY as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr<T> {
    pub status: Status,
    pub value: T,
}

impl<T: Copy> StatusOr<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        default_delete<T>: Call<T, (), (), ()>,
    {
        self.value.destroy::<(), (), (), ()>();
    }

    #[inline]
    pub unsafe fn new(value: Ptr<unique_ptr<T, default_delete<T>>>) -> Self {
        Self { status: Status::new(), value: unique_ptr::new_move(value) }
    }

    #[inline]
    pub unsafe fn from_status(status: Status) -> Self { Self { status, value: unique_ptr::new() } }

    #[inline]
    pub unsafe fn value_move(&self) -> Ptr<unique_ptr<T, default_delete<T>>> { self.value.p() }
}

impl StatusOr<EnvelopeHeader> {
    #[inline]
    pub unsafe fn new(value: EnvelopeHeader) -> Self { Self { status: Status::new(), value } }

    #[inline]
    pub unsafe fn from_status(status: Status) -> Self { Self { status, value: EnvelopeHeader::new() } }

    #[inline]
    pub unsafe fn ok(&self) -> bool { self.status.ok() }

    #[inline]
    pub unsafe fn status(&self) -> Ptr<Status> { self.status.p() }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<EnvelopeHeader> { self.value() }

    #[inline]
    pub unsafe fn value(&self) -> Ptr<EnvelopeHeader> { self.value.p() }
}

impl<T: Copy> rt::Destroy for StatusOr<unique_ptr<T, default_delete<T>>>
where
    default_delete<T>: Call<T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<unique_ptr<T, default_delete<T>>>) {
        StatusOr::<unique_ptr<T, default_delete<T>>>::destroy(&*this)
    }
}

impl Status {
    // =============================================================================
    // Status and Error codes
    // =============================================================================

    /// Returns 7 bit US-ASCII string, either "OK" or an error message without
    /// position.
    pub unsafe fn message(&self, ret: Ptr<string>) {
        match self.error {
            Error::OK => {
                *ret.m() = string::with_value(c"OK".p(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_UNPROCESSED_INPUT_REMAINS => {
                *ret.m() = string::with_value(c"JSON: unprocessed input remains".p(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_STACK_LIMIT_EXCEEDED => {
                *ret.m() = string::with_value(c"JSON: stack limit exceeded".p(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_NO_INPUT => {
                *ret.m() = string::with_value(c"JSON: no input".p(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_INVALID_TOKEN => {
                *ret.m() = string::with_value(c"JSON: invalid token".p(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_INVALID_NUMBER => {
                *ret.m() = string::with_value(c"JSON: invalid number".p(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_INVALID_STRING => {
                *ret.m() = string::with_value(c"JSON: invalid string".p(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_UNEXPECTED_ARRAY_END => {
                *ret.m() = string::with_value(c"JSON: unexpected array end".p(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_COMMA_OR_ARRAY_END_EXPECTED => {
                *ret.m() = string::with_value(c"JSON: comma or array end expected".p(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_STRING_LITERAL_EXPECTED => {
                *ret.m() = string::with_value(c"JSON: string literal expected".p(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_COLON_EXPECTED => {
                *ret.m() = string::with_value(c"JSON: colon expected".p(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_UNEXPECTED_MAP_END => {
                *ret.m() = string::with_value(c"JSON: unexpected map end".p(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_COMMA_OR_MAP_END_EXPECTED => {
                *ret.m() = string::with_value(c"JSON: comma or map end expected".p(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_VALUE_EXPECTED => {
                *ret.m() = string::with_value(c"JSON: value expected".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_INVALID_INT32 => {
                *ret.m() = string::with_value(c"CBOR: invalid int32".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_INVALID_DOUBLE => {
                *ret.m() = string::with_value(c"CBOR: invalid double".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_INVALID_ENVELOPE => {
                *ret.m() = string::with_value(c"CBOR: invalid envelope".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH => {
                *ret.m() =
                    string::with_value(c"CBOR: envelope contents length mismatch".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE => {
                *ret.m() =
                    string::with_value(c"CBOR: map or array expected in envelope".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_INVALID_STRING8 => {
                *ret.m() = string::with_value(c"CBOR: invalid string8".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_INVALID_STRING16 => {
                *ret.m() = string::with_value(c"CBOR: invalid string16".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_INVALID_BINARY => {
                *ret.m() = string::with_value(c"CBOR: invalid binary".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_UNSUPPORTED_VALUE => {
                *ret.m() = string::with_value(c"CBOR: unsupported value".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE => {
                *ret.m() = string::with_value(c"CBOR: unexpected EOF reading envelope".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_INVALID_START_BYTE => {
                *ret.m() = string::with_value(c"CBOR: invalid start byte".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_UNEXPECTED_EOF_EXPECTED_VALUE => {
                *ret.m() = string::with_value(c"CBOR: unexpected EOF expected value".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_UNEXPECTED_EOF_IN_ARRAY => {
                *ret.m() = string::with_value(c"CBOR: unexpected EOF in array".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_UNEXPECTED_EOF_IN_MAP => {
                *ret.m() = string::with_value(c"CBOR: unexpected EOF in map".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_INVALID_MAP_KEY => {
                *ret.m() = string::with_value(c"CBOR: invalid map key".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_DUPLICATE_MAP_KEY => {
                *ret.m() = string::with_value(c"CBOR: duplicate map key".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_STACK_LIMIT_EXCEEDED => {
                *ret.m() = string::with_value(c"CBOR: stack limit exceeded".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_TRAILING_JUNK => {
                *ret.m() = string::with_value(c"CBOR: trailing junk".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_MAP_START_EXPECTED => {
                *ret.m() = string::with_value(c"CBOR: map start expected".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_MAP_STOP_EXPECTED => {
                *ret.m() = string::with_value(c"CBOR: map stop expected".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_ARRAY_START_EXPECTED => {
                *ret.m() = string::with_value(c"CBOR: array start expected".p(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_ENVELOPE_SIZE_LIMIT_EXCEEDED => {
                *ret.m() = string::with_value(c"CBOR: envelope size limit exceeded".p(), rt::zeroed!(allocator<i8>));
            }
            Error::MESSAGE_MUST_BE_AN_OBJECT => {
                *ret.m() = string::with_value(c"Message must be an object".p(), rt::zeroed!(allocator<i8>));
            }
            Error::MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY => {
                *ret.m() =
                    string::with_value(c"Message must have integer 'id' property".p(), rt::zeroed!(allocator<i8>));
            }
            Error::MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY => {
                *ret.m() =
                    string::with_value(c"Message must have string 'method' property".p(), rt::zeroed!(allocator<i8>));
            }
            Error::MESSAGE_MAY_HAVE_STRING_SESSION_ID_PROPERTY => {
                *ret.m() =
                    string::with_value(c"Message may have string 'sessionId' property".p(), rt::zeroed!(allocator<i8>));
            }
            Error::MESSAGE_MAY_HAVE_OBJECT_PARAMS_PROPERTY => {
                *ret.m() =
                    string::with_value(c"Message may have object 'params' property".p(), rt::zeroed!(allocator<i8>));
            }
            Error::MESSAGE_HAS_UNKNOWN_PROPERTY => {
                *ret.m() = string::with_value(
                    c"Message has property other than 'id', 'method', 'sessionId', 'params'".p(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::BINDINGS_MANDATORY_FIELD_MISSING => {
                *ret.m() = string::with_value(c"BINDINGS: mandatory field missing".p(), rt::zeroed!(allocator<i8>));
            }
            Error::BINDINGS_BOOL_VALUE_EXPECTED => {
                *ret.m() = string::with_value(c"BINDINGS: bool value expected".p(), rt::zeroed!(allocator<i8>));
            }
            Error::BINDINGS_INT32_VALUE_EXPECTED => {
                *ret.m() = string::with_value(c"BINDINGS: int32 value expected".p(), rt::zeroed!(allocator<i8>));
            }
            Error::BINDINGS_DOUBLE_VALUE_EXPECTED => {
                *ret.m() = string::with_value(c"BINDINGS: double value expected".p(), rt::zeroed!(allocator<i8>));
            }
            Error::BINDINGS_STRING_VALUE_EXPECTED => {
                *ret.m() = string::with_value(c"BINDINGS: string value expected".p(), rt::zeroed!(allocator<i8>));
            }
            Error::BINDINGS_STRING8_VALUE_EXPECTED => {
                *ret.m() = string::with_value(c"BINDINGS: string8 value expected".p(), rt::zeroed!(allocator<i8>));
            }
            Error::BINDINGS_BINARY_VALUE_EXPECTED => {
                *ret.m() = string::with_value(c"BINDINGS: binary value expected".p(), rt::zeroed!(allocator<i8>));
            }
            Error::BINDINGS_DICTIONARY_VALUE_EXPECTED => {
                *ret.m() = string::with_value(c"BINDINGS: dictionary value expected".p(), rt::zeroed!(allocator<i8>));
            }
            Error::BINDINGS_INVALID_BASE64_STRING => {
                *ret.m() = string::with_value(c"BINDINGS: invalid base64 string".p(), rt::zeroed!(allocator<i8>));
            }
        }
    }

    /// Returns a 7 bit US-ASCII string, either "OK" or an error message that
    /// includes the position.
    pub unsafe fn to_ascii_string(&self, ret: Ptr<string>) {
        if self.ok() {
            *ret.m() = string::with_value(c"OK".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        rt::object!(string, t = self.message());
        rt::object!(string, t_2 = add_string(t, c" at position ".p()));
        rt::temp!(t_3, string);
        add_string_string(ret, t_2, {
            to_string_usize(t_3.p().raw(), self.pos);
            t_3.live()
        });
    }
}
