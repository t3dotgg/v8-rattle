// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/cbor.cc, third_party/inspector_protocol/crdtp/cbor.h

use crate::include::v8_maybe::New;
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::span::span;
use crate::lib::vector::vector;
use crate::third_party::inspector_protocol::crdtp::parser_handler::ParserHandler;
use crate::third_party::inspector_protocol::crdtp::span::{span_equals, span_from_vector};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status, StatusOr};

// =============================================================================
// cbor::EnvelopeEncoder - for wrapping submessages
// =============================================================================

/// An envelope indicates the byte length of a wrapped item.
/// We use this for maps and array, which allows the decoder
/// to skip such (nested) values whole sale.
/// It's implemented as a CBOR tag (major type 6) with additional
/// info = 24, followed by a byte string with a 32 bit length value;
/// so the maximal structure that we can wrap is 2^32 bits long.
/// See also: https://tools.ietf.org/html/rfc7049#section-2.4.4.1
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeEncoder {
    pub byte_size_pos: usize,
}

impl EnvelopeEncoder {
    #[inline]
    pub unsafe fn new() -> Self { Self { byte_size_pos: 0 } }
}

rt::forward!(EnvelopeEncoder as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeader {
    pub header_size: usize,
    pub content_size: usize,
}

impl EnvelopeHeader {
    #[inline]
    pub unsafe fn new() -> Self { Self { header_size: 0, content_size: 0 } }

    #[inline]
    pub unsafe fn header_size(self) -> usize { self.header_size }

    #[inline]
    pub unsafe fn content_size(self) -> usize { self.content_size }

    #[inline]
    pub unsafe fn outer_size(self) -> usize { self.header_size.wrapping_add(self.content_size) }

    #[inline]
    pub unsafe fn with_header_size(header_size: usize, content_size: usize) -> Self {
        Self { header_size, content_size }
    }
}

// =============================================================================
// cbor::CBORTokenizer - for parsing individual CBOR items
// =============================================================================

/// Tags for the tokens within a CBOR message that CBORTokenizer understands.
/// Note that this is not the same terminology as the CBOR spec (RFC 7049),
/// but rather, our adaptation. For instance, we lump unsigned and signed
/// major type into INT32 here (and disallow values outside the int32_t range).
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CBORTokenTag {
    /// Encountered an error in the structure of the message. Consult
    /// status() for details.
    ERROR_VALUE,
    /// Booleans and NULL.
    TRUE_VALUE,
    FALSE_VALUE,
    NULL_VALUE,
    /// An int32_t (signed 32 bit integer).
    INT32,
    /// A double (64 bit floating point).
    DOUBLE,
    /// A UTF8 string.
    STRING8,
    /// A UTF16 string.
    STRING16,
    /// A binary string.
    BINARY,
    /// Starts an indefinite length map; after the map start we expect
    /// alternating keys and values, followed by STOP.
    MAP_START,
    /// Starts an indefinite length array; after the array start we
    /// expect values, followed by STOP.
    ARRAY_START,
    /// Ends a map or an array.
    STOP,
    /// An envelope indicator, wrapping a map or array.
    /// Internally this carries the byte length of the wrapped
    /// map or array. While CBORTokenizer::Next() will read / skip the entire
    /// envelope, CBORTokenizer::enter_envelope() reads the tokens
    /// inside of it.
    ENVELOPE,
    /// We've reached the end there is nothing else to read.
    DONE,
}

/// The major types from RFC 7049 Section 2.1.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MajorType {
    UNSIGNED = 0,
    NEGATIVE = 1,
    BYTE_STRING = 2,
    STRING = 3,
    ARRAY = 4,
    MAP = 5,
    TAG = 6,
    SIMPLE_VALUE = 7,
}

impl MajorType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::UNSIGNED as i32 || number > Self::SIMPLE_VALUE as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// CBORTokenizer segments a CBOR message, presenting the tokens therein as
/// numbers, strings, etc. This is not a complete CBOR parser, but makes it much
/// easier to implement one (e.g. parse_cbor, above). It can also be used to parse
/// messages partially.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CBORTokenizer {
    pub bytes: span<u8, *const u8>,
    pub token_tag: CBORTokenTag,
    pub status: Status,
    pub token_byte_length: usize,
    pub token_start_type: MajorType,
    pub token_start_internal_value: usize,
    pub envelope_header: EnvelopeHeader,
}

impl rt::Destroy for CBORTokenizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut CBORTokenizer) { CBORTokenizer::destroy(this) }
}

/// Indicates the number of bits the "initial byte" needs to be shifted to the
/// right after applying |MAJOR_TYPE_MASK| to produce the major type in the
/// lowermost bits.
pub const MAJOR_TYPE_BIT_SHIFT: u8 = 5;

/// Mask selecting the low-order 5 bits of the "initial byte", which is where
/// the additional information is encoded.
pub const ADDITIONAL_INFORMATION_MASK: u8 = 0x1f;

/// Mask selecting the high-order 3 bits of the "initial byte", which indicates
/// the major type of the encoded value.
pub const MAJOR_TYPE_MASK: u8 = 0xe0;

/// Indicates the integer is in the following byte.
pub const ADDITIONAL_INFORMATION1_BYTE: u8 = 24;

/// Indicates the integer is in the next 2 bytes.
pub const ADDITIONAL_INFORMATION2_BYTES: u8 = 25;

/// Indicates the integer is in the next 4 bytes.
pub const ADDITIONAL_INFORMATION4_BYTES: u8 = 26;

/// Indicates the integer is in the next 8 bytes.
pub const ADDITIONAL_INFORMATION8_BYTES: u8 = 27;

/// Encodes the initial byte, consisting of the |type| in the first 3 bits
/// followed by 5 bits of |additional_info|.
#[inline]
pub unsafe fn encode_initial_byte(type_: MajorType, additional_info: u8) -> u8 {
    ((type_ as u8 as i32) << MAJOR_TYPE_BIT_SHIFT) as u8 | (additional_info & ADDITIONAL_INFORMATION_MASK)
}

/// TAG 24 indicates that what follows is a byte string which is
/// encoded in CBOR format. We use this as a wrapper for
/// maps and arrays, allowing us to skip them, because the
/// byte string carries its size (byte length).
/// https://tools.ietf.org/html/rfc7049#section-2.4.4.1
pub const INITIAL_BYTE_FOR_ENVELOPE: u8 = ((MajorType::TAG as u8 as i32) << MAJOR_TYPE_BIT_SHIFT as i32) as u8
    | (ADDITIONAL_INFORMATION1_BYTE & ADDITIONAL_INFORMATION_MASK);

/// The standalone byte for "envelope" tag, to follow INITIAL_BYTE_FOR_ENVELOPE
/// in the correct implementation, as it is above in-tag value max (which is
/// also, confusingly, 24). See EnvelopeHeader::Parse() for more.
pub const CBOR_ENVELOPE_TAG: u8 = 24;

/// The initial byte for a byte string with at most 2^32 bytes
/// of payload. This is used for envelope encoding, even if
/// the byte string is shorter.
pub const INITIAL_BYTE_FOR32_BIT_LENGTH_BYTE_STRING: u8 =
    ((MajorType::BYTE_STRING as u8 as i32) << MAJOR_TYPE_BIT_SHIFT as i32) as u8 | (26 & ADDITIONAL_INFORMATION_MASK);

/// See RFC 7049 Section 2.2.1, indefinite length arrays / maps have additional
/// info = 31.
pub const INITIAL_BYTE_INDEFINITE_LENGTH_ARRAY: u8 =
    ((MajorType::ARRAY as u8 as i32) << MAJOR_TYPE_BIT_SHIFT as i32) as u8 | (31 & ADDITIONAL_INFORMATION_MASK);

pub const INITIAL_BYTE_INDEFINITE_LENGTH_MAP: u8 =
    ((MajorType::MAP as u8 as i32) << MAJOR_TYPE_BIT_SHIFT as i32) as u8 | (31 & ADDITIONAL_INFORMATION_MASK);

/// See RFC 7049 Section 2.3, Table 1; this is used for finishing indefinite
/// length maps / arrays.
pub const STOP_BYTE: u8 =
    ((MajorType::SIMPLE_VALUE as u8 as i32) << MAJOR_TYPE_BIT_SHIFT as i32) as u8 | (31 & ADDITIONAL_INFORMATION_MASK);

/// See RFC 7049 Section 2.3, Table 2.
pub const ENCODED_TRUE: u8 =
    ((MajorType::SIMPLE_VALUE as u8 as i32) << MAJOR_TYPE_BIT_SHIFT as i32) as u8 | (21 & ADDITIONAL_INFORMATION_MASK);

pub const ENCODED_FALSE: u8 =
    ((MajorType::SIMPLE_VALUE as u8 as i32) << MAJOR_TYPE_BIT_SHIFT as i32) as u8 | (20 & ADDITIONAL_INFORMATION_MASK);

pub const ENCODED_NULL: u8 =
    ((MajorType::SIMPLE_VALUE as u8 as i32) << MAJOR_TYPE_BIT_SHIFT as i32) as u8 | (22 & ADDITIONAL_INFORMATION_MASK);

pub const INITIAL_BYTE_FOR_DOUBLE: u8 =
    ((MajorType::SIMPLE_VALUE as u8 as i32) << MAJOR_TYPE_BIT_SHIFT as i32) as u8 | (27 & ADDITIONAL_INFORMATION_MASK);

/// See RFC 7049 Table 3 and Section 2.4.4.2. This is used as a prefix for
/// arbitrary binary data encoded as BYTE_STRING.
pub const EXPECTED_CONVERSION_TO_BASE64_TAG: u8 =
    ((MajorType::TAG as u8 as i32) << MAJOR_TYPE_BIT_SHIFT as i32) as u8 | (22 & ADDITIONAL_INFORMATION_MASK);

/// Writes the bytes for |v| to |out|, starting with the most significant byte.
/// See also: https://commandcenter.blogspot.com/2012/04/byte-order-fallacy.html
pub unsafe fn write_bytes_most_significant_byte_first_u32(v: u32, out: *mut vector<u8, allocator<u8>>) {
    let mut shift_bytes = (size_of::<u32>() - 1) as i32;
    while shift_bytes >= 0 {
        vector::<u8, allocator<u8>>::push_back_move_3(
            out,
            (0xff & v.wrapping_shr(shift_bytes.wrapping_mul(8) as u32)) as u8,
        );
        shift_bytes -= 1;
    }
}

pub unsafe fn write_bytes_most_significant_byte_first_usize(v: usize, out: *mut vector<u8, allocator<u8>>) {
    let mut shift_bytes = (size_of::<usize>() - 1) as i32;
    while shift_bytes >= 0 {
        vector::<u8, allocator<u8>>::push_back_move_3(
            out,
            (0xff & v.wrapping_shr(shift_bytes.wrapping_mul(8) as u32)) as u8,
        );
        shift_bytes -= 1;
    }
}

pub unsafe fn write_bytes_most_significant_byte_first_u16(v: u16, out: *mut vector<u8, allocator<u8>>) {
    let mut shift_bytes = (size_of::<u16>() - 1) as i32;
    while shift_bytes >= 0 {
        vector::<u8, allocator<u8>>::push_back_move_3(
            out,
            (0xff & (v as i32).wrapping_shr(shift_bytes.wrapping_mul(8) as u32)) as u8,
        );
        shift_bytes -= 1;
    }
}

/// Extracts sizeof(T) bytes from |in| to extract a value of type T
/// (e.g. uint64_t, uint32_t, ...), most significant byte first.
/// See also: https://commandcenter.blogspot.com/2012/04/byte-order-fallacy.html
pub unsafe fn read_bytes_most_significant_byte_first_u8(in_: span<u8, *const u8>) -> u8 {
    let mut result: u8 = 0;
    for shift_bytes in 0..size_of::<u8>() {
        result |= ((*in_.index(size_of::<u8>() - 1 - shift_bytes) as i32) << (shift_bytes * 8)) as u8;
    }
    result
}

pub unsafe fn read_bytes_most_significant_byte_first_u32(in_: span<u8, *const u8>) -> u32 {
    let mut result: u32 = 0;
    for shift_bytes in 0..size_of::<u32>() {
        result |= (*in_.index(size_of::<u32>() - 1 - shift_bytes) as u32) << (shift_bytes * 8);
    }
    result
}

pub unsafe fn read_bytes_most_significant_byte_first_usize(in_: span<u8, *const u8>) -> usize {
    let mut result: usize = 0;
    for shift_bytes in 0..size_of::<usize>() {
        result |= (*in_.index(size_of::<usize>() - 1 - shift_bytes) as usize) << (shift_bytes * 8);
    }
    result
}

pub unsafe fn read_bytes_most_significant_byte_first_u16(in_: span<u8, *const u8>) -> u16 {
    let mut result: u16 = 0;
    for shift_bytes in 0..size_of::<u16>() {
        result |= ((*in_.index(size_of::<u16>() - 1 - shift_bytes) as i32) << (shift_bytes * 8)) as u16;
    }
    result
}

/// Reads the start of a token with definitive size from |bytes|.
/// |type| is the major type as specified in RFC 7049 Section 2.1.
/// |value| is the payload (e.g. for MajorType::UNSIGNED) or is the size
/// (e.g. for BYTE_STRING).
/// If successful, returns the number of bytes read. Otherwise returns 0.
pub unsafe fn read_token_start(bytes: span<u8, *const u8>, type_: *mut MajorType, value: *mut usize) -> usize {
    if bytes.empty() {
        return 0;
    }
    let initial_byte = *bytes.index(0);
    *type_ = MajorType::from_raw((initial_byte & MAJOR_TYPE_MASK) as i32 >> MAJOR_TYPE_BIT_SHIFT);
    let additional_information = initial_byte & ADDITIONAL_INFORMATION_MASK;
    if additional_information < 24 {
        // Values 0-23 are encoded directly into the additional info of the
        // initial byte.
        *value = additional_information as usize;
        return 1;
    }
    if additional_information == ADDITIONAL_INFORMATION1_BYTE {
        // Values 24-255 are encoded with one initial byte, followed by the value.
        if bytes.size() < 2 {
            return 0;
        }
        *value = read_bytes_most_significant_byte_first_u8(bytes.subspan(1, DYNAMIC_EXTENT)) as usize;
        return 2;
    }
    if additional_information == ADDITIONAL_INFORMATION2_BYTES {
        // Values 256-65535: 1 initial byte + 2 bytes payload.
        if bytes.size() < 1 + size_of::<u16>() {
            return 0;
        }
        *value = read_bytes_most_significant_byte_first_u16(bytes.subspan(1, DYNAMIC_EXTENT)) as usize;
        return 3;
    }
    if additional_information == ADDITIONAL_INFORMATION4_BYTES {
        // 32 bit uint: 1 initial byte + 4 bytes payload.
        if bytes.size() < 1 + size_of::<u32>() {
            return 0;
        }
        *value = read_bytes_most_significant_byte_first_u32(bytes.subspan(1, DYNAMIC_EXTENT)) as usize;
        return 5;
    }
    if additional_information == ADDITIONAL_INFORMATION8_BYTES {
        // 64 bit uint: 1 initial byte + 8 bytes payload.
        if bytes.size() < 1 + size_of::<usize>() {
            return 0;
        }
        *value = read_bytes_most_significant_byte_first_usize(bytes.subspan(1, DYNAMIC_EXTENT));
        return 9;
    }
    0
}

/// Writes the start of a token with |type|. The |value| may indicate the size,
/// or it may be the payload if the value is an unsigned integer.
pub unsafe fn write_token_start(type_: MajorType, value: usize, encoded: *mut vector<u8, allocator<u8>>) {
    if value < 24 {
        // Values 0-23 are encoded directly into the additional info of the
        // initial byte.
        vector::<u8, allocator<u8>>::push_back_move_3(
            encoded,
            encode_initial_byte(type_, /* additional_info= */ value as u8),
        );
        return;
    }
    if value <= u8::MAX as usize {
        // Values 24-255 are encoded with one initial byte, followed by the value.
        vector::<u8, allocator<u8>>::push_back_move_3(
            encoded,
            encode_initial_byte(type_, ADDITIONAL_INFORMATION1_BYTE),
        );
        vector::<u8, allocator<u8>>::push_back_move_3(encoded, value as u8);
        return;
    }
    if value <= u16::MAX as usize {
        // Values 256-65535: 1 initial byte + 2 bytes payload.
        vector::<u8, allocator<u8>>::push_back_move_3(
            encoded,
            encode_initial_byte(type_, ADDITIONAL_INFORMATION2_BYTES),
        );
        write_bytes_most_significant_byte_first_u16(value as u16, encoded);
        return;
    }
    if value <= u32::MAX as usize {
        // 32 bit uint: 1 initial byte + 4 bytes payload.
        vector::<u8, allocator<u8>>::push_back_move_3(
            encoded,
            encode_initial_byte(type_, ADDITIONAL_INFORMATION4_BYTES),
        );
        write_bytes_most_significant_byte_first_u32(value as u32, encoded);
        return;
    }
    // 64 bit uint: 1 initial byte + 8 bytes payload.
    vector::<u8, allocator<u8>>::push_back_move_3(encoded, encode_initial_byte(type_, ADDITIONAL_INFORMATION8_BYTES));
    write_bytes_most_significant_byte_first_usize(value, encoded);
}

// The binary encoding for the inspector protocol follows the CBOR specification
// (RFC 7049). Additional constraints:
// - Only indefinite length maps and arrays are supported.
// - Maps and arrays are wrapped with an envelope, that is, a
//   CBOR tag with value 24 followed by a byte string specifying
//   the byte length of the enclosed map / array. The byte string
//   must use a 32 bit wide length.
// - At the top level, a message must be an indefinite length map
//   wrapped by an envelope.
// - Maximal size for messages is 2^32 (4 GB).
// - For scalars, we support only the int32_t range, encoded as
//   UNSIGNED/NEGATIVE (major types 0 / 1).
// - UTF16 strings, including with unbalanced surrogate pairs, are encoded
//   as CBOR BYTE_STRING (major type 2). For such strings, the number of
//   bytes encoded must be even.
// - UTF8 strings (major type 3) are supported.
// - 7 bit US-ASCII strings must always be encoded as UTF8 strings, never
//   as UTF16 strings.
// - Arbitrary byte arrays, in the inspector protocol called 'binary',
//   are encoded as BYTE_STRING (major type 2), prefixed with a byte
//   indicating base64 when rendered as JSON.

// =============================================================================
// Detecting CBOR content
// =============================================================================

// =============================================================================
// Detecting CBOR content
// =============================================================================

/// Checks whether |msg| is a cbor message.
pub unsafe fn is_cbor_message(msg: span<u8, *const u8>) -> bool {
    msg.size() >= 4
        && *msg.index(0) == INITIAL_BYTE_FOR_ENVELOPE
        && (*msg.index(1) == INITIAL_BYTE_FOR32_BIT_LENGTH_BYTE_STRING
            || (*msg.index(1) == CBOR_ENVELOPE_TAG && *msg.index(2) == INITIAL_BYTE_FOR32_BIT_LENGTH_BYTE_STRING))
}

/// Performs a leightweight check of |msg|.
/// Disallows:
/// - Empty message
/// - Not starting with the two bytes 0xd8, 0x5a
/// - Empty envelope (all length bytes are 0)
/// - Not starting with a map after the envelope stanza
/// DevTools messages should pass this check.
pub unsafe fn check_cbor_message(msg: span<u8, *const u8>) -> Status {
    if msg.empty() {
        return Status::with_error(Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 0);
    }
    if *msg.index(0) != INITIAL_BYTE_FOR_ENVELOPE {
        return Status::with_error(Error::CBOR_INVALID_START_BYTE, 0);
    }
    let mut status_or_header = EnvelopeHeader::parse(msg);
    if !StatusOr::<EnvelopeHeader>::ok(&raw const status_or_header) {
        return *StatusOr::<EnvelopeHeader>::status(&raw const status_or_header);
    }
    let pos = (*StatusOr::<EnvelopeHeader>::deref(&raw mut status_or_header)).header_size();
    if *msg.index(pos) != encode_indefinite_length_map_start() {
        return Status::with_error(Error::CBOR_MAP_START_EXPECTED, pos);
    }
    Status::new()
}

// =============================================================================
// Encoding individual CBOR items
// =============================================================================

// =============================================================================
// Encoding invidiual CBOR items
// =============================================================================

/// Some constants for CBOR tokens that only take a single byte on the wire.
pub unsafe fn encode_true() -> u8 { ENCODED_TRUE }

pub unsafe fn encode_false() -> u8 { ENCODED_FALSE }

pub unsafe fn encode_null() -> u8 { ENCODED_NULL }

pub unsafe fn encode_indefinite_length_array_start() -> u8 { INITIAL_BYTE_INDEFINITE_LENGTH_ARRAY }

pub unsafe fn encode_indefinite_length_map_start() -> u8 { INITIAL_BYTE_INDEFINITE_LENGTH_MAP }

pub unsafe fn encode_stop() -> u8 { STOP_BYTE }

/// Encodes |value| as |UNSIGNED| (major type 0) iff >= 0, or |NEGATIVE|
/// (major type 1) iff < 0.
pub unsafe fn encode_int32(value: i32, out: *mut vector<u8, allocator<u8>>) {
    if value >= 0 {
        write_token_start(MajorType::UNSIGNED, value as usize, out);
    } else {
        let representation = -(value + 1) as usize;
        write_token_start(MajorType::NEGATIVE, representation, out);
    }
}

/// Encodes a UTF16 string as a BYTE_STRING (major type 2). Each utf16
/// character in |in| is emitted with most significant byte first,
/// appending to |out|.
pub unsafe fn encode_string16(in_: span<u16, *const u16>, out: *mut vector<u8, allocator<u8>>) {
    let byte_length = in_.size_bytes();
    write_token_start(MajorType::BYTE_STRING, byte_length, out);
    // When emitting UTF16 characters, we always write the least significant byte
    // first; this is because it's the native representation for X86.
    // TODO(johannes): Implement a more efficient thing here later, e.g.
    // casting *iff* the machine has this byte order.
    // The wire format for UTF16 chars will probably remain the same
    // (least significant byte first) since this way we can have
    // golden files, unittests, etc. that port easily and universally.
    // See also:
    // https://commandcenter.blogspot.com/2012/04/byte-order-fallacy.html
    for two_bytes in rt::values(in_.begin().__i, in_.end().__i) {
        vector::<u8, allocator<u8>>::push_back_move_3(out, two_bytes as u8);
        vector::<u8, allocator<u8>>::push_back_move_3(out, (two_bytes as i32 >> 8) as u8);
    }
}

/// Encodes a UTF8 string |in| as STRING (major type 3).
pub unsafe fn encode_string8(in_: span<u8, *const u8>, out: *mut vector<u8, allocator<u8>>) {
    write_token_start(MajorType::STRING, in_.size_bytes_u8(), out);
    vector::<u8, allocator<u8>>::insert_copy_with_last_str_wrap_iter_2(
        out,
        __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(out)),
        in_.begin(),
        in_.end(),
    );
}

/// Encodes the given |latin1| string as STRING8.
/// If any non-ASCII character is present, it will be represented
/// as a 2 byte UTF8 sequence.
pub unsafe fn encode_from_latin1(latin1: span<u8, *const u8>, out: *mut vector<u8, allocator<u8>>) {
    let mut ii: usize = 0;
    while ii < latin1.size() {
        'next: {
            if *latin1.index(ii) <= 127 {
                break 'next;
            }
            // If there's at least one non-ASCII char, convert to UTF8.
            rt::scoped!(vector<u8, allocator<u8>>, utf8 = vector::<u8, allocator<u8>>::with_first_first_2::<__wrap_iter<*const u8>>(latin1.begin(), latin1.begin().add(ii as isize)));
            while ii < latin1.size() {
                if *latin1.index(ii) <= 127 {
                    vector::<u8, allocator<u8>>::push_back_copy_4(&raw mut utf8, *latin1.index(ii));
                } else {
                    // 0xC0 means it's a UTF8 sequence with 2 bytes.
                    vector::<u8, allocator<u8>>::push_back_move_3(
                        &raw mut utf8,
                        ((*latin1.index(ii) as i32 >> 6) | 0xc0) as u8,
                    );
                    vector::<u8, allocator<u8>>::push_back_move_3(&raw mut utf8, (*latin1.index(ii) | 0x80) & 0xbf);
                }
                ii += 1;
            }
            encode_string8(span_from_vector::<u8>(&raw const utf8), out);
            return;
        }
        ii = ii.wrapping_add(1);
    }
    encode_string8(latin1, out);
}

/// Encodes the given |utf16| string as STRING8 if it's entirely US-ASCII.
/// Otherwise, encodes as STRING16.
pub unsafe fn encode_from_utf16(utf16: span<u16, *const u16>, out: *mut vector<u8, allocator<u8>>) {
    // If there's at least one non-ASCII char, encode as STRING16 (UTF16).
    for ch in rt::values(utf16.begin().__i, utf16.end().__i) {
        if ch <= 127 {
            continue;
        }
        encode_string16(utf16, out);
        return;
    }
    // It's all US-ASCII, strip out every second byte and encode as UTF8.
    write_token_start(MajorType::STRING, utf16.size(), out);
    vector::<u8, allocator<u8>>::insert_copy_with_last_u16_wrap_iter(
        out,
        __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(out)),
        utf16.begin(),
        utf16.end(),
    );
}

/// Encodes arbitrary binary data in |in| as a BYTE_STRING (major type 2) with
/// definitive length, prefixed with tag 22 indicating expected conversion to
/// base64 (see RFC 7049, Table 3 and Section 2.4.4.2).
pub unsafe fn encode_binary(in_: span<u8, *const u8>, out: *mut vector<u8, allocator<u8>>) {
    vector::<u8, allocator<u8>>::push_back_copy_4(out, EXPECTED_CONVERSION_TO_BASE64_TAG);
    let byte_length = in_.size_bytes_u8();
    write_token_start(MajorType::BYTE_STRING, byte_length, out);
    vector::<u8, allocator<u8>>::insert_copy_with_last_str_wrap_iter_2(
        out,
        __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(out)),
        in_.begin(),
        in_.end(),
    );
}

/// A double is encoded with a specific initial byte
/// (INITIAL_BYTE_FOR_DOUBLE) plus the 64 bits of payload for its value.
pub const ENCODED_DOUBLE_SIZE: usize = 1 + size_of::<usize>();

/// Encodes / decodes a double as Major type 7 (SIMPLE_VALUE),
/// with additional info = 27, followed by 8 bytes in big endian.
pub unsafe fn encode_double(value: f64, out: *mut vector<u8, allocator<u8>>) {
    // The additional_info=27 indicates 64 bits for the double follow.
    // See RFC 7049 Section 2.3, Table 1.
    vector::<u8, allocator<u8>>::push_back_copy_4(out, INITIAL_BYTE_FOR_DOUBLE);
    let mut reinterpret = rt::room!(EncodeDoubleUnion);
    reinterpret.from_double = value;
    write_bytes_most_significant_byte_first_usize(*reinterpret.to_uint64(), out);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDoubleUnion {
    pub from_double: f64,
}

impl EncodeDoubleUnion {
    #[inline(always)]
    pub unsafe fn to_uint64(&self) -> *mut usize { &raw const self.from_double as *mut usize }
}

impl EnvelopeEncoder {
    // =============================================================================
    // cbor::EnvelopeEncoder - for wrapping submessages
    // =============================================================================

    /// Emits the envelope start bytes and records the position for the
    /// byte size in |byte_size_pos|. Also emits empty bytes for the
    /// byte sisze so that encoding can continue.
    pub unsafe fn encode_start(this: *mut Self, out: *mut vector<u8, allocator<u8>>) {
        vector::<u8, allocator<u8>>::push_back_copy_4(out, INITIAL_BYTE_FOR_ENVELOPE);
        vector::<u8, allocator<u8>>::push_back_copy_4(out, CBOR_ENVELOPE_TAG);
        vector::<u8, allocator<u8>>::push_back_copy_4(out, INITIAL_BYTE_FOR32_BIT_LENGTH_BYTE_STRING);
        (*this).byte_size_pos = vector::<u8, allocator<u8>>::size(out);
        vector::<u8, allocator<u8>>::resize_usize(
            out,
            vector::<u8, allocator<u8>>::size(out).wrapping_add(size_of::<u32>()),
        );
    }

    /// This records the current size in |out| at position byte_size_pos.
    /// Returns true iff successful.
    pub unsafe fn encode_stop(this: *mut Self, out: *mut vector<u8, allocator<u8>>) -> bool {
        // The byte size is the size of the payload, that is, all the
        // bytes that were written past the byte size position itself.
        let byte_size =
            vector::<u8, allocator<u8>>::size(out).wrapping_sub((*this).byte_size_pos.wrapping_add(size_of::<u32>()));
        // We store exactly 4 bytes, so at most INT32MAX, with most significant
        // byte first.
        if byte_size > u32::MAX as usize {
            return false;
        }
        let mut shift_bytes = (size_of::<u32>() - 1) as i32;
        while shift_bytes >= 0 {
            let v = (*this).byte_size_pos;
            (*this).byte_size_pos = v.wrapping_add(1);
            *vector::<u8, allocator<u8>>::index_mut(out, v) =
                (0xff & byte_size.wrapping_shr(shift_bytes.wrapping_mul(8) as u32)) as u8;
            shift_bytes -= 1;
        }
        true
    }
}

impl EnvelopeHeader {
    /// Parse envelope. Implies that `in` accomodates the entire size of envelope.
    pub unsafe fn parse(in_: span<u8, *const u8>) -> StatusOr<Self> {
        let mut header_or_status = Self::parse_from_fragment(in_);
        if !StatusOr::<Self>::ok(&raw const header_or_status) {
            return header_or_status;
        }
        if (*StatusOr::<Self>::deref(&raw mut header_or_status)).outer_size() > in_.size() {
            return StatusOr::<Self>::from_status(Status::with_error(
                Error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH,
                in_.size(),
            ));
        }
        header_or_status
    }

    /// Parse envelope, but allow `in` to only include the beginning of the
    /// envelope.
    pub unsafe fn parse_from_fragment(in_: span<u8, *const u8>) -> StatusOr<Self> {
        // Our copy of StatusOr<> requires explicit constructor.
        // for envelope tag
        // for byte string
        let min_envelope_size: usize = 2 + 1 + 1; // for contents, a map or an array
        if in_.size() < min_envelope_size {
            return StatusOr::<Self>::from_status(Status::with_error(
                Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE,
                in_.size(),
            ));
        }
        let mut offset: usize = 1;
        // TODO(caseq): require this! We're currently accepting both a legacy,
        // non spec-compliant envelope tag (that this implementation still currently
        // produces), as well as a well-formed two-byte tag that a correct
        // implementation should emit.
        if *in_.index(offset) == CBOR_ENVELOPE_TAG {
            offset = offset.wrapping_add(1);
        }
        let mut type_ = MajorType::UNSIGNED;
        let mut size: usize = 0;
        let string_header_size = read_token_start(in_.subspan(offset, DYNAMIC_EXTENT), &raw mut type_, &raw mut size);
        if string_header_size == 0 {
            return StatusOr::<Self>::from_status(Status::with_error(
                Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE,
                in_.size(),
            ));
        }
        if !matches!(type_, MajorType::BYTE_STRING) {
            return StatusOr::<Self>::from_status(Status::with_error(Error::CBOR_INVALID_ENVELOPE, offset));
        }
        // Do not allow empty envelopes -- at least an empty map/array should fit.
        if size == 0 {
            return StatusOr::<Self>::from_status(Status::with_error(
                Error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE,
                offset.wrapping_add(string_header_size),
            ));
        }
        if size > u32::MAX as usize {
            return StatusOr::<Self>::from_status(Status::with_error(Error::CBOR_INVALID_ENVELOPE, offset));
        }
        offset = offset.wrapping_add(string_header_size);
        StatusOr::<Self>::new(Self::with_header_size(offset, size))
    }
}

// =============================================================================
// cbor::new_cbor_encoder - for encoding from a streaming parser
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CBOREncoder {
    pub base: ParserHandler,
    pub out: *mut vector<u8, allocator<u8>>,
    pub envelopes: vector<EnvelopeEncoder, allocator<EnvelopeEncoder>>,
    pub status: *mut Status,
}

impl CBOREncoder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(CBOR_ENCODER_VTABLE);
        vector::<EnvelopeEncoder, allocator<EnvelopeEncoder>>::destroy(&raw mut (*this).envelopes);
        ParserHandler::destroy(this as *mut ParserHandler);
    }

    #[inline]
    pub unsafe fn new(out: *mut vector<u8, allocator<u8>>, status: *mut Status) -> Self {
        let mut this = Self {
            base: ParserHandler::new(),
            out,
            envelopes: vector::<EnvelopeEncoder, allocator<EnvelopeEncoder>>::new(),
            status,
        };
        this.base.vptr = rt::table!(CBOR_ENCODER_VTABLE);
        *this.status = Status::new();
        this
    }

    #[inline]
    pub unsafe fn handle_map_begin(this: *mut Self) {
        if !(*(*this).status).ok() {
            return;
        }
        vector::<EnvelopeEncoder, allocator<EnvelopeEncoder>>::emplace_back_2(&raw mut (*this).envelopes);
        EnvelopeEncoder::encode_start(
            vector::<EnvelopeEncoder, allocator<EnvelopeEncoder>>::back_mut(&raw mut (*this).envelopes),
            (*this).out,
        );
        vector::<u8, allocator<u8>>::push_back_copy_4((*this).out, INITIAL_BYTE_INDEFINITE_LENGTH_MAP);
    }

    #[inline]
    pub unsafe fn handle_map_end(this: *mut Self) {
        if !(*(*this).status).ok() {
            return;
        }
        vector::<u8, allocator<u8>>::push_back_copy_4((*this).out, STOP_BYTE);
        if !EnvelopeEncoder::encode_stop(
            vector::<EnvelopeEncoder, allocator<EnvelopeEncoder>>::back_mut(&raw mut (*this).envelopes),
            (*this).out,
        ) {
            Self::handle_error(
                this,
                Status::with_error(
                    Error::CBOR_ENVELOPE_SIZE_LIMIT_EXCEEDED,
                    vector::<u8, allocator<u8>>::size((*this).out),
                ),
            );
            return;
        }
        vector::<EnvelopeEncoder, allocator<EnvelopeEncoder>>::pop_back(&raw mut (*this).envelopes);
    }

    #[inline]
    pub unsafe fn handle_array_begin(this: *mut Self) {
        if !(*(*this).status).ok() {
            return;
        }
        vector::<EnvelopeEncoder, allocator<EnvelopeEncoder>>::emplace_back_2(&raw mut (*this).envelopes);
        EnvelopeEncoder::encode_start(
            vector::<EnvelopeEncoder, allocator<EnvelopeEncoder>>::back_mut(&raw mut (*this).envelopes),
            (*this).out,
        );
        vector::<u8, allocator<u8>>::push_back_copy_4((*this).out, INITIAL_BYTE_INDEFINITE_LENGTH_ARRAY);
    }

    #[inline]
    pub unsafe fn handle_array_end(this: *mut Self) {
        if !(*(*this).status).ok() {
            return;
        }
        vector::<u8, allocator<u8>>::push_back_copy_4((*this).out, STOP_BYTE);
        if !EnvelopeEncoder::encode_stop(
            vector::<EnvelopeEncoder, allocator<EnvelopeEncoder>>::back_mut(&raw mut (*this).envelopes),
            (*this).out,
        ) {
            Self::handle_error(
                this,
                Status::with_error(
                    Error::CBOR_ENVELOPE_SIZE_LIMIT_EXCEEDED,
                    vector::<u8, allocator<u8>>::size((*this).out),
                ),
            );
            return;
        }
        vector::<EnvelopeEncoder, allocator<EnvelopeEncoder>>::pop_back(&raw mut (*this).envelopes);
    }

    #[inline]
    pub unsafe fn handle_string8(this: *mut Self, chars: span<u8, *const u8>) {
        if !(*(*this).status).ok() {
            return;
        }
        encode_string8(chars, (*this).out);
    }

    #[inline]
    pub unsafe fn handle_string16(this: *mut Self, chars: span<u16, *const u16>) {
        if !(*(*this).status).ok() {
            return;
        }
        encode_from_utf16(chars, (*this).out);
    }

    #[inline]
    pub unsafe fn handle_binary(this: *mut Self, bytes: span<u8, *const u8>) {
        if !(*(*this).status).ok() {
            return;
        }
        encode_binary(bytes, (*this).out);
    }

    #[inline]
    pub unsafe fn handle_double(this: *mut Self, value: f64) {
        if !(*(*this).status).ok() {
            return;
        }
        encode_double(value, (*this).out);
    }

    #[inline]
    pub unsafe fn handle_int32(this: *mut Self, value: i32) {
        if !(*(*this).status).ok() {
            return;
        }
        encode_int32(value, (*this).out);
    }

    #[inline]
    pub unsafe fn handle_bool(this: *mut Self, value: bool) {
        if !(*(*this).status).ok() {
            return;
        }
        // See RFC 7049 Section 2.3, Table 2.
        vector::<u8, allocator<u8>>::push_back_copy_4((*this).out, if value { ENCODED_TRUE } else { ENCODED_FALSE });
    }

    #[inline]
    pub unsafe fn handle_null(this: *mut Self) {
        if !(*(*this).status).ok() {
            return;
        }
        // See RFC 7049 Section 2.3, Table 2.
        vector::<u8, allocator<u8>>::push_back_copy_4((*this).out, ENCODED_NULL);
    }

    #[inline]
    pub unsafe fn handle_error(this: *mut Self, error: Status) {
        if !(*(*this).status).ok() {
            return;
        }
        *(*this).status = error;
        vector::<u8, allocator<u8>>::clear((*this).out);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CBOREncoderVtable {
    pub destroy: unsafe fn(*mut CBOREncoder),
    pub delete: unsafe fn(*mut CBOREncoder),
    pub handle_map_begin: unsafe fn(*mut CBOREncoder),
    pub handle_map_end: unsafe fn(*mut CBOREncoder),
    pub handle_array_begin: unsafe fn(*mut CBOREncoder),
    pub handle_array_end: unsafe fn(*mut CBOREncoder),
    pub handle_string8: unsafe fn(*mut CBOREncoder, span<u8, *const u8>),
    pub handle_string16: unsafe fn(*mut CBOREncoder, span<u16, *const u16>),
    pub handle_binary: unsafe fn(*mut CBOREncoder, span<u8, *const u8>),
    pub handle_double: unsafe fn(*mut CBOREncoder, f64),
    pub handle_int32: unsafe fn(*mut CBOREncoder, i32),
    pub handle_bool: unsafe fn(*mut CBOREncoder, bool),
    pub handle_null: unsafe fn(*mut CBOREncoder),
    pub handle_error: unsafe fn(*mut CBOREncoder, Status),
}

pub static CBOR_ENCODER_VTABLE: rt::Const<(rt::VTable<CBOREncoderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CBOREncoderVtable {
        destroy: CBOREncoder::destroy,
        delete: |p0| unsafe {
            CBOREncoder::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        handle_map_begin: CBOREncoder::handle_map_begin,
        handle_map_end: CBOREncoder::handle_map_end,
        handle_array_begin: CBOREncoder::handle_array_begin,
        handle_array_end: CBOREncoder::handle_array_end,
        handle_string8: CBOREncoder::handle_string8,
        handle_string16: CBOREncoder::handle_string16,
        handle_binary: CBOREncoder::handle_binary,
        handle_double: CBOREncoder::handle_double,
        handle_int32: CBOREncoder::handle_int32,
        handle_bool: CBOREncoder::handle_bool,
        handle_null: CBOREncoder::handle_null,
        handle_error: CBOREncoder::handle_error,
    },
},));

// =============================================================================
// cbor::new_cbor_encoder - for encoding from a streaming parser
// =============================================================================

/// This can be used to convert to CBOR, by passing the return value to a parser
/// that drives it. The handler will encode into |out|, and iff an error occurs
/// it will set |status| to an error and clear |out|. Otherwise, |status.ok()|
/// will be |true|.
pub unsafe fn new_cbor_encoder(
    out: *mut vector<u8, allocator<u8>>,
    status: *mut Status,
) -> unique_ptr<ParserHandler, default_delete<ParserHandler>> {
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<CBOREncoder>()) as *mut CBOREncoder,
        CBOREncoder::new(out, status),
    ) as *mut ParserHandler)
}

impl CBORTokenizer {
    // =============================================================================
    // cbor::CBORTokenizer - for parsing individual CBOR items
    // =============================================================================

    pub unsafe fn construct(this: *mut Self, bytes: span<u8, *const u8>) {
        (*this).bytes = bytes;
        (*this).status = Status::with_error(Error::OK, 0);
        (*this).token_byte_length = 0;
        (*this).envelope_header = EnvelopeHeader::new();
        Self::read_next_token(this);
    }

    pub unsafe fn destroy(this: *mut Self) {}

    /// Identifies the current token that we're looking at,
    /// or ERROR_VALUE (in which ase ::Status() has details)
    /// or DONE (if we're past the last token).
    pub unsafe fn token_tag(this: *const Self) -> CBORTokenTag { (*this).token_tag }

    /// Advances to the next token.
    pub unsafe fn next(this: *mut Self) {
        if matches!((*this).token_tag, CBORTokenTag::ERROR_VALUE | CBORTokenTag::DONE) {
            return;
        }
        Self::read_next_token(this);
    }

    /// Can only be called if token_tag() == CBORTokenTag::ENVELOPE.
    /// While Next() would skip past the entire envelope / what it's
    /// wrapping, enter_envelope positions the cursor inside of the envelope,
    /// letting the client explore the nested structure.
    pub unsafe fn enter_envelope(this: *mut Self) {
        (*this).token_byte_length = (*Self::get_envelope_header(this)).header_size();
        Self::read_next_token(this);
    }

    /// If token_tag() is CBORTokenTag::ERROR_VALUE, then Status().error describes
    /// the error more precisely; otherwise it'll be set to Error::OK.
    /// In either case, Status().pos is the current position.
    pub unsafe fn status(this: *const Self) -> Status { (*this).status }

    // The following methods retrieve the token values. They can only
    // be called if token_tag() matches.

    // The following accessor functions ::GetInt32, ::get_double,
    // ::get_string8, ::get_string16_wire_rep, ::get_binary, ::get_envelope_contents
    // assume that a particular token was recognized in ::read_next_token.
    // That's where all the error checking is done. By design,
    // the accessors (assuming the token was recognized) never produce
    // an error.

    /// To be called only if ::token_tag() == CBORTokenTag::INT32.
    pub unsafe fn get_int32(this: *const Self) -> i32 {
        // The range checks happen in ::read_next_token().
        (if matches!((*this).token_start_type, MajorType::UNSIGNED) {
            (*this).token_start_internal_value
        } else {
            ((*this).token_start_internal_value as isize).wrapping_neg().wrapping_sub(1) as usize
        }) as i32
    }

    /// To be called only if ::token_tag() == CBORTokenTag::DOUBLE.
    pub unsafe fn get_double(this: *const Self) -> f64 {
        let mut reinterpret = rt::room!(GetDoubleUnion);
        reinterpret.from_uint64 = read_bytes_most_significant_byte_first_usize(
            (*this).bytes.subspan((*this).status.pos.wrapping_add(1), DYNAMIC_EXTENT),
        );
        *reinterpret.to_double()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetDoubleUnion {
    pub from_uint64: usize,
}

impl GetDoubleUnion {
    #[inline(always)]
    pub unsafe fn to_double(&self) -> *mut f64 { &raw const self.from_uint64 as *mut f64 }
}

impl CBORTokenizer {
    /// To be called only if ::token_tag() == CBORTokenTag::STRING8.
    pub unsafe fn get_string8(this: *const Self) -> span<u8, *const u8> {
        let length = (*this).token_start_internal_value;
        (*this).bytes.subspan((*this).status.pos.wrapping_add((*this).token_byte_length.wrapping_sub(length)), length)
    }

    /// Wire representation for STRING16 is low byte first (little endian).
    /// To be called only if ::token_tag() == CBORTokenTag::STRING16. The result is
    /// guaranteed to have even length.
    pub unsafe fn get_string16_wire_rep(this: *const Self) -> span<u8, *const u8> {
        let length = (*this).token_start_internal_value;
        (*this).bytes.subspan((*this).status.pos.wrapping_add((*this).token_byte_length.wrapping_sub(length)), length)
    }

    /// To be called only if ::token_tag() == CBORTokenTag::BINARY.
    pub unsafe fn get_binary(this: *const Self) -> span<u8, *const u8> {
        let length = (*this).token_start_internal_value;
        (*this).bytes.subspan((*this).status.pos.wrapping_add((*this).token_byte_length.wrapping_sub(length)), length)
    }

    /// To be called only if ::token_tag() == CBORTokenTag::ENVELOPE.
    /// Returns the envelope including its payload; message which
    /// can be passed to the CBORTokenizer constructor, which will
    /// then see the envelope token first (looking at it a second time,
    /// basically).
    pub unsafe fn get_envelope(this: *const Self) -> span<u8, *const u8> {
        (*this).bytes.subspan((*this).status.pos, (*Self::get_envelope_header(this)).outer_size())
    }

    /// To be called only if ::token_tag() == CBORTokenTag::ENVELOPE.
    /// Returns only the payload inside the envelope, e.g., a map
    /// or an array. This is not a complete message by our
    /// is_cbor_message definition, since it doesn't include the
    /// enclosing envelope (the header, basically).
    pub unsafe fn get_envelope_contents(this: *const Self) -> span<u8, *const u8> {
        let header = Self::get_envelope_header(this);
        (*this).bytes.subspan((*this).status.pos.wrapping_add((*header).header_size()), (*header).content_size())
    }

    /// To be called only if ::token_tag() == CBORTokenTag::ENVELOPE.
    /// Returns the envelope header.
    pub unsafe fn get_envelope_header(this: *const Self) -> *const EnvelopeHeader { &raw const (*this).envelope_header }
}

/// All error checking happens in ::read_next_token, so that the accessors
/// can avoid having to carry an error return value.
///
/// With respect to checking the encoded lengths of strings, arrays, etc:
/// On the wire, CBOR uses 1,2,4, and 8 byte unsigned integers, so
/// we initially read them as uint64_t, usually into token_start_internal_value.
///
/// However, since these containers have a representation on the machine,
/// we need to do corresponding size computations on the input byte array,
/// output span (e.g. the payload for a string), etc., and size_t is
/// machine specific (in practice either 32 bit or 64 bit).
///
/// Further, we must avoid overflowing size_t. Therefore, we use this
/// MAX_VALID_LENGTH constant to:
/// - Reject values that are larger than the architecture specific
///   max size_t (differs between 32 bit and 64 bit arch).
/// - Reserve at least one bit so that we can check against overflows
///   when adding lengths (array / string length / etc.); we do this by
///   ensuring that the inputs to an addition are <= MAX_VALID_LENGTH,
///   and then checking whether the sum went past it.
///
/// See also
/// https://chromium.googlesource.com/chromium/src/+/main/docs/security/integer-semantics.md
pub const MAX_VALID_LENGTH: usize = 0x3fffffffffffffff;

impl CBORTokenizer {
    pub unsafe fn read_next_token(this: *mut Self) {
        (*this).status.pos = (*this).status.pos.wrapping_add((*this).token_byte_length);
        (*this).status.error = Error::OK;
        (*this).envelope_header = EnvelopeHeader::new();
        if (*this).status.pos >= (*this).bytes.size() {
            (*this).token_tag = CBORTokenTag::DONE;
            return;
        }
        let remaining_bytes = (*this).bytes.size().wrapping_sub((*this).status.pos);
        match *(*this).bytes.index((*this).status.pos) {
            STOP_BYTE => {
                Self::set_token(this, CBORTokenTag::STOP, 1);
            }
            INITIAL_BYTE_INDEFINITE_LENGTH_MAP => {
                Self::set_token(this, CBORTokenTag::MAP_START, 1);
            }
            INITIAL_BYTE_INDEFINITE_LENGTH_ARRAY => {
                Self::set_token(this, CBORTokenTag::ARRAY_START, 1);
            }
            ENCODED_TRUE => {
                Self::set_token(this, CBORTokenTag::TRUE_VALUE, 1);
            }
            ENCODED_FALSE => {
                Self::set_token(this, CBORTokenTag::FALSE_VALUE, 1);
            }
            ENCODED_NULL => {
                Self::set_token(this, CBORTokenTag::NULL_VALUE, 1);
            }
            EXPECTED_CONVERSION_TO_BASE64_TAG => {
                // BINARY
                let bytes_read = read_token_start(
                    (*this).bytes.subspan((*this).status.pos.wrapping_add(1), DYNAMIC_EXTENT),
                    &raw mut (*this).token_start_type,
                    &raw mut (*this).token_start_internal_value,
                );
                if bytes_read == 0
                    || !matches!((*this).token_start_type, MajorType::BYTE_STRING)
                    || (*this).token_start_internal_value > MAX_VALID_LENGTH
                {
                    Self::set_error(this, Error::CBOR_INVALID_BINARY);
                    return;
                }
                // tag before token start:
                // token start:
                let token_byte_length = (*this).token_start_internal_value.wrapping_add(1).wrapping_add(bytes_read);
                if token_byte_length > remaining_bytes {
                    Self::set_error(this, Error::CBOR_INVALID_BINARY);
                    return;
                }
                Self::set_token(this, CBORTokenTag::BINARY, token_byte_length);
            }
            INITIAL_BYTE_FOR_DOUBLE => {
                // DOUBLE
                if ENCODED_DOUBLE_SIZE > remaining_bytes {
                    Self::set_error(this, Error::CBOR_INVALID_DOUBLE);
                    return;
                }
                Self::set_token(this, CBORTokenTag::DOUBLE, ENCODED_DOUBLE_SIZE);
            }
            INITIAL_BYTE_FOR_ENVELOPE => {
                // ENVELOPE
                let mut status_or_header =
                    EnvelopeHeader::parse((*this).bytes.subspan((*this).status.pos, DYNAMIC_EXTENT));
                if !StatusOr::<EnvelopeHeader>::ok(&raw const status_or_header) {
                    (*this).status.pos = (*this)
                        .status
                        .pos
                        .wrapping_add((*StatusOr::<EnvelopeHeader>::status(&raw const status_or_header)).pos);
                    Self::set_error(this, (*StatusOr::<EnvelopeHeader>::status(&raw const status_or_header)).error);
                    return;
                }
                (*this).envelope_header = *StatusOr::<EnvelopeHeader>::deref(&raw mut status_or_header);
                Self::set_token(this, CBORTokenTag::ENVELOPE, (*this).envelope_header.outer_size());
            }
            _ => {
                let bytes_read = read_token_start(
                    (*this).bytes.subspan((*this).status.pos, DYNAMIC_EXTENT),
                    &raw mut (*this).token_start_type,
                    &raw mut (*this).token_start_internal_value,
                );
                match (*this).token_start_type {
                    // INT32.
                    MajorType::UNSIGNED => {
                        // INT32 is a signed int32 (int32 makes sense for the
                        // inspector protocol, it's not a CBOR limitation), so we check
                        // against the signed max, so that the allowable values are
                        // 0, 1, 2, ... 2^31 - 1.
                        if bytes_read == 0 || (i32::MAX as usize) < (*this).token_start_internal_value {
                            Self::set_error(this, Error::CBOR_INVALID_INT32);
                            return;
                        }
                        Self::set_token(this, CBORTokenTag::INT32, bytes_read);
                    }
                    MajorType::NEGATIVE => {
                        // INT32.
                        // INT32 is a signed int32 (int32 makes sense for the
                        // inspector protocol, it's not a CBOR limitation); in CBOR, the
                        // negative values for INT32 are represented as NEGATIVE, that is, -1
                        // INT32 is represented as 1 << 5 | 0 (major type 1, additional info
                        // value 0).
                        // The represented allowed values range is -1 to -2^31.
                        // They are mapped into the encoded range of 0 to 2^31-1.
                        // We check the payload in token_start_internal_value against
                        // that range (2^31-1 is also known as
                        // std::numeric_limits<int32_t>::max()).
                        if bytes_read == 0 || (*this).token_start_internal_value > i32::MAX as usize {
                            Self::set_error(this, Error::CBOR_INVALID_INT32);
                            return;
                        }
                        Self::set_token(this, CBORTokenTag::INT32, bytes_read);
                    }
                    MajorType::STRING => {
                        // STRING8.
                        if bytes_read == 0 || (*this).token_start_internal_value > MAX_VALID_LENGTH {
                            Self::set_error(this, Error::CBOR_INVALID_STRING8);
                            return;
                        }
                        let token_byte_length = (*this).token_start_internal_value.wrapping_add(bytes_read);
                        if token_byte_length > remaining_bytes {
                            Self::set_error(this, Error::CBOR_INVALID_STRING8);
                            return;
                        }
                        Self::set_token(this, CBORTokenTag::STRING8, token_byte_length);
                    }
                    MajorType::BYTE_STRING => {
                        // STRING16.
                        // Length must be divisible by 2 since UTF16 is 2 bytes per
                        // character, hence the &1 check.
                        if bytes_read == 0
                            || (*this).token_start_internal_value > MAX_VALID_LENGTH
                            || ((*this).token_start_internal_value & 1) != 0
                        {
                            Self::set_error(this, Error::CBOR_INVALID_STRING16);
                            return;
                        }
                        let token_byte_length = (*this).token_start_internal_value.wrapping_add(bytes_read);
                        if token_byte_length > remaining_bytes {
                            Self::set_error(this, Error::CBOR_INVALID_STRING16);
                            return;
                        }
                        Self::set_token(this, CBORTokenTag::STRING16, token_byte_length);
                    }
                    MajorType::ARRAY | MajorType::MAP | MajorType::TAG | MajorType::SIMPLE_VALUE => {
                        Self::set_error(this, Error::CBOR_UNSUPPORTED_VALUE);
                    }
                }
            }
        }
    }

    pub unsafe fn set_token(this: *mut Self, token_tag: CBORTokenTag, token_byte_length: usize) {
        (*this).token_tag = token_tag;
        (*this).token_byte_length = token_byte_length;
    }

    pub unsafe fn set_error(this: *mut Self, error: Error) {
        (*this).token_tag = CBORTokenTag::ERROR_VALUE;
        (*this).status.error = error;
    }
}

// =============================================================================
// cbor::parse_cbor - for receiving streaming parser events for CBOR messages
// =============================================================================

/// When parsing CBOR, we limit recursion depth for objects and arrays
/// to this constant.
pub const STACK_LIMIT: i32 = 300;

pub unsafe fn parse_utf16_string(tokenizer: *mut CBORTokenizer, out: *mut ParserHandler) {
    rt::scoped!(vector<u16, allocator<u16>>, value = vector::<u16, allocator<u16>>::new());
    let rep = CBORTokenizer::get_string16_wire_rep(tokenizer);
    let mut ii: usize = 0;
    while ii < rep.size() {
        vector::<u16, allocator<u16>>::push_back_move(
            &raw mut value,
            ((*rep.index(ii + 1) as u16) << 8) | *rep.index(ii) as u16,
        );
        ii = ii.wrapping_add(2);
    }
    ParserHandler::handle_string16(out, span::<u16, *const u16>::from_r_vector(&raw mut value));
    CBORTokenizer::next(tokenizer);
}

pub unsafe fn parse_utf8_string(tokenizer: *mut CBORTokenizer, out: *mut ParserHandler) -> bool {
    ParserHandler::handle_string8(out, CBORTokenizer::get_string8(tokenizer));
    CBORTokenizer::next(tokenizer);
    true
}

pub unsafe fn parse_envelope(stack_depth: i32, tokenizer: *mut CBORTokenizer, out: *mut ParserHandler) -> bool {
    // Before we enter the envelope, we save the position that we
    // expect to see after we're done parsing the envelope contents.
    // This way we can compare and produce an error if the contents
    // didn't fit exactly into the envelope length.
    let pos_past_envelope = CBORTokenizer::status(tokenizer)
        .pos
        .wrapping_add((*CBORTokenizer::get_envelope_header(tokenizer)).outer_size());
    CBORTokenizer::enter_envelope(tokenizer);
    match CBORTokenizer::token_tag(tokenizer) {
        CBORTokenTag::ERROR_VALUE => {
            ParserHandler::handle_error(out, CBORTokenizer::status(tokenizer));
            return false;
        }
        CBORTokenTag::MAP_START => {
            if !parse_map(stack_depth.wrapping_add(1), tokenizer, out) {
                return false;
            }
        }
        CBORTokenTag::ARRAY_START => {
            if !parse_array(stack_depth.wrapping_add(1), tokenizer, out) {
                return false;
            }
        }
        _ => {
            ParserHandler::handle_error(
                out,
                Status::with_error(Error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE, CBORTokenizer::status(tokenizer).pos),
            );
            return false;
        }
    }
    // The contents of the envelope parsed OK, now check that we're at
    // the expected position.
    if pos_past_envelope != CBORTokenizer::status(tokenizer).pos {
        ParserHandler::handle_error(
            out,
            Status::with_error(Error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, CBORTokenizer::status(tokenizer).pos),
        );
        return false;
    }
    true
}

pub unsafe fn parse_value(stack_depth: i32, tokenizer: *mut CBORTokenizer, out: *mut ParserHandler) -> bool {
    if stack_depth > STACK_LIMIT {
        ParserHandler::handle_error(
            out,
            Status::with_error(Error::CBOR_STACK_LIMIT_EXCEEDED, CBORTokenizer::status(tokenizer).pos),
        );
        return false;
    }
    match CBORTokenizer::token_tag(tokenizer) {
        CBORTokenTag::ERROR_VALUE => {
            ParserHandler::handle_error(out, CBORTokenizer::status(tokenizer));
            false
        }
        CBORTokenTag::DONE => {
            ParserHandler::handle_error(
                out,
                Status::with_error(Error::CBOR_UNEXPECTED_EOF_EXPECTED_VALUE, CBORTokenizer::status(tokenizer).pos),
            );
            false
        }
        CBORTokenTag::ENVELOPE => parse_envelope(stack_depth, tokenizer, out),
        CBORTokenTag::TRUE_VALUE => {
            ParserHandler::handle_bool(out, true);
            CBORTokenizer::next(tokenizer);
            true
        }
        CBORTokenTag::FALSE_VALUE => {
            ParserHandler::handle_bool(out, false);
            CBORTokenizer::next(tokenizer);
            true
        }
        CBORTokenTag::NULL_VALUE => {
            ParserHandler::handle_null(out);
            CBORTokenizer::next(tokenizer);
            true
        }
        CBORTokenTag::INT32 => {
            ParserHandler::handle_int32(out, CBORTokenizer::get_int32(tokenizer));
            CBORTokenizer::next(tokenizer);
            true
        }
        CBORTokenTag::DOUBLE => {
            ParserHandler::handle_double(out, CBORTokenizer::get_double(tokenizer));
            CBORTokenizer::next(tokenizer);
            true
        }
        CBORTokenTag::STRING8 => parse_utf8_string(tokenizer, out),
        CBORTokenTag::STRING16 => {
            parse_utf16_string(tokenizer, out);
            true
        }
        CBORTokenTag::BINARY => {
            ParserHandler::handle_binary(out, CBORTokenizer::get_binary(tokenizer));
            CBORTokenizer::next(tokenizer);
            true
        }
        CBORTokenTag::MAP_START => parse_map(stack_depth + 1, tokenizer, out),
        CBORTokenTag::ARRAY_START => parse_array(stack_depth + 1, tokenizer, out),
        _ => {
            ParserHandler::handle_error(
                out,
                Status::with_error(Error::CBOR_UNSUPPORTED_VALUE, CBORTokenizer::status(tokenizer).pos),
            );
            false
        }
    }
}

/// |bytes| must start with the indefinite length array byte, so basically,
/// parse_array may only be called after an indefinite length array has been
/// detected.
pub unsafe fn parse_array(stack_depth: i32, tokenizer: *mut CBORTokenizer, out: *mut ParserHandler) -> bool {
    CBORTokenizer::next(tokenizer);
    ParserHandler::handle_array_begin(out);
    while !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STOP) {
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::DONE) {
            ParserHandler::handle_error(
                out,
                Status::with_error(Error::CBOR_UNEXPECTED_EOF_IN_ARRAY, CBORTokenizer::status(tokenizer).pos),
            );
            return false;
        }
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ERROR_VALUE) {
            ParserHandler::handle_error(out, CBORTokenizer::status(tokenizer));
            return false;
        }
        // Parse value.
        if !parse_value(stack_depth, tokenizer, out) {
            return false;
        }
    }
    ParserHandler::handle_array_end(out);
    CBORTokenizer::next(tokenizer);
    true
}

/// Below are three parsing routines for CBOR, which cover enough
/// to roundtrip JSON messages.
/// |bytes| must start with the indefinite length array byte, so basically,
/// parse_array may only be called after an indefinite length array has been
/// detected.
pub unsafe fn parse_map(stack_depth: i32, tokenizer: *mut CBORTokenizer, out: *mut ParserHandler) -> bool {
    ParserHandler::handle_map_begin(out);
    CBORTokenizer::next(tokenizer);
    while !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STOP) {
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::DONE) {
            ParserHandler::handle_error(
                out,
                Status::with_error(Error::CBOR_UNEXPECTED_EOF_IN_MAP, CBORTokenizer::status(tokenizer).pos),
            );
            return false;
        }
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ERROR_VALUE) {
            ParserHandler::handle_error(out, CBORTokenizer::status(tokenizer));
            return false;
        }
        // Parse key.
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STRING8) {
            if !parse_utf8_string(tokenizer, out) {
                return false;
            }
        } else if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STRING16) {
            parse_utf16_string(tokenizer, out);
        } else {
            ParserHandler::handle_error(
                out,
                Status::with_error(Error::CBOR_INVALID_MAP_KEY, CBORTokenizer::status(tokenizer).pos),
            );
            return false;
        }
        // Parse value.
        if !parse_value(stack_depth, tokenizer, out) {
            return false;
        }
    }
    ParserHandler::handle_map_end(out);
    CBORTokenizer::next(tokenizer);
    true
}

// =============================================================================
// cbor::parse_cbor - for receiving streaming parser events for CBOR messages
// =============================================================================

/// Parses a CBOR encoded message from |bytes|, sending events to
/// |out|. If an error occurs, sends |out->handle_error|, and parsing stops.
/// The client is responsible for discarding the already received information in
/// that case.
pub unsafe fn parse_cbor(bytes: span<u8, *const u8>, out: *mut ParserHandler) {
    if bytes.empty() {
        ParserHandler::handle_error(out, Status::with_error(Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 0));
        return;
    }
    rt::object!(tokenizer = CBORTokenizer::construct(bytes));
    if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ERROR_VALUE) {
        ParserHandler::handle_error(out, CBORTokenizer::status(tokenizer));
        return;
    }
    if !parse_value(/* stack_depth= */ 0, tokenizer, out) {
        return;
    }
    if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::DONE) {
        return;
    }
    if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ERROR_VALUE) {
        ParserHandler::handle_error(out, CBORTokenizer::status(tokenizer));
        return;
    }
    ParserHandler::handle_error(
        out,
        Status::with_error(Error::CBOR_TRAILING_JUNK, CBORTokenizer::status(tokenizer).pos),
    );
}

// =============================================================================
// cbor::AppendString8EntryToMap - for limited in-place editing of messages
// =============================================================================

// =============================================================================
// cbor::AppendString8EntryToMap - for limited in-place editing of messages
// =============================================================================

/// Modifies the |cbor| message by appending a new key/value entry at the end
/// of the map. Patches up the envelope size; Status.ok() iff successful.
/// If not successful, |cbor| may be corrupted after this call.
pub unsafe fn append_string8_entry_to_cbor_map(
    string8_key: span<u8, *const u8>,
    string8_value: span<u8, *const u8>,
    cbor: *mut vector<u8, allocator<u8>>,
) -> Status {
    let bytes = span::<u8, *const u8>::from_r_vector(cbor);
    rt::object!(tokenizer = CBORTokenizer::construct(bytes));
    if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ERROR_VALUE) {
        return CBORTokenizer::status(tokenizer);
    }
    if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ENVELOPE) {
        return Status::with_error(Error::CBOR_INVALID_ENVELOPE, 0);
    }
    let env_header = *CBORTokenizer::get_envelope_header(tokenizer);
    let old_size = vector::<u8, allocator<u8>>::size(cbor);
    if old_size != env_header.outer_size() {
        return Status::with_error(Error::CBOR_INVALID_ENVELOPE, 0);
    }
    if *CBORTokenizer::get_envelope_contents(tokenizer).index(0) != encode_indefinite_length_map_start() {
        return Status::with_error(Error::CBOR_MAP_START_EXPECTED, env_header.header_size());
    }
    if *bytes.index(bytes.size().wrapping_sub(1)) != encode_stop() {
        return Status::with_error(
            Error::CBOR_MAP_STOP_EXPECTED,
            vector::<u8, allocator<u8>>::size(cbor).wrapping_sub(1),
        );
    }
    // We generally accept envelope headers with size specified in all possible
    // widths, but when it comes to modifying, we only support the fixed 4 byte
    // widths that we produce.
    let byte_string_pos = if *bytes.index(1) == CBOR_ENVELOPE_TAG { 2i32 } else { 1i32 } as usize;
    if *bytes.index(byte_string_pos) != INITIAL_BYTE_FOR32_BIT_LENGTH_BYTE_STRING {
        return Status::with_error(Error::CBOR_INVALID_ENVELOPE, byte_string_pos);
    }
    vector::<u8, allocator<u8>>::pop_back(cbor);
    encode_string8(string8_key, cbor);
    encode_string8(string8_value, cbor);
    vector::<u8, allocator<u8>>::push_back_move_3(cbor, encode_stop());
    let new_envelope_size =
        env_header.content_size().wrapping_add(vector::<u8, allocator<u8>>::size(cbor).wrapping_sub(old_size));
    if new_envelope_size > u32::MAX as usize {
        return Status::with_error(Error::CBOR_ENVELOPE_SIZE_LIMIT_EXCEEDED, 0);
    }
    let mut out = vector::<u8, allocator<u8>>::begin_mut(cbor)
        .add(env_header.header_size() as isize)
        .sub(size_of::<i32>() as isize);
    *__wrap_iter::<*mut u8>::post_inc(&raw mut out, 0).deref() = ((new_envelope_size >> 24) & 0xff) as u8;
    *__wrap_iter::<*mut u8>::post_inc(&raw mut out, 0).deref() = ((new_envelope_size >> 16) & 0xff) as u8;
    *__wrap_iter::<*mut u8>::post_inc(&raw mut out, 0).deref() = ((new_envelope_size >> 8) & 0xff) as u8;
    *out.deref() = (new_envelope_size & 0xff) as u8;
    Status::new()
}

/// Safely extracts the value for |string8_key| from a CBOR encoded map wrapped
/// in an envelope. This is a shallow parser that skips unknown keys and
/// complex values. If the key is not found, or if it is found more than once,
/// or if it contains nested maps/arrays, returns an empty span.
/// Explicitly rejects duplicate keys and non-STRING8 values.
pub unsafe fn get_string8_value_from_map(
    message: span<u8, *const u8>,
    string8_key: span<u8, *const u8>,
) -> span<u8, *const u8> {
    rt::object!(tokenizer = CBORTokenizer::construct(message));
    if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ENVELOPE) {
        return span::<u8, *const u8>::new();
    }
    CBORTokenizer::enter_envelope(tokenizer);
    if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::MAP_START) {
        return span::<u8, *const u8>::new();
    }
    CBORTokenizer::next(tokenizer);
    let mut result = span::<u8, *const u8>::new();
    let mut found_key = false;
    let mut found_value = false;
    let mut is_key = true;
    while !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STOP)
        && !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::DONE)
        && !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ERROR_VALUE)
    {
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::MAP_START)
            || matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ARRAY_START)
        {
            return span::<u8, *const u8>::new();
        }
        if is_key {
            if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STRING8)
                && span_equals(CBORTokenizer::get_string8(tokenizer), string8_key)
            {
                if found_key {
                    // Duplicate key
                    return span::<u8, *const u8>::new();
                }
                found_key = true;
            }
        } else if found_key && !found_value {
            if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STRING8) {
                result = CBORTokenizer::get_string8(tokenizer);
            }
            found_value = true;
        }
        CBORTokenizer::next(tokenizer);
        is_key = !is_key;
    }
    if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STOP) {
        return span::<u8, *const u8>::new();
    }
    result
}

/// Safely checks if |key| exists in the top-level of a CBOR encoded map wrapped
/// in an envelope. Shallow parser that skips nested structures.
/// Returns true as soon as the key is found at the top level.
pub unsafe fn has_key_in_map(message: span<u8, *const u8>, key: span<u8, *const u8>) -> bool {
    rt::object!(tokenizer = CBORTokenizer::construct(message));
    if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ENVELOPE) {
        return false;
    }
    CBORTokenizer::enter_envelope(tokenizer);
    if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::MAP_START) {
        return false;
    }
    CBORTokenizer::next(tokenizer);
    let mut is_key = true;
    let mut nested_depth: usize = 0;
    while !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::DONE)
        && !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ERROR_VALUE)
    {
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STOP) {
            if nested_depth == 0 {
                break;
            }
            nested_depth -= 1;
            if nested_depth == 0 {
                is_key = !is_key;
            }
            CBORTokenizer::next(tokenizer);
            continue;
        }
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::MAP_START)
            || matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ARRAY_START)
        {
            nested_depth = nested_depth.wrapping_add(1);
            CBORTokenizer::next(tokenizer);
            continue;
        }
        if nested_depth > 0 {
            CBORTokenizer::next(tokenizer);
            continue;
        }
        if is_key {
            if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STRING8)
                && span_equals(CBORTokenizer::get_string8(tokenizer), key)
            {
                return true;
            }
        }
        CBORTokenizer::next(tokenizer);
        is_key = !is_key;
    }
    false
}
