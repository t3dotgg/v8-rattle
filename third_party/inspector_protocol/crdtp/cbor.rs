// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/cbor.cc, third_party/inspector_protocol/crdtp/cbor.h

use crate::lib::__fwd::span::dynamic_extent;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::unique_ptr::unique_ptr_ParserHandler;
use crate::lib::__vector::vector::{vector_EnvelopeEncoder, vector_JsType, vector_u16};
use crate::lib::span::__Cr_span_af3c9;
use crate::third_party::inspector_protocol::crdtp::parser_handler::{ParserHandler, ParserHandler_vtable};
use crate::third_party::inspector_protocol::crdtp::span::{SpanEquals_span_const_u8, SpanFrom_T};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status, StatusOr, error};

/// Indicates the number of bits the "initial byte" needs to be shifted to the
/// right after applying |kMajorTypeMask| to produce the major type in the
/// lowermost bits.
pub const kMajorTypeBitShift: u8 = 5;

/// Mask selecting the low-order 5 bits of the "initial byte", which is where
/// the additional information is encoded.
pub const kAdditionalInformationMask: u8 = 0x1f;

/// Mask selecting the high-order 3 bits of the "initial byte", which indicates
/// the major type of the encoded value.
pub const kMajorTypeMask: u8 = 0xe0;

/// Indicates the integer is in the following byte.
pub const kAdditionalInformation1Byte: u8 = 24;

/// Indicates the integer is in the next 2 bytes.
pub const kAdditionalInformation2Bytes: u8 = 25;

/// Indicates the integer is in the next 4 bytes.
pub const kAdditionalInformation4Bytes: u8 = 26;

/// Indicates the integer is in the next 8 bytes.
pub const kAdditionalInformation8Bytes: u8 = 27;

/// Encodes the initial byte, consisting of the |type| in the first 3 bits
/// followed by 5 bits of |additional_info|.
#[inline]
pub unsafe fn EncodeInitialByte(type_: MajorType, additional_info: u8) -> u8 {
    (type_ as u8 as i32).wrapping_shl(kMajorTypeBitShift as u32) as u8 | (additional_info & kAdditionalInformationMask)
}

/// TAG 24 indicates that what follows is a byte string which is
/// encoded in CBOR format. We use this as a wrapper for
/// maps and arrays, allowing us to skip them, because the
/// byte string carries its size (byte length).
/// https://tools.ietf.org/html/rfc7049#section-2.4.4.1
pub const kInitialByteForEnvelope: u8 = 216;

/// The standalone byte for "envelope" tag, to follow kInitialByteForEnvelope
/// in the correct implementation, as it is above in-tag value max (which is
/// also, confusingly, 24). See EnvelopeHeader::Parse() for more.
pub const kCBOREnvelopeTag: u8 = 24;

/// The initial byte for a byte string with at most 2^32 bytes
/// of payload. This is used for envelope encoding, even if
/// the byte string is shorter.
pub const kInitialByteFor32BitLengthByteString: u8 = 90;

/// See RFC 7049 Section 2.2.1, indefinite length arrays / maps have additional
/// info = 31.
pub const kInitialByteIndefiniteLengthArray: u8 = 159;

pub const kInitialByteIndefiniteLengthMap: u8 = 191;

/// See RFC 7049 Section 2.3, Table 1; this is used for finishing indefinite
/// length maps / arrays.
pub const kStopByte: u8 = 255;

/// See RFC 7049 Section 2.3, Table 2.
pub const kEncodedTrue: u8 = 245;

pub const kEncodedFalse: u8 = 244;

pub const kEncodedNull: u8 = 246;

pub const kInitialByteForDouble: u8 = 251;

/// See RFC 7049 Table 3 and Section 2.4.4.2. This is used as a prefix for
/// arbitrary binary data encoded as BYTE_STRING.
pub const kExpectedConversionToBase64Tag: u8 = 214;

/// Writes the bytes for |v| to |out|, starting with the most significant byte.
/// See also: https://commandcenter.blogspot.com/2012/04/byte-order-fallacy.html
pub unsafe fn WriteBytesMostSignificantByteFirst_u32(v: u32, out: *mut vector_JsType) {
    let mut shift_bytes = (size_of::<u32>() - 1) as i32;
    while shift_bytes >= 0 {
        vector_JsType::__Cr_push_back_T_780bf(out, (0xff & v.wrapping_shr(shift_bytes.wrapping_mul(8) as u32)) as u8);
        shift_bytes = shift_bytes.wrapping_sub(1);
    }
}

pub unsafe fn WriteBytesMostSignificantByteFirst_usize(v: usize, out: *mut vector_JsType) {
    let mut shift_bytes = (size_of::<usize>() - 1) as i32;
    while shift_bytes >= 0 {
        vector_JsType::__Cr_push_back_T_780bf(out, (0xff & v.wrapping_shr(shift_bytes.wrapping_mul(8) as u32)) as u8);
        shift_bytes = shift_bytes.wrapping_sub(1);
    }
}

pub unsafe fn WriteBytesMostSignificantByteFirst_u16(v: u16, out: *mut vector_JsType) {
    let mut shift_bytes = (size_of::<u16>() - 1) as i32;
    while shift_bytes >= 0 {
        vector_JsType::__Cr_push_back_T_780bf(
            out,
            (0xff & (v as i32).wrapping_shr(shift_bytes.wrapping_mul(8) as u32)) as u8,
        );
        shift_bytes = shift_bytes.wrapping_sub(1);
    }
}

/// Extracts sizeof(T) bytes from |in| to extract a value of type T
/// (e.g. uint64_t, uint32_t, ...), most significant byte first.
/// See also: https://commandcenter.blogspot.com/2012/04/byte-order-fallacy.html
pub unsafe fn ReadBytesMostSignificantByteFirst_u8(in_: __Cr_span_af3c9<u8, *const u8>) -> u8 {
    let mut result: u8 = 0;
    for shift_bytes in 0..size_of::<u8>() {
        result |= (*in_.__Cr_op_index_usize_const_0f167((size_of::<u8>() - 1).wrapping_sub(shift_bytes)) as i32)
            .wrapping_shl(shift_bytes.wrapping_mul(8) as u32) as u8;
    }
    result
}

pub unsafe fn ReadBytesMostSignificantByteFirst_u32(in_: __Cr_span_af3c9<u8, *const u8>) -> u32 {
    let mut result: u32 = 0;
    for shift_bytes in 0..size_of::<u32>() {
        result |= (*in_.__Cr_op_index_usize_const_0f167((size_of::<u32>() - 1).wrapping_sub(shift_bytes)) as u32)
            .wrapping_shl(shift_bytes.wrapping_mul(8) as u32);
    }
    result
}

pub unsafe fn ReadBytesMostSignificantByteFirst_usize(in_: __Cr_span_af3c9<u8, *const u8>) -> usize {
    let mut result: usize = 0;
    for shift_bytes in 0..size_of::<usize>() {
        result |= (*in_.__Cr_op_index_usize_const_0f167((size_of::<usize>() - 1).wrapping_sub(shift_bytes)) as usize)
            .wrapping_shl(shift_bytes.wrapping_mul(8) as u32);
    }
    result
}

pub unsafe fn ReadBytesMostSignificantByteFirst_u16(in_: __Cr_span_af3c9<u8, *const u8>) -> u16 {
    let mut result: u16 = 0;
    for shift_bytes in 0..size_of::<u16>() {
        result |= (*in_.__Cr_op_index_usize_const_0f167((size_of::<u16>() - 1).wrapping_sub(shift_bytes)) as i32)
            .wrapping_shl(shift_bytes.wrapping_mul(8) as u32) as u16;
    }
    result
}

/// Reads the start of a token with definitive size from |bytes|.
/// |type| is the major type as specified in RFC 7049 Section 2.1.
/// |value| is the payload (e.g. for MajorType::UNSIGNED) or is the size
/// (e.g. for BYTE_STRING).
/// If successful, returns the number of bytes read. Otherwise returns 0.
pub unsafe fn ReadTokenStart(bytes: __Cr_span_af3c9<u8, *const u8>, type_: *mut MajorType, value: *mut usize) -> usize {
    if bytes.empty() {
        return 0;
    }
    let initial_byte = *bytes.__Cr_op_index_usize_const_0f167(0);
    *type_ = ((initial_byte & kMajorTypeMask) as i32).wrapping_shr(kMajorTypeBitShift as u32);
    let additional_information = initial_byte & kAdditionalInformationMask;
    if additional_information < 24 {
        // Values 0-23 are encoded directly into the additional info of the
        // initial byte.
        *value = additional_information as usize;
        return 1;
    }
    if additional_information == kAdditionalInformation1Byte {
        // Values 24-255 are encoded with one initial byte, followed by the value.
        if bytes.size() < 2 {
            return 0;
        }
        *value = ReadBytesMostSignificantByteFirst_u8(bytes.__Cr_subspan_usize_usize_const_b53e7(1, dynamic_extent))
            as usize;
        return 2;
    }
    if additional_information == kAdditionalInformation2Bytes {
        // Values 256-65535: 1 initial byte + 2 bytes payload.
        if bytes.size() < 1 + size_of::<u16>() {
            return 0;
        }
        *value = ReadBytesMostSignificantByteFirst_u16(bytes.__Cr_subspan_usize_usize_const_b53e7(1, dynamic_extent))
            as usize;
        return 3;
    }
    if additional_information == kAdditionalInformation4Bytes {
        // 32 bit uint: 1 initial byte + 4 bytes payload.
        if bytes.size() < 1 + size_of::<u32>() {
            return 0;
        }
        *value = ReadBytesMostSignificantByteFirst_u32(bytes.__Cr_subspan_usize_usize_const_b53e7(1, dynamic_extent))
            as usize;
        return 5;
    }
    if additional_information == kAdditionalInformation8Bytes {
        // 64 bit uint: 1 initial byte + 8 bytes payload.
        if bytes.size() < 1 + size_of::<usize>() {
            return 0;
        }
        *value = ReadBytesMostSignificantByteFirst_usize(bytes.__Cr_subspan_usize_usize_const_b53e7(1, dynamic_extent));
        return 9;
    }
    0
}

/// Writes the start of a token with |type|. The |value| may indicate the size,
/// or it may be the payload if the value is an unsigned integer.
pub unsafe fn WriteTokenStart(type_: MajorType, value: usize, encoded: *mut vector_JsType) {
    if value < 24 {
        // Values 0-23 are encoded directly into the additional info of the
        // initial byte.
        vector_JsType::__Cr_push_back_T_780bf(encoded, EncodeInitialByte(type_, /* additional_info= */ value as u8));
        return;
    }
    if value <= u8::MAX as usize {
        // Values 24-255 are encoded with one initial byte, followed by the value.
        vector_JsType::__Cr_push_back_T_780bf(encoded, EncodeInitialByte(type_, kAdditionalInformation1Byte));
        vector_JsType::__Cr_push_back_T_780bf(encoded, value as u8);
        return;
    }
    if value <= u16::MAX as usize {
        // Values 256-65535: 1 initial byte + 2 bytes payload.
        vector_JsType::__Cr_push_back_T_780bf(encoded, EncodeInitialByte(type_, kAdditionalInformation2Bytes));
        WriteBytesMostSignificantByteFirst_u16(value as u16, encoded);
        return;
    }
    if value <= u32::MAX as usize {
        // 32 bit uint: 1 initial byte + 4 bytes payload.
        vector_JsType::__Cr_push_back_T_780bf(encoded, EncodeInitialByte(type_, kAdditionalInformation4Bytes));
        WriteBytesMostSignificantByteFirst_u32(value as u32, encoded);
        return;
    }
    // 64 bit uint: 1 initial byte + 8 bytes payload.
    vector_JsType::__Cr_push_back_T_780bf(encoded, EncodeInitialByte(type_, kAdditionalInformation8Bytes));
    WriteBytesMostSignificantByteFirst_usize(value, encoded);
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
pub unsafe fn IsCBORMessage(msg: __Cr_span_af3c9<u8, *const u8>) -> bool {
    msg.size() >= 4
        && *msg.__Cr_op_index_usize_const_0f167(0) == kInitialByteForEnvelope
        && (*msg.__Cr_op_index_usize_const_0f167(1) == kInitialByteFor32BitLengthByteString
            || (*msg.__Cr_op_index_usize_const_0f167(1) == kCBOREnvelopeTag
                && *msg.__Cr_op_index_usize_const_0f167(2) == kInitialByteFor32BitLengthByteString))
}

/// Performs a leightweight check of |msg|.
/// Disallows:
/// - Empty message
/// - Not starting with the two bytes 0xd8, 0x5a
/// - Empty envelope (all length bytes are 0)
/// - Not starting with a map after the envelope stanza
/// DevTools messages should pass this check.
pub unsafe fn CheckCBORMessage(msg: __Cr_span_af3c9<u8, *const u8>) -> Status {
    if msg.empty() {
        return Status::new_Error(error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 0);
    }
    if *msg.__Cr_op_index_usize_const_0f167(0) != kInitialByteForEnvelope {
        return Status::new_Error(error::CBOR_INVALID_START_BYTE, 0);
    }
    let mut status_or_header = EnvelopeHeader::Parse(msg);
    if !StatusOr::<EnvelopeHeader>::ok(&raw const status_or_header) {
        return *StatusOr::<EnvelopeHeader>::status(&raw const status_or_header);
    }
    let pos = (*StatusOr::<EnvelopeHeader>::op_deref(&raw mut status_or_header)).header_size();
    if *msg.__Cr_op_index_usize_const_0f167(pos) != EncodeIndefiniteLengthMapStart() {
        return Status::new_Error(error::CBOR_MAP_START_EXPECTED, pos);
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
pub unsafe fn EncodeTrue() -> u8 { kEncodedTrue }

pub unsafe fn EncodeFalse() -> u8 { kEncodedFalse }

pub unsafe fn EncodeNull() -> u8 { kEncodedNull }

pub unsafe fn EncodeIndefiniteLengthArrayStart() -> u8 { kInitialByteIndefiniteLengthArray }

pub unsafe fn EncodeIndefiniteLengthMapStart() -> u8 { kInitialByteIndefiniteLengthMap }

pub unsafe fn EncodeStop() -> u8 { kStopByte }

/// Encodes |value| as |UNSIGNED| (major type 0) iff >= 0, or |NEGATIVE|
/// (major type 1) iff < 0.
pub unsafe fn EncodeInt32(value: i32, out: *mut vector_JsType) {
    if value >= 0 {
        WriteTokenStart(major_type::UNSIGNED, value as usize, out);
    } else {
        let representation = value.wrapping_add(1).wrapping_neg() as usize;
        WriteTokenStart(major_type::NEGATIVE, representation, out);
    }
}

/// Encodes a UTF16 string as a BYTE_STRING (major type 2). Each utf16
/// character in |in| is emitted with most significant byte first,
/// appending to |out|.
pub unsafe fn EncodeString16(in_: __Cr_span_af3c9<u16, *const u16>, out: *mut vector_JsType) {
    let byte_length = in_.size_bytes();
    WriteTokenStart(major_type::BYTE_STRING, byte_length, out);
    // When emitting UTF16 characters, we always write the least significant byte
    // first; this is because it's the native representation for X86.
    // TODO(johannes): Implement a more efficient thing here later, e.g.
    // casting *iff* the machine has this byte order.
    // The wire format for UTF16 chars will probably remain the same
    // (least significant byte first) since this way we can have
    // golden files, unittests, etc. that port easily and universally.
    // See also:
    // https://commandcenter.blogspot.com/2012/04/byte-order-fallacy.html
    for two_bytes in rt::values(in_.begin().__i_, in_.__Cr_end_const_2c54d().__i_) {
        vector_JsType::__Cr_push_back_T_780bf(out, two_bytes as u8);
        vector_JsType::__Cr_push_back_T_780bf(out, (two_bytes as i32 >> 8) as u8);
    }
}

/// Encodes a UTF8 string |in| as STRING (major type 3).
pub unsafe fn EncodeString8(in_: __Cr_span_af3c9<u8, *const u8>, out: *mut vector_JsType) {
    WriteTokenStart(major_type::STRING, in_.size_bytes(), out);
    vector_JsType::__Cr_insert_T_T_T_542_3e311(
        out,
        __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(out)),
        in_.begin(),
        in_.__Cr_end_const_2c54d(),
    );
}

/// Encodes the given |latin1| string as STRING8.
/// If any non-ASCII character is present, it will be represented
/// as a 2 byte UTF8 sequence.
pub unsafe fn EncodeFromLatin1(latin1: __Cr_span_af3c9<u8, *const u8>, out: *mut vector_JsType) {
    let mut ii: usize = 0;
    while ii < latin1.size() {
        'next: {
            if *latin1.__Cr_op_index_usize_const_0f167(ii) <= 127 {
                break 'next;
            }
            // If there's at least one non-ASCII char, convert to UTF8.
            rt::local!(utf8, vector_JsType);
            vector_JsType::__Cr_ctor_T_T_211_49019(
                utf8,
                latin1.begin(),
                latin1.begin().__Cr_op_add_isize_const_3e81d(ii as isize),
            );
            let _utf8 = rt::guard(utf8);
            while ii < latin1.size() {
                if *latin1.__Cr_op_index_usize_const_0f167(ii) <= 127 {
                    vector_JsType::__Cr_push_back_T_7444b(utf8, *latin1.__Cr_op_index_usize_const_0f167(ii));
                } else {
                    // 0xC0 means it's a UTF8 sequence with 2 bytes.
                    vector_JsType::__Cr_push_back_T_780bf(
                        utf8,
                        ((*latin1.__Cr_op_index_usize_const_0f167(ii) as i32 >> 6) | 0xc0) as u8,
                    );
                    vector_JsType::__Cr_push_back_T_780bf(
                        utf8,
                        (*latin1.__Cr_op_index_usize_const_0f167(ii) | 0x80) & 0xbf,
                    );
                }
                ii = ii.wrapping_add(1);
            }
            EncodeString8(SpanFrom_T::<u8>(utf8), out);
            return;
        }
        ii = ii.wrapping_add(1);
    }
    EncodeString8(latin1, out);
}

/// Encodes the given |utf16| string as STRING8 if it's entirely US-ASCII.
/// Otherwise, encodes as STRING16.
pub unsafe fn EncodeFromUTF16(utf16: __Cr_span_af3c9<u16, *const u16>, out: *mut vector_JsType) {
    // If there's at least one non-ASCII char, encode as STRING16 (UTF16).
    for ch in rt::values(utf16.begin().__i_, utf16.__Cr_end_const_2c54d().__i_) {
        if ch <= 127 {
            continue;
        }
        EncodeString16(utf16, out);
        return;
    }
    // It's all US-ASCII, strip out every second byte and encode as UTF8.
    WriteTokenStart(major_type::STRING, utf16.size(), out);
    vector_JsType::insert___wrap_iter_const_u16_ptr_0(
        out,
        __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(out)),
        utf16.begin(),
        utf16.__Cr_end_const_2c54d(),
    );
}

/// Encodes arbitrary binary data in |in| as a BYTE_STRING (major type 2) with
/// definitive length, prefixed with tag 22 indicating expected conversion to
/// base64 (see RFC 7049, Table 3 and Section 2.4.4.2).
pub unsafe fn EncodeBinary(in_: __Cr_span_af3c9<u8, *const u8>, out: *mut vector_JsType) {
    vector_JsType::__Cr_push_back_T_7444b(out, kExpectedConversionToBase64Tag);
    let byte_length = in_.size_bytes();
    WriteTokenStart(major_type::BYTE_STRING, byte_length, out);
    vector_JsType::__Cr_insert_T_T_T_542_3e311(
        out,
        __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(out)),
        in_.begin(),
        in_.__Cr_end_const_2c54d(),
    );
}

/// A double is encoded with a specific initial byte
/// (kInitialByteForDouble) plus the 64 bits of payload for its value.
pub const kEncodedDoubleSize: usize = 1 + size_of::<usize>();

/// Encodes / decodes a double as Major type 7 (SIMPLE_VALUE),
/// with additional info = 27, followed by 8 bytes in big endian.
pub unsafe fn EncodeDouble(value: f64, out: *mut vector_JsType) {
    // The additional_info=27 indicates 64 bits for the double follow.
    // See RFC 7049 Section 2.3, Table 1.
    vector_JsType::__Cr_push_back_T_7444b(out, kInitialByteForDouble);
    let mut reinterpret = rt::room!(EncodeDouble_Union);
    reinterpret.from_double = value;
    WriteBytesMostSignificantByteFirst_usize(*reinterpret.to_uint64(), out);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDouble_Union {
    pub from_double: f64,
}

impl EncodeDouble_Union {
    #[inline(always)]
    pub unsafe fn to_uint64(&self) -> *mut usize { &raw const *self as *mut usize }
}

impl EnvelopeEncoder {
    // =============================================================================
    // cbor::EnvelopeEncoder - for wrapping submessages
    // =============================================================================

    /// Emits the envelope start bytes and records the position for the
    /// byte size in |byte_size_pos_|. Also emits empty bytes for the
    /// byte sisze so that encoding can continue.
    pub unsafe fn EncodeStart(this: *mut Self, out: *mut vector_JsType) {
        vector_JsType::__Cr_push_back_T_7444b(out, kInitialByteForEnvelope);
        vector_JsType::__Cr_push_back_T_7444b(out, kCBOREnvelopeTag);
        vector_JsType::__Cr_push_back_T_7444b(out, kInitialByteFor32BitLengthByteString);
        (*this).byte_size_pos_ = vector_JsType::size(out);
        vector_JsType::__Cr_resize_usize_cfbe3(out, vector_JsType::size(out).wrapping_add(size_of::<u32>()));
    }

    /// This records the current size in |out| at position byte_size_pos_.
    /// Returns true iff successful.
    pub unsafe fn EncodeStop(this: *mut Self, out: *mut vector_JsType) -> bool {
        // The byte size is the size of the payload, that is, all the
        // bytes that were written past the byte size position itself.
        let byte_size = vector_JsType::size(out).wrapping_sub((*this).byte_size_pos_.wrapping_add(size_of::<u32>()));
        // We store exactly 4 bytes, so at most INT32MAX, with most significant
        // byte first.
        if byte_size > u32::MAX as usize {
            return false;
        }
        let mut shift_bytes = (size_of::<u32>() - 1) as i32;
        while shift_bytes >= 0 {
            let v_1 = (*this).byte_size_pos_;
            (*this).byte_size_pos_ = v_1.wrapping_add(1);
            *vector_JsType::op_index(out, v_1) =
                (0xff & byte_size.wrapping_shr(shift_bytes.wrapping_mul(8) as u32)) as u8;
            shift_bytes = shift_bytes.wrapping_sub(1);
        }
        true
    }
}

impl EnvelopeHeader {
    /// Parse envelope. Implies that `in` accomodates the entire size of envelope.
    pub unsafe fn Parse(in_: __Cr_span_af3c9<u8, *const u8>) -> StatusOr<Self> {
        let mut header_or_status = Self::ParseFromFragment(in_);
        if !StatusOr::<Self>::ok(&raw const header_or_status) {
            return header_or_status;
        }
        if (*StatusOr::<Self>::op_deref(&raw mut header_or_status)).outer_size() > in_.size() {
            return StatusOr::<Self>::v8_crdtp_new_Status_ref_ccc29(Status::new_Error(
                error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH,
                in_.size(),
            ));
        }
        header_or_status
    }

    /// Parse envelope, but allow `in` to only include the beginning of the
    /// envelope.
    pub unsafe fn ParseFromFragment(in_: __Cr_span_af3c9<u8, *const u8>) -> StatusOr<Self> {
        // Our copy of StatusOr<> requires explicit constructor.
        // for envelope tag
        // for byte string
        let kMinEnvelopeSize: usize = 2 + 1 + 1; // for contents, a map or an array
        if in_.size() < kMinEnvelopeSize {
            return StatusOr::<Self>::v8_crdtp_new_Status_ref_ccc29(Status::new_Error(
                error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE,
                in_.size(),
            ));
        }
        let mut offset: usize = 1;
        // TODO(caseq): require this! We're currently accepting both a legacy,
        // non spec-compliant envelope tag (that this implementation still currently
        // produces), as well as a well-formed two-byte tag that a correct
        // implementation should emit.
        if *in_.__Cr_op_index_usize_const_0f167(offset) == kCBOREnvelopeTag {
            offset = offset.wrapping_add(1);
        }
        let mut type_: MajorType = 0;
        let mut size: usize = 0;
        let string_header_size = ReadTokenStart(
            in_.__Cr_subspan_usize_usize_const_b53e7(offset, dynamic_extent),
            &raw mut type_,
            &raw mut size,
        );
        if string_header_size == 0 {
            return StatusOr::<Self>::v8_crdtp_new_Status_ref_ccc29(Status::new_Error(
                error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE,
                in_.size(),
            ));
        }
        if type_ != major_type::BYTE_STRING {
            return StatusOr::<Self>::v8_crdtp_new_Status_ref_ccc29(Status::new_Error(
                error::CBOR_INVALID_ENVELOPE,
                offset,
            ));
        }
        // Do not allow empty envelopes -- at least an empty map/array should fit.
        if size == 0 {
            return StatusOr::<Self>::v8_crdtp_new_Status_ref_ccc29(Status::new_Error(
                error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE,
                offset.wrapping_add(string_header_size),
            ));
        }
        if size > u32::MAX as usize {
            return StatusOr::<Self>::v8_crdtp_new_Status_ref_ccc29(Status::new_Error(
                error::CBOR_INVALID_ENVELOPE,
                offset,
            ));
        }
        offset = offset.wrapping_add(string_header_size);
        StatusOr::<Self>::new_EnvelopeHeader_ref(Self::new_usize(offset, size))
    }
}

// =============================================================================
// cbor::NewCBOREncoder - for encoding from a streaming parser
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CBOREncoder {
    pub base: ParserHandler,
    pub out_: *mut vector_JsType,
    pub envelopes_: vector_EnvelopeEncoder,
    pub status_: *mut Status,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CBOREncoder_vtable {
    pub destroy: unsafe fn(*mut CBOREncoder),
    pub delete: unsafe fn(*mut CBOREncoder),
    pub HandleMapBegin: unsafe fn(*mut CBOREncoder),
    pub HandleMapEnd: unsafe fn(*mut CBOREncoder),
    pub HandleArrayBegin: unsafe fn(*mut CBOREncoder),
    pub HandleArrayEnd: unsafe fn(*mut CBOREncoder),
    pub HandleString8: unsafe fn(*mut CBOREncoder, __Cr_span_af3c9<u8, *const u8>),
    pub HandleString16: unsafe fn(*mut CBOREncoder, __Cr_span_af3c9<u16, *const u16>),
    pub HandleBinary: unsafe fn(*mut CBOREncoder, __Cr_span_af3c9<u8, *const u8>),
    pub HandleDouble: unsafe fn(*mut CBOREncoder, f64),
    pub HandleInt32: unsafe fn(*mut CBOREncoder, i32),
    pub HandleBool: unsafe fn(*mut CBOREncoder, bool),
    pub HandleNull: unsafe fn(*mut CBOREncoder),
    pub HandleError: unsafe fn(*mut CBOREncoder, Status),
}

pub static CBOREncoder_VTABLE: rt::Const<(rt::VTable<CBOREncoder_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CBOREncoder_vtable {
        destroy: CBOREncoder::dtor,
        delete: |p0| unsafe {
            CBOREncoder::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        HandleMapBegin: CBOREncoder::HandleMapBegin,
        HandleMapEnd: CBOREncoder::HandleMapEnd,
        HandleArrayBegin: CBOREncoder::HandleArrayBegin,
        HandleArrayEnd: CBOREncoder::HandleArrayEnd,
        HandleString8: CBOREncoder::HandleString8,
        HandleString16: CBOREncoder::HandleString16,
        HandleBinary: CBOREncoder::HandleBinary,
        HandleDouble: CBOREncoder::HandleDouble,
        HandleInt32: CBOREncoder::HandleInt32,
        HandleBool: CBOREncoder::HandleBool,
        HandleNull: CBOREncoder::HandleNull,
        HandleError: CBOREncoder::HandleError,
    },
},));

impl CBOREncoder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CBOREncoder_VTABLE.0.0.slots as *const rt::Table;
        vector_EnvelopeEncoder::__Cr_dtor_6810b(&raw mut (*this).envelopes_);
        ParserHandler::dtor(this as *mut ParserHandler);
    }

    #[inline]
    pub unsafe fn new(out: *mut vector_JsType, status: *mut Status) -> Self {
        let mut this =
            Self { base: ParserHandler::new(), out_: out, envelopes_: vector_EnvelopeEncoder::new(), status_: status };
        this.base.vptr = &raw const CBOREncoder_VTABLE.0.0.slots as *const rt::Table;
        *this.status_ = Status::new();
        this
    }

    #[inline]
    pub unsafe fn HandleMapBegin(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        vector_EnvelopeEncoder::__Cr_emplace_back_1091_c86c4(&raw mut (*this).envelopes_);
        EnvelopeEncoder::EncodeStart(vector_EnvelopeEncoder::back(&raw mut (*this).envelopes_), (*this).out_);
        vector_JsType::__Cr_push_back_T_7444b((*this).out_, kInitialByteIndefiniteLengthMap);
    }

    #[inline]
    pub unsafe fn HandleMapEnd(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        vector_JsType::__Cr_push_back_T_7444b((*this).out_, kStopByte);
        if !EnvelopeEncoder::EncodeStop(vector_EnvelopeEncoder::back(&raw mut (*this).envelopes_), (*this).out_) {
            Self::HandleError(
                this,
                Status::new_Error(error::CBOR_ENVELOPE_SIZE_LIMIT_EXCEEDED, vector_JsType::size((*this).out_)),
            );
            return;
        }
        vector_EnvelopeEncoder::__Cr_pop_back_a6347(&raw mut (*this).envelopes_);
    }

    #[inline]
    pub unsafe fn HandleArrayBegin(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        vector_EnvelopeEncoder::__Cr_emplace_back_1091_c86c4(&raw mut (*this).envelopes_);
        EnvelopeEncoder::EncodeStart(vector_EnvelopeEncoder::back(&raw mut (*this).envelopes_), (*this).out_);
        vector_JsType::__Cr_push_back_T_7444b((*this).out_, kInitialByteIndefiniteLengthArray);
    }

    #[inline]
    pub unsafe fn HandleArrayEnd(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        vector_JsType::__Cr_push_back_T_7444b((*this).out_, kStopByte);
        if !EnvelopeEncoder::EncodeStop(vector_EnvelopeEncoder::back(&raw mut (*this).envelopes_), (*this).out_) {
            Self::HandleError(
                this,
                Status::new_Error(error::CBOR_ENVELOPE_SIZE_LIMIT_EXCEEDED, vector_JsType::size((*this).out_)),
            );
            return;
        }
        vector_EnvelopeEncoder::__Cr_pop_back_a6347(&raw mut (*this).envelopes_);
    }

    #[inline]
    pub unsafe fn HandleString8(this: *mut Self, chars: __Cr_span_af3c9<u8, *const u8>) {
        if !(*(*this).status_).ok() {
            return;
        }
        EncodeString8(chars, (*this).out_);
    }

    #[inline]
    pub unsafe fn HandleString16(this: *mut Self, chars: __Cr_span_af3c9<u16, *const u16>) {
        if !(*(*this).status_).ok() {
            return;
        }
        EncodeFromUTF16(chars, (*this).out_);
    }

    #[inline]
    pub unsafe fn HandleBinary(this: *mut Self, bytes: __Cr_span_af3c9<u8, *const u8>) {
        if !(*(*this).status_).ok() {
            return;
        }
        EncodeBinary(bytes, (*this).out_);
    }

    #[inline]
    pub unsafe fn HandleDouble(this: *mut Self, value: f64) {
        if !(*(*this).status_).ok() {
            return;
        }
        EncodeDouble(value, (*this).out_);
    }

    #[inline]
    pub unsafe fn HandleInt32(this: *mut Self, value: i32) {
        if !(*(*this).status_).ok() {
            return;
        }
        EncodeInt32(value, (*this).out_);
    }

    #[inline]
    pub unsafe fn HandleBool(this: *mut Self, value: bool) {
        if !(*(*this).status_).ok() {
            return;
        }
        // See RFC 7049 Section 2.3, Table 2.
        vector_JsType::__Cr_push_back_T_7444b((*this).out_, if value { kEncodedTrue } else { kEncodedFalse });
    }

    #[inline]
    pub unsafe fn HandleNull(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        // See RFC 7049 Section 2.3, Table 2.
        vector_JsType::__Cr_push_back_T_7444b((*this).out_, kEncodedNull);
    }

    #[inline]
    pub unsafe fn HandleError(this: *mut Self, error: Status) {
        if !(*(*this).status_).ok() {
            return;
        }
        *(*this).status_ = error;
        vector_JsType::__Cr_clear_b473f((*this).out_);
    }
}

// =============================================================================
// cbor::NewCBOREncoder - for encoding from a streaming parser
// =============================================================================

/// This can be used to convert to CBOR, by passing the return value to a parser
/// that drives it. The handler will encode into |out|, and iff an error occurs
/// it will set |status| to an error and clear |out|. Otherwise, |status.ok()|
/// will be |true|.
pub unsafe fn NewCBOREncoder(out: *mut vector_JsType, status: *mut Status) -> unique_ptr_ParserHandler {
    unique_ptr_ParserHandler::new_165(rt::new_at(
        rt::operator_new(size_of::<CBOREncoder>()) as *mut CBOREncoder,
        CBOREncoder::new(out, status),
    ) as *mut ParserHandler)
}

impl CBORTokenizer {
    // =============================================================================
    // cbor::CBORTokenizer - for parsing individual CBOR items
    // =============================================================================

    pub unsafe fn ctor(this: *mut Self, bytes: __Cr_span_af3c9<u8, *const u8>) {
        (*this).bytes_ = bytes;
        (*this).status_ = Status::new_Error(error::OK, 0);
        (*this).token_byte_length_ = 0;
        (*this).envelope_header_ = EnvelopeHeader::new();
        Self::ReadNextToken(this);
    }

    pub unsafe fn dtor(this: *mut Self) {}

    /// Identifies the current token that we're looking at,
    /// or ERROR_VALUE (in which ase ::Status() has details)
    /// or DONE (if we're past the last token).
    pub unsafe fn TokenTag(this: *const Self) -> CBORTokenTag { (*this).token_tag_ }

    /// Advances to the next token.
    pub unsafe fn Next(this: *mut Self) {
        if (*this).token_tag_ == cbor_token_tag::ERROR_VALUE || (*this).token_tag_ == cbor_token_tag::DONE {
            return;
        }
        Self::ReadNextToken(this);
    }

    /// Can only be called if TokenTag() == CBORTokenTag::ENVELOPE.
    /// While Next() would skip past the entire envelope / what it's
    /// wrapping, EnterEnvelope positions the cursor inside of the envelope,
    /// letting the client explore the nested structure.
    pub unsafe fn EnterEnvelope(this: *mut Self) {
        (*this).token_byte_length_ = (*Self::GetEnvelopeHeader(this)).header_size();
        Self::ReadNextToken(this);
    }

    /// If TokenTag() is CBORTokenTag::ERROR_VALUE, then Status().error describes
    /// the error more precisely; otherwise it'll be set to Error::OK.
    /// In either case, Status().pos is the current position.
    pub unsafe fn Status(this: *const Self) -> Status { (*this).status_ }

    // The following methods retrieve the token values. They can only
    // be called if TokenTag() matches.

    // The following accessor functions ::GetInt32, ::GetDouble,
    // ::GetString8, ::GetString16WireRep, ::GetBinary, ::GetEnvelopeContents
    // assume that a particular token was recognized in ::ReadNextToken.
    // That's where all the error checking is done. By design,
    // the accessors (assuming the token was recognized) never produce
    // an error.

    /// To be called only if ::TokenTag() == CBORTokenTag::INT32.
    pub unsafe fn GetInt32(this: *const Self) -> i32 {
        // The range checks happen in ::ReadNextToken().
        (if (*this).token_start_type_ == major_type::UNSIGNED {
            (*this).token_start_internal_value_
        } else {
            ((*this).token_start_internal_value_ as isize).wrapping_neg().wrapping_sub(1) as usize
        }) as i32
    }

    /// To be called only if ::TokenTag() == CBORTokenTag::DOUBLE.
    pub unsafe fn GetDouble(this: *const Self) -> f64 {
        let mut reinterpret = rt::room!(CBORTokenizer_GetDouble_Union);
        reinterpret.from_uint64 = ReadBytesMostSignificantByteFirst_usize(
            (*this).bytes_.__Cr_subspan_usize_usize_const_b53e7((*this).status_.pos.wrapping_add(1), dynamic_extent),
        );
        *reinterpret.to_double()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CBORTokenizer_GetDouble_Union {
    pub from_uint64: usize,
}

impl CBORTokenizer_GetDouble_Union {
    #[inline(always)]
    pub unsafe fn to_double(&self) -> *mut f64 { &raw const *self as *mut f64 }
}

impl CBORTokenizer {
    /// To be called only if ::TokenTag() == CBORTokenTag::STRING8.
    pub unsafe fn GetString8(this: *const Self) -> __Cr_span_af3c9<u8, *const u8> {
        let length = (*this).token_start_internal_value_;
        (*this).bytes_.__Cr_subspan_usize_usize_const_b53e7(
            (*this).status_.pos.wrapping_add((*this).token_byte_length_.wrapping_sub(length)),
            length,
        )
    }

    /// Wire representation for STRING16 is low byte first (little endian).
    /// To be called only if ::TokenTag() == CBORTokenTag::STRING16. The result is
    /// guaranteed to have even length.
    pub unsafe fn GetString16WireRep(this: *const Self) -> __Cr_span_af3c9<u8, *const u8> {
        let length = (*this).token_start_internal_value_;
        (*this).bytes_.__Cr_subspan_usize_usize_const_b53e7(
            (*this).status_.pos.wrapping_add((*this).token_byte_length_.wrapping_sub(length)),
            length,
        )
    }

    /// To be called only if ::TokenTag() == CBORTokenTag::BINARY.
    pub unsafe fn GetBinary(this: *const Self) -> __Cr_span_af3c9<u8, *const u8> {
        let length = (*this).token_start_internal_value_;
        (*this).bytes_.__Cr_subspan_usize_usize_const_b53e7(
            (*this).status_.pos.wrapping_add((*this).token_byte_length_.wrapping_sub(length)),
            length,
        )
    }

    /// To be called only if ::TokenTag() == CBORTokenTag::ENVELOPE.
    /// Returns the envelope including its payload; message which
    /// can be passed to the CBORTokenizer constructor, which will
    /// then see the envelope token first (looking at it a second time,
    /// basically).
    pub unsafe fn GetEnvelope(this: *const Self) -> __Cr_span_af3c9<u8, *const u8> {
        (*this)
            .bytes_
            .__Cr_subspan_usize_usize_const_b53e7((*this).status_.pos, (*Self::GetEnvelopeHeader(this)).outer_size())
    }

    /// To be called only if ::TokenTag() == CBORTokenTag::ENVELOPE.
    /// Returns only the payload inside the envelope, e.g., a map
    /// or an array. This is not a complete message by our
    /// IsCBORMessage definition, since it doesn't include the
    /// enclosing envelope (the header, basically).
    pub unsafe fn GetEnvelopeContents(this: *const Self) -> __Cr_span_af3c9<u8, *const u8> {
        let header = Self::GetEnvelopeHeader(this);
        (*this).bytes_.__Cr_subspan_usize_usize_const_b53e7(
            (*this).status_.pos.wrapping_add((*header).header_size()),
            (*header).content_size(),
        )
    }

    /// To be called only if ::TokenTag() == CBORTokenTag::ENVELOPE.
    /// Returns the envelope header.
    pub unsafe fn GetEnvelopeHeader(this: *const Self) -> *const EnvelopeHeader { &raw const (*this).envelope_header_ }
}

/// All error checking happens in ::ReadNextToken, so that the accessors
/// can avoid having to carry an error return value.
///
/// With respect to checking the encoded lengths of strings, arrays, etc:
/// On the wire, CBOR uses 1,2,4, and 8 byte unsigned integers, so
/// we initially read them as uint64_t, usually into token_start_internal_value_.
///
/// However, since these containers have a representation on the machine,
/// we need to do corresponding size computations on the input byte array,
/// output span (e.g. the payload for a string), etc., and size_t is
/// machine specific (in practice either 32 bit or 64 bit).
///
/// Further, we must avoid overflowing size_t. Therefore, we use this
/// kMaxValidLength constant to:
/// - Reject values that are larger than the architecture specific
///   max size_t (differs between 32 bit and 64 bit arch).
/// - Reserve at least one bit so that we can check against overflows
///   when adding lengths (array / string length / etc.); we do this by
///   ensuring that the inputs to an addition are <= kMaxValidLength,
///   and then checking whether the sum went past it.
///
/// See also
/// https://chromium.googlesource.com/chromium/src/+/main/docs/security/integer-semantics.md
pub const kMaxValidLength: usize = 0x3fffffffffffffff;

impl CBORTokenizer {
    pub unsafe fn ReadNextToken(this: *mut Self) {
        (*this).status_.pos = (*this).status_.pos.wrapping_add((*this).token_byte_length_);
        (*this).status_.error = error::OK;
        (*this).envelope_header_ = EnvelopeHeader::new();
        if (*this).status_.pos >= (*this).bytes_.size() {
            (*this).token_tag_ = cbor_token_tag::DONE;
            return;
        }
        let remaining_bytes = (*this).bytes_.size().wrapping_sub((*this).status_.pos);
        match *(*this).bytes_.__Cr_op_index_usize_const_0f167((*this).status_.pos) {
            kStopByte => {
                Self::SetToken(this, cbor_token_tag::STOP, 1);
            }
            kInitialByteIndefiniteLengthMap => {
                Self::SetToken(this, cbor_token_tag::MAP_START, 1);
            }
            kInitialByteIndefiniteLengthArray => {
                Self::SetToken(this, cbor_token_tag::ARRAY_START, 1);
            }
            kEncodedTrue => {
                Self::SetToken(this, cbor_token_tag::TRUE_VALUE, 1);
            }
            kEncodedFalse => {
                Self::SetToken(this, cbor_token_tag::FALSE_VALUE, 1);
            }
            kEncodedNull => {
                Self::SetToken(this, cbor_token_tag::NULL_VALUE, 1);
            }
            kExpectedConversionToBase64Tag => {
                // BINARY
                let bytes_read = ReadTokenStart(
                    (*this)
                        .bytes_
                        .__Cr_subspan_usize_usize_const_b53e7((*this).status_.pos.wrapping_add(1), dynamic_extent),
                    &raw mut (*this).token_start_type_,
                    &raw mut (*this).token_start_internal_value_,
                );
                if bytes_read == 0
                    || (*this).token_start_type_ != major_type::BYTE_STRING
                    || (*this).token_start_internal_value_ > kMaxValidLength
                {
                    Self::SetError(this, error::CBOR_INVALID_BINARY);
                    return;
                }
                // tag before token start:
                // token start:
                let token_byte_length = (*this).token_start_internal_value_.wrapping_add(1).wrapping_add(bytes_read);
                if token_byte_length > remaining_bytes {
                    Self::SetError(this, error::CBOR_INVALID_BINARY);
                    return;
                }
                Self::SetToken(this, cbor_token_tag::BINARY, token_byte_length);
            }
            kInitialByteForDouble => {
                // DOUBLE
                if kEncodedDoubleSize > remaining_bytes {
                    Self::SetError(this, error::CBOR_INVALID_DOUBLE);
                    return;
                }
                Self::SetToken(this, cbor_token_tag::DOUBLE, kEncodedDoubleSize);
            }
            kInitialByteForEnvelope => {
                // ENVELOPE
                let mut status_or_header = EnvelopeHeader::Parse(
                    (*this).bytes_.__Cr_subspan_usize_usize_const_b53e7((*this).status_.pos, dynamic_extent),
                );
                if !StatusOr::<EnvelopeHeader>::ok(&raw const status_or_header) {
                    (*this).status_.pos = (*this)
                        .status_
                        .pos
                        .wrapping_add((*StatusOr::<EnvelopeHeader>::status(&raw const status_or_header)).pos);
                    Self::SetError(this, (*StatusOr::<EnvelopeHeader>::status(&raw const status_or_header)).error);
                    return;
                }
                (*this).envelope_header_ = *StatusOr::<EnvelopeHeader>::op_deref(&raw mut status_or_header);
                Self::SetToken(this, cbor_token_tag::ENVELOPE, (*this).envelope_header_.outer_size());
            }
            _ => {
                let bytes_read = ReadTokenStart(
                    (*this).bytes_.__Cr_subspan_usize_usize_const_b53e7((*this).status_.pos, dynamic_extent),
                    &raw mut (*this).token_start_type_,
                    &raw mut (*this).token_start_internal_value_,
                );
                match (*this).token_start_type_ {
                    // INT32.
                    major_type::UNSIGNED => {
                        // INT32 is a signed int32 (int32 makes sense for the
                        // inspector protocol, it's not a CBOR limitation), so we check
                        // against the signed max, so that the allowable values are
                        // 0, 1, 2, ... 2^31 - 1.
                        if bytes_read == 0 || (i32::MAX as usize) < (*this).token_start_internal_value_ {
                            Self::SetError(this, error::CBOR_INVALID_INT32);
                            return;
                        }
                        Self::SetToken(this, cbor_token_tag::INT32, bytes_read);
                    }
                    major_type::NEGATIVE => {
                        // INT32.
                        // INT32 is a signed int32 (int32 makes sense for the
                        // inspector protocol, it's not a CBOR limitation); in CBOR, the
                        // negative values for INT32 are represented as NEGATIVE, that is, -1
                        // INT32 is represented as 1 << 5 | 0 (major type 1, additional info
                        // value 0).
                        // The represented allowed values range is -1 to -2^31.
                        // They are mapped into the encoded range of 0 to 2^31-1.
                        // We check the payload in token_start_internal_value_ against
                        // that range (2^31-1 is also known as
                        // std::numeric_limits<int32_t>::max()).
                        if bytes_read == 0 || (*this).token_start_internal_value_ > i32::MAX as usize {
                            Self::SetError(this, error::CBOR_INVALID_INT32);
                            return;
                        }
                        Self::SetToken(this, cbor_token_tag::INT32, bytes_read);
                    }
                    major_type::STRING => {
                        // STRING8.
                        if bytes_read == 0 || (*this).token_start_internal_value_ > kMaxValidLength {
                            Self::SetError(this, error::CBOR_INVALID_STRING8);
                            return;
                        }
                        let token_byte_length = (*this).token_start_internal_value_.wrapping_add(bytes_read);
                        if token_byte_length > remaining_bytes {
                            Self::SetError(this, error::CBOR_INVALID_STRING8);
                            return;
                        }
                        Self::SetToken(this, cbor_token_tag::STRING8, token_byte_length);
                    }
                    major_type::BYTE_STRING => {
                        // STRING16.
                        // Length must be divisible by 2 since UTF16 is 2 bytes per
                        // character, hence the &1 check.
                        if bytes_read == 0
                            || (*this).token_start_internal_value_ > kMaxValidLength
                            || ((*this).token_start_internal_value_ & 1) != 0
                        {
                            Self::SetError(this, error::CBOR_INVALID_STRING16);
                            return;
                        }
                        let token_byte_length = (*this).token_start_internal_value_.wrapping_add(bytes_read);
                        if token_byte_length > remaining_bytes {
                            Self::SetError(this, error::CBOR_INVALID_STRING16);
                            return;
                        }
                        Self::SetToken(this, cbor_token_tag::STRING16, token_byte_length);
                    }
                    major_type::ARRAY | major_type::MAP | major_type::TAG | major_type::SIMPLE_VALUE => {
                        Self::SetError(this, error::CBOR_UNSUPPORTED_VALUE);
                    }
                    _ => {}
                }
            }
        }
    }

    pub unsafe fn SetToken(this: *mut Self, token_tag: CBORTokenTag, token_byte_length: usize) {
        (*this).token_tag_ = token_tag;
        (*this).token_byte_length_ = token_byte_length;
    }

    pub unsafe fn SetError(this: *mut Self, error: Error) {
        (*this).token_tag_ = cbor_token_tag::ERROR_VALUE;
        (*this).status_.error = error;
    }
}

// =============================================================================
// cbor::ParseCBOR - for receiving streaming parser events for CBOR messages
// =============================================================================

/// When parsing CBOR, we limit recursion depth for objects and arrays
/// to this constant.
pub const kStackLimit: i32 = 300;

pub unsafe fn ParseUTF16String(tokenizer: *mut CBORTokenizer, out: *mut ParserHandler) {
    let mut value = vector_u16::new();
    let _value = rt::guard(&raw mut value);
    let rep = CBORTokenizer::GetString16WireRep(tokenizer);
    let mut ii: usize = 0;
    while ii < rep.size() {
        vector_u16::__Cr_push_back_T_780bf(
            &raw mut value,
            ((*rep.__Cr_op_index_usize_const_0f167(ii.wrapping_add(1)) as u16) << 8)
                | *rep.__Cr_op_index_usize_const_0f167(ii) as u16,
        );
        ii = ii.wrapping_add(2);
    }
    ((**(out as *const *const ParserHandler_vtable)).HandleString16)(
        out,
        __Cr_span_af3c9::<u16, *const u16>::__Cr_new_T_465_12c53(&raw mut value),
    );
    CBORTokenizer::Next(tokenizer);
}

pub unsafe fn ParseUTF8String(tokenizer: *mut CBORTokenizer, out: *mut ParserHandler) -> bool {
    ((**(out as *const *const ParserHandler_vtable)).HandleString8)(out, CBORTokenizer::GetString8(tokenizer));
    CBORTokenizer::Next(tokenizer);
    true
}

pub unsafe fn ParseEnvelope(stack_depth: i32, tokenizer: *mut CBORTokenizer, out: *mut ParserHandler) -> bool {
    // Before we enter the envelope, we save the position that we
    // expect to see after we're done parsing the envelope contents.
    // This way we can compare and produce an error if the contents
    // didn't fit exactly into the envelope length.
    let pos_past_envelope =
        CBORTokenizer::Status(tokenizer).pos.wrapping_add((*CBORTokenizer::GetEnvelopeHeader(tokenizer)).outer_size());
    CBORTokenizer::EnterEnvelope(tokenizer);
    match CBORTokenizer::TokenTag(tokenizer) {
        cbor_token_tag::ERROR_VALUE => {
            ((**(out as *const *const ParserHandler_vtable)).HandleError)(out, CBORTokenizer::Status(tokenizer));
            return false;
        }
        cbor_token_tag::MAP_START => {
            if !ParseMap(stack_depth.wrapping_add(1), tokenizer, out) {
                return false;
            }
        }
        cbor_token_tag::ARRAY_START => {
            if !ParseArray(stack_depth.wrapping_add(1), tokenizer, out) {
                return false;
            }
        }
        _ => {
            ((**(out as *const *const ParserHandler_vtable)).HandleError)(
                out,
                Status::new_Error(error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE, CBORTokenizer::Status(tokenizer).pos),
            );
            return false;
        }
    }
    // The contents of the envelope parsed OK, now check that we're at
    // the expected position.
    if pos_past_envelope != CBORTokenizer::Status(tokenizer).pos {
        ((**(out as *const *const ParserHandler_vtable)).HandleError)(
            out,
            Status::new_Error(error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, CBORTokenizer::Status(tokenizer).pos),
        );
        return false;
    }
    true
}

pub unsafe fn ParseValue(stack_depth: i32, tokenizer: *mut CBORTokenizer, out: *mut ParserHandler) -> bool {
    if stack_depth > kStackLimit {
        ((**(out as *const *const ParserHandler_vtable)).HandleError)(
            out,
            Status::new_Error(error::CBOR_STACK_LIMIT_EXCEEDED, CBORTokenizer::Status(tokenizer).pos),
        );
        return false;
    }
    match CBORTokenizer::TokenTag(tokenizer) {
        cbor_token_tag::ERROR_VALUE => {
            ((**(out as *const *const ParserHandler_vtable)).HandleError)(out, CBORTokenizer::Status(tokenizer));
            false
        }
        cbor_token_tag::DONE => {
            ((**(out as *const *const ParserHandler_vtable)).HandleError)(
                out,
                Status::new_Error(error::CBOR_UNEXPECTED_EOF_EXPECTED_VALUE, CBORTokenizer::Status(tokenizer).pos),
            );
            false
        }
        cbor_token_tag::ENVELOPE => ParseEnvelope(stack_depth, tokenizer, out),
        cbor_token_tag::TRUE_VALUE => {
            ((**(out as *const *const ParserHandler_vtable)).HandleBool)(out, true);
            CBORTokenizer::Next(tokenizer);
            true
        }
        cbor_token_tag::FALSE_VALUE => {
            ((**(out as *const *const ParserHandler_vtable)).HandleBool)(out, false);
            CBORTokenizer::Next(tokenizer);
            true
        }
        cbor_token_tag::NULL_VALUE => {
            ((**(out as *const *const ParserHandler_vtable)).HandleNull)(out);
            CBORTokenizer::Next(tokenizer);
            true
        }
        cbor_token_tag::INT32 => {
            ((**(out as *const *const ParserHandler_vtable)).HandleInt32)(out, CBORTokenizer::GetInt32(tokenizer));
            CBORTokenizer::Next(tokenizer);
            true
        }
        cbor_token_tag::DOUBLE => {
            ((**(out as *const *const ParserHandler_vtable)).HandleDouble)(out, CBORTokenizer::GetDouble(tokenizer));
            CBORTokenizer::Next(tokenizer);
            true
        }
        cbor_token_tag::STRING8 => ParseUTF8String(tokenizer, out),
        cbor_token_tag::STRING16 => {
            ParseUTF16String(tokenizer, out);
            true
        }
        cbor_token_tag::BINARY => {
            ((**(out as *const *const ParserHandler_vtable)).HandleBinary)(out, CBORTokenizer::GetBinary(tokenizer));
            CBORTokenizer::Next(tokenizer);
            true
        }
        cbor_token_tag::MAP_START => ParseMap(stack_depth.wrapping_add(1), tokenizer, out),
        cbor_token_tag::ARRAY_START => ParseArray(stack_depth.wrapping_add(1), tokenizer, out),
        _ => {
            ((**(out as *const *const ParserHandler_vtable)).HandleError)(
                out,
                Status::new_Error(error::CBOR_UNSUPPORTED_VALUE, CBORTokenizer::Status(tokenizer).pos),
            );
            false
        }
    }
}

/// |bytes| must start with the indefinite length array byte, so basically,
/// ParseArray may only be called after an indefinite length array has been
/// detected.
pub unsafe fn ParseArray(stack_depth: i32, tokenizer: *mut CBORTokenizer, out: *mut ParserHandler) -> bool {
    CBORTokenizer::Next(tokenizer);
    ((**(out as *const *const ParserHandler_vtable)).HandleArrayBegin)(out);
    while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::DONE {
            ((**(out as *const *const ParserHandler_vtable)).HandleError)(
                out,
                Status::new_Error(error::CBOR_UNEXPECTED_EOF_IN_ARRAY, CBORTokenizer::Status(tokenizer).pos),
            );
            return false;
        }
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ERROR_VALUE {
            ((**(out as *const *const ParserHandler_vtable)).HandleError)(out, CBORTokenizer::Status(tokenizer));
            return false;
        }
        // Parse value.
        if !ParseValue(stack_depth, tokenizer, out) {
            return false;
        }
    }
    ((**(out as *const *const ParserHandler_vtable)).HandleArrayEnd)(out);
    CBORTokenizer::Next(tokenizer);
    true
}

/// Below are three parsing routines for CBOR, which cover enough
/// to roundtrip JSON messages.
/// |bytes| must start with the indefinite length array byte, so basically,
/// ParseArray may only be called after an indefinite length array has been
/// detected.
pub unsafe fn ParseMap(stack_depth: i32, tokenizer: *mut CBORTokenizer, out: *mut ParserHandler) -> bool {
    ((**(out as *const *const ParserHandler_vtable)).HandleMapBegin)(out);
    CBORTokenizer::Next(tokenizer);
    while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::DONE {
            ((**(out as *const *const ParserHandler_vtable)).HandleError)(
                out,
                Status::new_Error(error::CBOR_UNEXPECTED_EOF_IN_MAP, CBORTokenizer::Status(tokenizer).pos),
            );
            return false;
        }
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ERROR_VALUE {
            ((**(out as *const *const ParserHandler_vtable)).HandleError)(out, CBORTokenizer::Status(tokenizer));
            return false;
        }
        // Parse key.
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::STRING8 {
            if !ParseUTF8String(tokenizer, out) {
                return false;
            }
        } else if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::STRING16 {
            ParseUTF16String(tokenizer, out);
        } else {
            ((**(out as *const *const ParserHandler_vtable)).HandleError)(
                out,
                Status::new_Error(error::CBOR_INVALID_MAP_KEY, CBORTokenizer::Status(tokenizer).pos),
            );
            return false;
        }
        // Parse value.
        if !ParseValue(stack_depth, tokenizer, out) {
            return false;
        }
    }
    ((**(out as *const *const ParserHandler_vtable)).HandleMapEnd)(out);
    CBORTokenizer::Next(tokenizer);
    true
}

// =============================================================================
// cbor::ParseCBOR - for receiving streaming parser events for CBOR messages
// =============================================================================

/// Parses a CBOR encoded message from |bytes|, sending events to
/// |out|. If an error occurs, sends |out->HandleError|, and parsing stops.
/// The client is responsible for discarding the already received information in
/// that case.
pub unsafe fn ParseCBOR(bytes: __Cr_span_af3c9<u8, *const u8>, out: *mut ParserHandler) {
    if bytes.empty() {
        ((**(out as *const *const ParserHandler_vtable)).HandleError)(
            out,
            Status::new_Error(error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 0),
        );
        return;
    }
    rt::local!(tokenizer, CBORTokenizer);
    CBORTokenizer::ctor(tokenizer, bytes);
    let _tokenizer = rt::guard(tokenizer);
    if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ERROR_VALUE {
        ((**(out as *const *const ParserHandler_vtable)).HandleError)(out, CBORTokenizer::Status(tokenizer));
        return;
    }
    if !ParseValue(/* stack_depth= */ 0, tokenizer, out) {
        return;
    }
    if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::DONE {
        return;
    }
    if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ERROR_VALUE {
        ((**(out as *const *const ParserHandler_vtable)).HandleError)(out, CBORTokenizer::Status(tokenizer));
        return;
    }
    ((**(out as *const *const ParserHandler_vtable)).HandleError)(
        out,
        Status::new_Error(error::CBOR_TRAILING_JUNK, CBORTokenizer::Status(tokenizer).pos),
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
pub unsafe fn AppendString8EntryToCBORMap(
    string8_key: __Cr_span_af3c9<u8, *const u8>,
    string8_value: __Cr_span_af3c9<u8, *const u8>,
    cbor: *mut vector_JsType,
) -> Status {
    let bytes = __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_465_12c53(cbor);
    rt::local!(tokenizer, CBORTokenizer);
    CBORTokenizer::ctor(tokenizer, bytes);
    let _tokenizer = rt::guard(tokenizer);
    if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ERROR_VALUE {
        return CBORTokenizer::Status(tokenizer);
    }
    if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ENVELOPE {
        return Status::new_Error(error::CBOR_INVALID_ENVELOPE, 0);
    }
    let env_header = *CBORTokenizer::GetEnvelopeHeader(tokenizer);
    let old_size = vector_JsType::size(cbor);
    if old_size != env_header.outer_size() {
        return Status::new_Error(error::CBOR_INVALID_ENVELOPE, 0);
    }
    if *CBORTokenizer::GetEnvelopeContents(tokenizer).__Cr_op_index_usize_const_0f167(0)
        != EncodeIndefiniteLengthMapStart()
    {
        return Status::new_Error(error::CBOR_MAP_START_EXPECTED, env_header.header_size());
    }
    if *bytes.__Cr_op_index_usize_const_0f167(bytes.size().wrapping_sub(1)) != EncodeStop() {
        return Status::new_Error(error::CBOR_MAP_STOP_EXPECTED, vector_JsType::size(cbor).wrapping_sub(1));
    }
    // We generally accept envelope headers with size specified in all possible
    // widths, but when it comes to modifying, we only support the fixed 4 byte
    // widths that we produce.
    let byte_string_pos =
        if *bytes.__Cr_op_index_usize_const_0f167(1) == kCBOREnvelopeTag { 2i32 } else { 1i32 } as usize;
    if *bytes.__Cr_op_index_usize_const_0f167(byte_string_pos) != kInitialByteFor32BitLengthByteString {
        return Status::new_Error(error::CBOR_INVALID_ENVELOPE, byte_string_pos);
    }
    vector_JsType::__Cr_pop_back_a6347(cbor);
    EncodeString8(string8_key, cbor);
    EncodeString8(string8_value, cbor);
    vector_JsType::__Cr_push_back_T_780bf(cbor, EncodeStop());
    let new_envelope_size = env_header.content_size().wrapping_add(vector_JsType::size(cbor).wrapping_sub(old_size));
    if new_envelope_size > u32::MAX as usize {
        return Status::new_Error(error::CBOR_ENVELOPE_SIZE_LIMIT_EXCEEDED, 0);
    }
    let mut out = vector_JsType::begin(cbor)
        .__Cr_op_add_isize_const_972f5(env_header.header_size() as isize)
        .__Cr_op_sub_isize_const_d33c5(size_of::<i32>() as isize);
    *__wrap_iter::<*mut u8>::__Cr_op_post_inc_i32_623ed(&raw mut out, 0).op_deref() =
        ((new_envelope_size >> 24) & 0xff) as u8;
    *__wrap_iter::<*mut u8>::__Cr_op_post_inc_i32_623ed(&raw mut out, 0).op_deref() =
        ((new_envelope_size >> 16) & 0xff) as u8;
    *__wrap_iter::<*mut u8>::__Cr_op_post_inc_i32_623ed(&raw mut out, 0).op_deref() =
        ((new_envelope_size >> 8) & 0xff) as u8;
    *out.op_deref() = (new_envelope_size & 0xff) as u8;
    Status::new()
}

/// Safely extracts the value for |string8_key| from a CBOR encoded map wrapped
/// in an envelope. This is a shallow parser that skips unknown keys and
/// complex values. If the key is not found, or if it is found more than once,
/// or if it contains nested maps/arrays, returns an empty span.
/// Explicitly rejects duplicate keys and non-STRING8 values.
pub unsafe fn GetString8ValueFromMap(
    message: __Cr_span_af3c9<u8, *const u8>,
    string8_key: __Cr_span_af3c9<u8, *const u8>,
) -> __Cr_span_af3c9<u8, *const u8> {
    rt::local!(tokenizer, CBORTokenizer);
    CBORTokenizer::ctor(tokenizer, message);
    let _tokenizer = rt::guard(tokenizer);
    if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ENVELOPE {
        return __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d();
    }
    CBORTokenizer::EnterEnvelope(tokenizer);
    if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::MAP_START {
        return __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d();
    }
    CBORTokenizer::Next(tokenizer);
    let mut result = __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d();
    let mut found_key = false;
    let mut found_value = false;
    let mut is_key = true;
    while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP
        && CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::DONE
        && CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ERROR_VALUE
    {
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::MAP_START
            || CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ARRAY_START
        {
            return __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d();
        }
        if is_key {
            if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::STRING8
                && SpanEquals_span_const_u8(CBORTokenizer::GetString8(tokenizer), string8_key)
            {
                if found_key {
                    // Duplicate key
                    return __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d();
                }
                found_key = true;
            }
        } else if found_key && !found_value {
            if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::STRING8 {
                result = CBORTokenizer::GetString8(tokenizer);
            }
            found_value = true;
        }
        CBORTokenizer::Next(tokenizer);
        is_key = !is_key;
    }
    if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
        return __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d();
    }
    result
}

/// Safely checks if |key| exists in the top-level of a CBOR encoded map wrapped
/// in an envelope. Shallow parser that skips nested structures.
/// Returns true as soon as the key is found at the top level.
pub unsafe fn HasKeyInMap(message: __Cr_span_af3c9<u8, *const u8>, key: __Cr_span_af3c9<u8, *const u8>) -> bool {
    rt::local!(tokenizer, CBORTokenizer);
    CBORTokenizer::ctor(tokenizer, message);
    let _tokenizer = rt::guard(tokenizer);
    if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ENVELOPE {
        return false;
    }
    CBORTokenizer::EnterEnvelope(tokenizer);
    if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::MAP_START {
        return false;
    }
    CBORTokenizer::Next(tokenizer);
    let mut is_key = true;
    let mut nested_depth: usize = 0;
    while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::DONE
        && CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ERROR_VALUE
    {
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::STOP {
            if nested_depth == 0 {
                break;
            }
            nested_depth = nested_depth.wrapping_sub(1);
            if nested_depth == 0 {
                is_key = !is_key;
            }
            CBORTokenizer::Next(tokenizer);
            continue;
        }
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::MAP_START
            || CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ARRAY_START
        {
            nested_depth = nested_depth.wrapping_add(1);
            CBORTokenizer::Next(tokenizer);
            continue;
        }
        if nested_depth > 0 {
            CBORTokenizer::Next(tokenizer);
            continue;
        }
        if is_key {
            if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::STRING8
                && SpanEquals_span_const_u8(CBORTokenizer::GetString8(tokenizer), key)
            {
                return true;
            }
        }
        CBORTokenizer::Next(tokenizer);
        is_key = !is_key;
    }
    false
}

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
    pub byte_size_pos_: usize,
}

impl EnvelopeEncoder {
    #[inline]
    pub unsafe fn new() -> Self { Self { byte_size_pos_: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeader {
    pub header_size_: usize,
    pub content_size_: usize,
}

impl EnvelopeHeader {
    #[inline]
    pub unsafe fn new() -> Self { Self { header_size_: 0, content_size_: 0 } }

    #[inline]
    pub unsafe fn header_size(self) -> usize { self.header_size_ }

    #[inline]
    pub unsafe fn content_size(self) -> usize { self.content_size_ }

    #[inline]
    pub unsafe fn outer_size(self) -> usize { self.header_size_.wrapping_add(self.content_size_) }

    #[inline]
    pub unsafe fn new_usize(header_size: usize, content_size: usize) -> Self {
        Self { header_size_: header_size, content_size_: content_size }
    }
}

// =============================================================================
// cbor::CBORTokenizer - for parsing individual CBOR items
// =============================================================================

/// Tags for the tokens within a CBOR message that CBORTokenizer understands.
/// Note that this is not the same terminology as the CBOR spec (RFC 7049),
/// but rather, our adaptation. For instance, we lump unsigned and signed
/// major type into INT32 here (and disallow values outside the int32_t range).
pub type CBORTokenTag = i32;
pub mod cbor_token_tag {
    /// Encountered an error in the structure of the message. Consult
    /// status() for details.
    pub const ERROR_VALUE: i32 = 0;
    /// Booleans and NULL.
    pub const TRUE_VALUE: i32 = 1;
    pub const FALSE_VALUE: i32 = 2;
    pub const NULL_VALUE: i32 = 3;
    /// An int32_t (signed 32 bit integer).
    pub const INT32: i32 = 4;
    /// A double (64 bit floating point).
    pub const DOUBLE: i32 = 5;
    /// A UTF8 string.
    pub const STRING8: i32 = 6;
    /// A UTF16 string.
    pub const STRING16: i32 = 7;
    /// A binary string.
    pub const BINARY: i32 = 8;
    /// Starts an indefinite length map; after the map start we expect
    /// alternating keys and values, followed by STOP.
    pub const MAP_START: i32 = 9;
    /// Starts an indefinite length array; after the array start we
    /// expect values, followed by STOP.
    pub const ARRAY_START: i32 = 10;
    /// Ends a map or an array.
    pub const STOP: i32 = 11;
    /// An envelope indicator, wrapping a map or array.
    /// Internally this carries the byte length of the wrapped
    /// map or array. While CBORTokenizer::Next() will read / skip the entire
    /// envelope, CBORTokenizer::EnterEnvelope() reads the tokens
    /// inside of it.
    pub const ENVELOPE: i32 = 12;
    /// We've reached the end there is nothing else to read.
    pub const DONE: i32 = 13;
}

/// The major types from RFC 7049 Section 2.1.
pub type MajorType = i32;
pub mod major_type {
    pub const UNSIGNED: i32 = 0;
    pub const NEGATIVE: i32 = 1;
    pub const BYTE_STRING: i32 = 2;
    pub const STRING: i32 = 3;
    pub const ARRAY: i32 = 4;
    pub const MAP: i32 = 5;
    pub const TAG: i32 = 6;
    pub const SIMPLE_VALUE: i32 = 7;
}

/// CBORTokenizer segments a CBOR message, presenting the tokens therein as
/// numbers, strings, etc. This is not a complete CBOR parser, but makes it much
/// easier to implement one (e.g. ParseCBOR, above). It can also be used to parse
/// messages partially.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CBORTokenizer {
    pub bytes_: __Cr_span_af3c9<u8, *const u8>,
    pub token_tag_: CBORTokenTag,
    pub status_: Status,
    pub token_byte_length_: usize,
    pub token_start_type_: MajorType,
    pub token_start_internal_value_: usize,
    pub envelope_header_: EnvelopeHeader,
}

impl rt::Destroy for CBORTokenizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut CBORTokenizer) { CBORTokenizer::dtor(this) }
}
