// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/status.cc, third_party/inspector_protocol/crdtp/status.h

use crate::lib::memory::{Reset, allocator, default_delete, unique_ptr};
use crate::lib::string::{add_move_move, add_move_str, basic_string};
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeHeader;
use crate::third_party::libc__::src::src::string::to_string_usize;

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
    pub unsafe fn destroy(this: *mut Self)
    where
        unique_ptr<T, default_delete<T>>: Reset<T, (), (), ()>,
    {
        unique_ptr::<T, default_delete<T>>::destroy::<(), (), ()>(&raw mut (*this).value);
    }

    #[inline]
    pub unsafe fn new(value: *mut unique_ptr<T, default_delete<T>>) -> Self {
        Self { status: Status::new(), value: unique_ptr::<T, default_delete<T>>::new_move(value) }
    }

    #[inline]
    pub unsafe fn from_status(status: Status) -> Self {
        Self { status, value: unique_ptr::<T, default_delete<T>>::new() }
    }

    #[inline]
    pub unsafe fn value_2(this: *mut Self) -> *mut unique_ptr<T, default_delete<T>> { &raw mut (*this).value }
}

impl StatusOr<EnvelopeHeader> {
    #[inline]
    pub unsafe fn from_envelope_header(value: EnvelopeHeader) -> Self { Self { status: Status::new(), value } }

    #[inline]
    pub unsafe fn from_status_envelope_header(status: Status) -> Self { Self { status, value: EnvelopeHeader::new() } }

    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { (*this).status.ok() }

    #[inline]
    pub unsafe fn status(this: *const Self) -> *const Status { &raw const (*this).status }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut EnvelopeHeader { Self::value(this) }

    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut EnvelopeHeader { &raw mut (*this).value }
}

impl<T: Copy> rt::Destroy for StatusOr<unique_ptr<T, default_delete<T>>>
where
    unique_ptr<T, default_delete<T>>: Reset<T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<unique_ptr<T, default_delete<T>>>) {
        StatusOr::<unique_ptr<T, default_delete<T>>>::destroy(this)
    }
}

impl Status {
    // =============================================================================
    // Status and Error codes
    // =============================================================================

    /// Returns 7 bit US-ASCII string, either "OK" or an error message without
    /// position.
    pub unsafe fn message(ret: *mut basic_string<i8>, this: *const Self) {
        match (*this).error {
            Error::OK => {
                <basic_string<i8>>::construct_with_s(ret, c"OK".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_UNPROCESSED_INPUT_REMAINS => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"JSON: unprocessed input remains".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::JSON_PARSER_STACK_LIMIT_EXCEEDED => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"JSON: stack limit exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::JSON_PARSER_NO_INPUT => {
                <basic_string<i8>>::construct_with_s(ret, c"JSON: no input".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_INVALID_TOKEN => {
                <basic_string<i8>>::construct_with_s(ret, c"JSON: invalid token".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_INVALID_NUMBER => {
                <basic_string<i8>>::construct_with_s(ret, c"JSON: invalid number".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_INVALID_STRING => {
                <basic_string<i8>>::construct_with_s(ret, c"JSON: invalid string".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_UNEXPECTED_ARRAY_END => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"JSON: unexpected array end".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::JSON_PARSER_COMMA_OR_ARRAY_END_EXPECTED => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"JSON: comma or array end expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::JSON_PARSER_STRING_LITERAL_EXPECTED => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"JSON: string literal expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::JSON_PARSER_COLON_EXPECTED => {
                <basic_string<i8>>::construct_with_s(ret, c"JSON: colon expected".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            Error::JSON_PARSER_UNEXPECTED_MAP_END => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"JSON: unexpected map end".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::JSON_PARSER_COMMA_OR_MAP_END_EXPECTED => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"JSON: comma or map end expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::JSON_PARSER_VALUE_EXPECTED => {
                <basic_string<i8>>::construct_with_s(ret, c"JSON: value expected".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_INVALID_INT32 => {
                <basic_string<i8>>::construct_with_s(ret, c"CBOR: invalid int32".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_INVALID_DOUBLE => {
                <basic_string<i8>>::construct_with_s(ret, c"CBOR: invalid double".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_INVALID_ENVELOPE => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: invalid envelope".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: envelope contents length mismatch".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: map or array expected in envelope".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_INVALID_STRING8 => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: invalid string8".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_INVALID_STRING16 => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: invalid string16".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_INVALID_BINARY => {
                <basic_string<i8>>::construct_with_s(ret, c"CBOR: invalid binary".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_UNSUPPORTED_VALUE => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: unsupported value".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: unexpected EOF reading envelope".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_INVALID_START_BYTE => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: invalid start byte".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_UNEXPECTED_EOF_EXPECTED_VALUE => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: unexpected EOF expected value".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_UNEXPECTED_EOF_IN_ARRAY => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: unexpected EOF in array".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_UNEXPECTED_EOF_IN_MAP => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: unexpected EOF in map".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_INVALID_MAP_KEY => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: invalid map key".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_DUPLICATE_MAP_KEY => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: duplicate map key".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_STACK_LIMIT_EXCEEDED => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: stack limit exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_TRAILING_JUNK => {
                <basic_string<i8>>::construct_with_s(ret, c"CBOR: trailing junk".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            Error::CBOR_MAP_START_EXPECTED => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: map start expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_MAP_STOP_EXPECTED => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: map stop expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_ARRAY_START_EXPECTED => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: array start expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::CBOR_ENVELOPE_SIZE_LIMIT_EXCEEDED => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"CBOR: envelope size limit exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::MESSAGE_MUST_BE_AN_OBJECT => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"Message must be an object".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"Message must have integer 'id' property".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"Message must have string 'method' property".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::MESSAGE_MAY_HAVE_STRING_SESSION_ID_PROPERTY => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"Message may have string 'sessionId' property".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::MESSAGE_MAY_HAVE_OBJECT_PARAMS_PROPERTY => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"Message may have object 'params' property".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::MESSAGE_HAS_UNKNOWN_PROPERTY => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"Message has property other than 'id', 'method', 'sessionId', 'params'".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::BINDINGS_MANDATORY_FIELD_MISSING => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"BINDINGS: mandatory field missing".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::BINDINGS_BOOL_VALUE_EXPECTED => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"BINDINGS: bool value expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::BINDINGS_INT32_VALUE_EXPECTED => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"BINDINGS: int32 value expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::BINDINGS_DOUBLE_VALUE_EXPECTED => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"BINDINGS: double value expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::BINDINGS_STRING_VALUE_EXPECTED => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"BINDINGS: string value expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::BINDINGS_STRING8_VALUE_EXPECTED => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"BINDINGS: string8 value expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::BINDINGS_BINARY_VALUE_EXPECTED => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"BINDINGS: binary value expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::BINDINGS_DICTIONARY_VALUE_EXPECTED => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"BINDINGS: dictionary value expected".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
            Error::BINDINGS_INVALID_BASE64_STRING => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    c"BINDINGS: invalid base64 string".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
            }
        }
    }

    /// Returns a 7 bit US-ASCII string, either "OK" or an error message that
    /// includes the position.
    pub unsafe fn to_ascii_string(ret: *mut basic_string<i8>, this: *const Self) {
        if (*this).ok() {
            <basic_string<i8>>::construct_with_s(ret, c"OK".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            add_move_str(
                t_2.p(),
                {
                    Self::message(t.p(), this);
                    t.live()
                },
                c" at position ".as_ptr(),
            );
            add_move_move(ret, t_2.live(), {
                to_string_usize(t_3.p(), (*this).pos);
                t_3.live()
            });
        }
    }
}
