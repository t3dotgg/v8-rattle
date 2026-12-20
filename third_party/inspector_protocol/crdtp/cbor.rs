// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/cbor.cc, third_party/inspector_protocol/crdtp/cbor.h

use crate::lib::__fwd::span::dynamic_extent;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_u8_ptr, __wrap_iter_u8_ptr};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_ParserHandler;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_EnvelopeEncoder, vector_u8};
use crate::src::copies::lib::span::{span_const_u16, span_const_u8};
use crate::third_party::inspector_protocol::crdtp::parser_handler::{ParserHandler, ParserHandler_vtable};
use crate::third_party::inspector_protocol::crdtp::span::{SpanEquals_span_const_u8, SpanFrom_vector_u8_void};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status, StatusOr_EnvelopeHeader, error};

// Indicates the number of bits the "initial byte" needs to be shifted to the
// right after applying |kMajorTypeMask| to produce the major type in the
// lowermost bits.
pub const kMajorTypeBitShift: u8 = 5;

// Mask selecting the low-order 5 bits of the "initial byte", which is where
// the additional information is encoded.
pub const kAdditionalInformationMask: u8 = 0x1f;

// Mask selecting the high-order 3 bits of the "initial byte", which indicates
// the major type of the encoded value.
pub const kMajorTypeMask: u8 = 0xe0;

// Indicates the integer is in the following byte.
pub const kAdditionalInformation1Byte: u8 = 24;

// Indicates the integer is in the next 2 bytes.
pub const kAdditionalInformation2Bytes: u8 = 25;

// Indicates the integer is in the next 4 bytes.
pub const kAdditionalInformation4Bytes: u8 = 26;

// Indicates the integer is in the next 8 bytes.
pub const kAdditionalInformation8Bytes: u8 = 27;

// Encodes the initial byte, consisting of the |type| in the first 3 bits
// followed by 5 bits of |additional_info|.
#[inline]
pub unsafe fn EncodeInitialByte(type_: MajorType, additional_info: u8) -> u8 {
    (type_ as u8 as i32).wrapping_shl(kMajorTypeBitShift as u32) as u8 | (additional_info & kAdditionalInformationMask)
}

// TAG 24 indicates that what follows is a byte string which is
// encoded in CBOR format. We use this as a wrapper for
// maps and arrays, allowing us to skip them, because the
// byte string carries its size (byte length).
// https://tools.ietf.org/html/rfc7049#section-2.4.4.1
pub const kInitialByteForEnvelope: u8 = 216;

pub static kInitialByteForEnvelope_: rt::Const<u8> = rt::Const::new(kInitialByteForEnvelope);

// The standalone byte for "envelope" tag, to follow kInitialByteForEnvelope
// in the correct implementation, as it is above in-tag value max (which is
// also, confusingly, 24). See EnvelopeHeader::Parse() for more.
pub const kCBOREnvelopeTag: u8 = 24;

pub static kCBOREnvelopeTag_: rt::Const<u8> = rt::Const::new(kCBOREnvelopeTag);

// The initial byte for a byte string with at most 2^32 bytes
// of payload. This is used for envelope encoding, even if
// the byte string is shorter.
pub const kInitialByteFor32BitLengthByteString: u8 = 90;

pub static kInitialByteFor32BitLengthByteString_: rt::Const<u8> = rt::Const::new(kInitialByteFor32BitLengthByteString);

// See RFC 7049 Section 2.2.1, indefinite length arrays / maps have additional
// info = 31.
pub const kInitialByteIndefiniteLengthArray: u8 = 159;

pub static kInitialByteIndefiniteLengthArray_: rt::Const<u8> = rt::Const::new(kInitialByteIndefiniteLengthArray);

pub const kInitialByteIndefiniteLengthMap: u8 = 191;

pub static kInitialByteIndefiniteLengthMap_: rt::Const<u8> = rt::Const::new(kInitialByteIndefiniteLengthMap);

// See RFC 7049 Section 2.3, Table 1; this is used for finishing indefinite
// length maps / arrays.
pub const kStopByte: u8 = 255;

pub static kStopByte_: rt::Const<u8> = rt::Const::new(kStopByte);

// See RFC 7049 Section 2.3, Table 2.
pub const kEncodedTrue: u8 = 245;

pub static kEncodedTrue_: rt::Const<u8> = rt::Const::new(kEncodedTrue);

pub const kEncodedFalse: u8 = 244;

pub static kEncodedFalse_: rt::Const<u8> = rt::Const::new(kEncodedFalse);

pub const kEncodedNull: u8 = 246;

pub static kEncodedNull_: rt::Const<u8> = rt::Const::new(kEncodedNull);

pub const kInitialByteForDouble: u8 = 251;

pub static kInitialByteForDouble_: rt::Const<u8> = rt::Const::new(kInitialByteForDouble);

// See RFC 7049 Table 3 and Section 2.4.4.2. This is used as a prefix for
// arbitrary binary data encoded as BYTE_STRING.
pub const kExpectedConversionToBase64Tag: u8 = 214;

pub static kExpectedConversionToBase64Tag_: rt::Const<u8> = rt::Const::new(kExpectedConversionToBase64Tag);

// Writes the bytes for |v| to |out|, starting with the most significant byte.
// See also: https://commandcenter.blogspot.com/2012/04/byte-order-fallacy.html
pub unsafe fn WriteBytesMostSignificantByteFirst_u32(v: u32, out: *mut vector_u8) {
    let mut shift_bytes = (size_of::<u32>() - 1) as i32;
    while shift_bytes >= 0 {
        vector_u8::__Cr_push_back_u8_ref_069f1(
            out,
            &mut ((0xff & v.wrapping_shr(shift_bytes.wrapping_mul(8) as u32)) as u8),
        );
        shift_bytes = shift_bytes.wrapping_sub(1);
    }
}

pub unsafe fn WriteBytesMostSignificantByteFirst_usize(v: usize, out: *mut vector_u8) {
    let mut shift_bytes = (size_of::<usize>() - 1) as i32;
    while shift_bytes >= 0 {
        vector_u8::__Cr_push_back_u8_ref_069f1(
            out,
            &mut ((0xff & v.wrapping_shr(shift_bytes.wrapping_mul(8) as u32)) as u8),
        );
        shift_bytes = shift_bytes.wrapping_sub(1);
    }
}

pub unsafe fn WriteBytesMostSignificantByteFirst_u16(v: u16, out: *mut vector_u8) {
    let mut shift_bytes = (size_of::<u16>() - 1) as i32;
    while shift_bytes >= 0 {
        vector_u8::__Cr_push_back_u8_ref_069f1(
            out,
            &mut ((0xff & (v as i32).wrapping_shr(shift_bytes.wrapping_mul(8) as u32)) as u8),
        );
        shift_bytes = shift_bytes.wrapping_sub(1);
    }
}

// Extracts sizeof(T) bytes from |in| to extract a value of type T
// (e.g. uint64_t, uint32_t, ...), most significant byte first.
// See also: https://commandcenter.blogspot.com/2012/04/byte-order-fallacy.html
pub unsafe fn ReadBytesMostSignificantByteFirst_u8(in_: span_const_u8) -> u8 {
    let mut result: u8 = 0;
    for shift_bytes in 0..size_of::<u8>() {
        result |= (*in_.op_index((size_of::<u8>() - 1).wrapping_sub(shift_bytes)) as i32)
            .wrapping_shl(shift_bytes.wrapping_mul(8) as u32) as u8;
    }
    result
}

pub unsafe fn ReadBytesMostSignificantByteFirst_u32(in_: span_const_u8) -> u32 {
    let mut result: u32 = 0;
    for shift_bytes in 0..size_of::<u32>() {
        result |= (*in_.op_index((size_of::<u32>() - 1).wrapping_sub(shift_bytes)) as u32)
            .wrapping_shl(shift_bytes.wrapping_mul(8) as u32);
    }
    result
}

pub unsafe fn ReadBytesMostSignificantByteFirst_usize(in_: span_const_u8) -> usize {
    let mut result: usize = 0;
    for shift_bytes in 0..size_of::<usize>() {
        result |= (*in_.op_index((size_of::<usize>() - 1).wrapping_sub(shift_bytes)) as usize)
            .wrapping_shl(shift_bytes.wrapping_mul(8) as u32);
    }
    result
}

pub unsafe fn ReadBytesMostSignificantByteFirst_u16(in_: span_const_u8) -> u16 {
    let mut result: u16 = 0;
    for shift_bytes in 0..size_of::<u16>() {
        result |= (*in_.op_index((size_of::<u16>() - 1).wrapping_sub(shift_bytes)) as i32)
            .wrapping_shl(shift_bytes.wrapping_mul(8) as u32) as u16;
    }
    result
}

// Reads the start of a token with definitive size from |bytes|.
// |type| is the major type as specified in RFC 7049 Section 2.1.
// |value| is the payload (e.g. for MajorType::UNSIGNED) or is the size
// (e.g. for BYTE_STRING).
// If successful, returns the number of bytes read. Otherwise returns 0.
pub unsafe fn ReadTokenStart(bytes: span_const_u8, type_: *mut MajorType, value: *mut usize) -> usize {
    if bytes.empty() {
        return 0;
    }
    let initial_byte = *bytes.op_index(0);
    *type_ = ((initial_byte & kMajorTypeMask) as i32).wrapping_shr(kMajorTypeBitShift as u32);
    let additional_information: u8 = initial_byte & kAdditionalInformationMask;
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
        *value = ReadBytesMostSignificantByteFirst_u8(bytes.subspan(1, dynamic_extent)) as usize;
        return 2;
    }
    if additional_information == kAdditionalInformation2Bytes {
        // Values 256-65535: 1 initial byte + 2 bytes payload.
        if bytes.size() < 1 + size_of::<u16>() {
            return 0;
        }
        *value = ReadBytesMostSignificantByteFirst_u16(bytes.subspan(1, dynamic_extent)) as usize;
        return 3;
    }
    if additional_information == kAdditionalInformation4Bytes {
        // 32 bit uint: 1 initial byte + 4 bytes payload.
        if bytes.size() < 1 + size_of::<u32>() {
            return 0;
        }
        *value = ReadBytesMostSignificantByteFirst_u32(bytes.subspan(1, dynamic_extent)) as usize;
        return 5;
    }
    if additional_information == kAdditionalInformation8Bytes {
        // 64 bit uint: 1 initial byte + 8 bytes payload.
        if bytes.size() < 1 + size_of::<usize>() {
            return 0;
        }
        *value = ReadBytesMostSignificantByteFirst_usize(bytes.subspan(1, dynamic_extent));
        return 9;
    }
    0
}

// Writes the start of a token with |type|. The |value| may indicate the size,
// or it may be the payload if the value is an unsigned integer.
pub unsafe fn WriteTokenStart(type_: MajorType, value: usize, encoded: *mut vector_u8) {
    if value < 24 {
        // Values 0-23 are encoded directly into the additional info of the
        // initial byte.
        vector_u8::__Cr_push_back_u8_ref_069f1(encoded, &mut EncodeInitialByte(type_, value as u8));
        return;
    }
    if value <= u8::MAX as usize {
        // Values 24-255 are encoded with one initial byte, followed by the value.
        vector_u8::__Cr_push_back_u8_ref_069f1(encoded, &mut EncodeInitialByte(type_, kAdditionalInformation1Byte));
        vector_u8::__Cr_push_back_u8_ref_069f1(encoded, &mut (value as u8));
        return;
    }
    if value <= u16::MAX as usize {
        // Values 256-65535: 1 initial byte + 2 bytes payload.
        vector_u8::__Cr_push_back_u8_ref_069f1(encoded, &mut EncodeInitialByte(type_, kAdditionalInformation2Bytes));
        WriteBytesMostSignificantByteFirst_u16(value as u16, encoded);
        return;
    }
    if value <= u32::MAX as usize {
        // 32 bit uint: 1 initial byte + 4 bytes payload.
        vector_u8::__Cr_push_back_u8_ref_069f1(encoded, &mut EncodeInitialByte(type_, kAdditionalInformation4Bytes));
        WriteBytesMostSignificantByteFirst_u32(value as u32, encoded);
        return;
    }
    // 64 bit uint: 1 initial byte + 8 bytes payload.
    vector_u8::__Cr_push_back_u8_ref_069f1(encoded, &mut EncodeInitialByte(type_, kAdditionalInformation8Bytes));
    WriteBytesMostSignificantByteFirst_usize(value, encoded);
}

pub unsafe fn IsCBORMessage(msg: span_const_u8) -> bool {
    msg.size() >= 4
        && *msg.op_index(0) == kInitialByteForEnvelope
        && (*msg.op_index(1) == kInitialByteFor32BitLengthByteString
            || (*msg.op_index(1) == kCBOREnvelopeTag && *msg.op_index(2) == kInitialByteFor32BitLengthByteString))
}

pub unsafe fn CheckCBORMessage(msg: span_const_u8) -> Status {
    if msg.empty() {
        return Status::new_Error(error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 0);
    }
    if *msg.op_index(0) != kInitialByteForEnvelope {
        return Status::new_Error(error::CBOR_INVALID_START_BYTE, 0);
    }
    let mut status_or_header = EnvelopeHeader::Parse(msg);
    if !StatusOr_EnvelopeHeader::ok(&raw const status_or_header) {
        return *StatusOr_EnvelopeHeader::status(&raw const status_or_header);
    }
    let pos: usize = (*StatusOr_EnvelopeHeader::op_deref(&raw mut status_or_header)).header_size();
    if *msg.op_index(pos) != EncodeIndefiniteLengthMapStart() {
        return Status::new_Error(error::CBOR_MAP_START_EXPECTED, pos);
    }
    Status::new()
}

pub unsafe fn EncodeTrue() -> u8 { kEncodedTrue }

pub unsafe fn EncodeFalse() -> u8 { kEncodedFalse }

pub unsafe fn EncodeNull() -> u8 { kEncodedNull }

pub unsafe fn EncodeIndefiniteLengthArrayStart() -> u8 { kInitialByteIndefiniteLengthArray }

pub unsafe fn EncodeIndefiniteLengthMapStart() -> u8 { kInitialByteIndefiniteLengthMap }

pub unsafe fn EncodeStop() -> u8 { kStopByte }

pub unsafe fn EncodeInt32(value: i32, out: *mut vector_u8) {
    if value >= 0 {
        WriteTokenStart(major_type::UNSIGNED, value as usize, out);
    } else {
        let representation = value.wrapping_add(1).wrapping_neg() as usize;
        WriteTokenStart(major_type::NEGATIVE, representation, out);
    }
}

pub unsafe fn EncodeString16(in_: span_const_u16, out: *mut vector_u8) {
    let byte_length: usize = in_.size_bytes();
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
    for two_bytes in rt::values(in_.begin().__i_, in_.end().__i_) {
        vector_u8::__Cr_push_back_u8_ref_069f1(out, &mut (two_bytes as u8));
        vector_u8::__Cr_push_back_u8_ref_069f1(out, &mut ((two_bytes as i32 >> 8) as u8));
    }
}

pub unsafe fn EncodeString8(in_: span_const_u8, out: *mut vector_u8) {
    WriteTokenStart(major_type::STRING, in_.size_bytes(), out);
    vector_u8::insert___wrap_iter_const_u8_ptr_0(
        out,
        __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(out)),
        in_.begin(),
        in_.end(),
    );
}

pub unsafe fn EncodeFromLatin1(latin1: span_const_u8, out: *mut vector_u8) {
    let mut ii: usize = 0;
    while ii < latin1.size() {
        'next: {
            if *latin1.op_index(ii) <= 127 {
                break 'next;
            }
            // If there's at least one non-ASCII char, convert to UTF8.
            let mut utf8 = rt::room!(vector_u8);
            vector_u8::ctor___wrap_iter_const_u8_ptr_0(
                &raw mut utf8,
                latin1.begin(),
                latin1.begin().op_add(ii as isize),
            );
            let _utf8 = rt::guard(&raw mut utf8);
            while ii < latin1.size() {
                if *latin1.op_index(ii) <= 127 {
                    vector_u8::__Cr_push_back_u8_ref_b487e(&raw mut utf8, latin1.op_index(ii));
                } else {
                    // 0xC0 means it's a UTF8 sequence with 2 bytes.
                    vector_u8::__Cr_push_back_u8_ref_069f1(
                        &raw mut utf8,
                        &mut (((*latin1.op_index(ii) as i32 >> 6) | 0xc0) as u8),
                    );
                    vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut utf8, &mut ((*latin1.op_index(ii) | 0x80) & 0xbf));
                }
                ii = ii.wrapping_add(1);
            }
            EncodeString8(SpanFrom_vector_u8_void(&raw const utf8), out);
            return;
        }
        ii = ii.wrapping_add(1);
    }
    EncodeString8(latin1, out);
}

pub unsafe fn EncodeFromUTF16(utf16: span_const_u16, out: *mut vector_u8) {
    // If there's at least one non-ASCII char, encode as STRING16 (UTF16).
    for ch in rt::values(utf16.begin().__i_, utf16.end().__i_) {
        if ch <= 127 {
            continue;
        }
        EncodeString16(utf16, out);
        return;
    }
    // It's all US-ASCII, strip out every second byte and encode as UTF8.
    WriteTokenStart(major_type::STRING, utf16.size(), out);
    vector_u8::insert___wrap_iter_const_u16_ptr_0(
        out,
        __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(out)),
        utf16.begin(),
        utf16.end(),
    );
}

pub unsafe fn EncodeBinary(in_: span_const_u8, out: *mut vector_u8) {
    vector_u8::__Cr_push_back_u8_ref_b487e(out, kExpectedConversionToBase64Tag_.p());
    let byte_length: usize = in_.size_bytes();
    WriteTokenStart(major_type::BYTE_STRING, byte_length, out);
    vector_u8::insert___wrap_iter_const_u8_ptr_0(
        out,
        __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(out)),
        in_.begin(),
        in_.end(),
    );
}

// A double is encoded with a specific initial byte
// (kInitialByteForDouble) plus the 64 bits of payload for its value.
pub const kEncodedDoubleSize: usize = 1 + size_of::<usize>();

pub unsafe fn EncodeDouble(value: f64, out: *mut vector_u8) {
    // The additional_info=27 indicates 64 bits for the double follow.
    // See RFC 7049 Section 2.3, Table 1.
    vector_u8::__Cr_push_back_u8_ref_b487e(out, kInitialByteForDouble_.p());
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
    pub unsafe fn EncodeStart(this: *mut Self, out: *mut vector_u8) {
        vector_u8::__Cr_push_back_u8_ref_b487e(out, kInitialByteForEnvelope_.p());
        vector_u8::__Cr_push_back_u8_ref_b487e(out, kCBOREnvelopeTag_.p());
        vector_u8::__Cr_push_back_u8_ref_b487e(out, kInitialByteFor32BitLengthByteString_.p());
        (*this).byte_size_pos_ = vector_u8::size(out);
        vector_u8::resize(out, vector_u8::size(out).wrapping_add(size_of::<u32>()));
    }

    pub unsafe fn EncodeStop(this: *mut Self, out: *mut vector_u8) -> bool {
        // The byte size is the size of the payload, that is, all the
        // bytes that were written past the byte size position itself.
        let byte_size: usize = vector_u8::size(out).wrapping_sub((*this).byte_size_pos_.wrapping_add(size_of::<u32>()));
        // We store exactly 4 bytes, so at most INT32MAX, with most significant
        // byte first.
        if byte_size > u32::MAX as usize {
            return false;
        }
        let mut shift_bytes = (size_of::<u32>() - 1) as i32;
        while shift_bytes >= 0 {
            let v_1 = (*this).byte_size_pos_;
            (*this).byte_size_pos_ = v_1.wrapping_add(1);
            *vector_u8::op_index(out, v_1) = (0xff & byte_size.wrapping_shr(shift_bytes.wrapping_mul(8) as u32)) as u8;
            shift_bytes = shift_bytes.wrapping_sub(1);
        }
        true
    }
}

impl EnvelopeHeader {
    // static
    pub unsafe fn Parse(in_: span_const_u8) -> StatusOr_EnvelopeHeader {
        let mut header_or_status = Self::ParseFromFragment(in_);
        if !StatusOr_EnvelopeHeader::ok(&raw const header_or_status) {
            return header_or_status;
        }
        if (*StatusOr_EnvelopeHeader::op_deref(&raw mut header_or_status)).outer_size() > in_.size() {
            return StatusOr_EnvelopeHeader::new(Status::new_Error(
                error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH,
                in_.size(),
            ));
        }
        header_or_status
    }

    // static
    pub unsafe fn ParseFromFragment(in_: span_const_u8) -> StatusOr_EnvelopeHeader {
        // Our copy of StatusOr<> requires explicit constructor.
        let kMinEnvelopeSize: usize = 2 + 1 + 1;
        if in_.size() < kMinEnvelopeSize {
            return StatusOr_EnvelopeHeader::new(Status::new_Error(error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, in_.size()));
        }
        let mut offset: usize = 1;
        // TODO(caseq): require this! We're currently accepting both a legacy,
        // non spec-compliant envelope tag (that this implementation still currently
        // produces), as well as a well-formed two-byte tag that a correct
        // implementation should emit.
        if *in_.op_index(offset) == kCBOREnvelopeTag {
            offset = offset.wrapping_add(1);
        }
        let mut type_: MajorType = 0;
        let mut size: usize = 0;
        let string_header_size = ReadTokenStart(in_.subspan(offset, dynamic_extent), &raw mut type_, &raw mut size);
        if string_header_size == 0 {
            return StatusOr_EnvelopeHeader::new(Status::new_Error(error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, in_.size()));
        }
        if type_ != major_type::BYTE_STRING {
            return StatusOr_EnvelopeHeader::new(Status::new_Error(error::CBOR_INVALID_ENVELOPE, offset));
        }
        // Do not allow empty envelopes -- at least an empty map/array should fit.
        if size == 0 {
            return StatusOr_EnvelopeHeader::new(Status::new_Error(
                error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE,
                offset.wrapping_add(string_header_size),
            ));
        }
        if size > u32::MAX as usize {
            return StatusOr_EnvelopeHeader::new(Status::new_Error(error::CBOR_INVALID_ENVELOPE, offset));
        }
        offset = offset.wrapping_add(string_header_size);
        StatusOr_EnvelopeHeader::new_EnvelopeHeader_ref(Self::new_usize(offset, size))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CBOREncoder {
    pub base: ParserHandler,
    pub out_: *mut vector_u8,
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
    pub HandleString8: unsafe fn(*mut CBOREncoder, span_const_u8),
    pub HandleString16: unsafe fn(*mut CBOREncoder, span_const_u16),
    pub HandleBinary: unsafe fn(*mut CBOREncoder, span_const_u8),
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
        vector_EnvelopeEncoder::dtor(&raw mut (*this).envelopes_);
        ParserHandler::dtor(this as *mut ParserHandler);
    }

    #[inline]
    pub unsafe fn new(out: *mut vector_u8, status: *mut Status) -> Self {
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
        vector_EnvelopeEncoder::emplace_back(&raw mut (*this).envelopes_);
        EnvelopeEncoder::EncodeStart(vector_EnvelopeEncoder::back(&raw mut (*this).envelopes_), (*this).out_);
        vector_u8::__Cr_push_back_u8_ref_b487e((*this).out_, kInitialByteIndefiniteLengthMap_.p());
    }

    #[inline]
    pub unsafe fn HandleMapEnd(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        vector_u8::__Cr_push_back_u8_ref_b487e((*this).out_, kStopByte_.p());
        if !EnvelopeEncoder::EncodeStop(vector_EnvelopeEncoder::back(&raw mut (*this).envelopes_), (*this).out_) {
            Self::HandleError(
                this,
                Status::new_Error(error::CBOR_ENVELOPE_SIZE_LIMIT_EXCEEDED, vector_u8::size((*this).out_)),
            );
            return;
        }
        vector_EnvelopeEncoder::pop_back(&raw mut (*this).envelopes_);
    }

    #[inline]
    pub unsafe fn HandleArrayBegin(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        vector_EnvelopeEncoder::emplace_back(&raw mut (*this).envelopes_);
        EnvelopeEncoder::EncodeStart(vector_EnvelopeEncoder::back(&raw mut (*this).envelopes_), (*this).out_);
        vector_u8::__Cr_push_back_u8_ref_b487e((*this).out_, kInitialByteIndefiniteLengthArray_.p());
    }

    #[inline]
    pub unsafe fn HandleArrayEnd(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        vector_u8::__Cr_push_back_u8_ref_b487e((*this).out_, kStopByte_.p());
        if !EnvelopeEncoder::EncodeStop(vector_EnvelopeEncoder::back(&raw mut (*this).envelopes_), (*this).out_) {
            Self::HandleError(
                this,
                Status::new_Error(error::CBOR_ENVELOPE_SIZE_LIMIT_EXCEEDED, vector_u8::size((*this).out_)),
            );
            return;
        }
        vector_EnvelopeEncoder::pop_back(&raw mut (*this).envelopes_);
    }

    #[inline]
    pub unsafe fn HandleString8(this: *mut Self, chars: span_const_u8) {
        if !(*(*this).status_).ok() {
            return;
        }
        EncodeString8(chars, (*this).out_);
    }

    #[inline]
    pub unsafe fn HandleString16(this: *mut Self, chars: span_const_u16) {
        if !(*(*this).status_).ok() {
            return;
        }
        EncodeFromUTF16(chars, (*this).out_);
    }

    #[inline]
    pub unsafe fn HandleBinary(this: *mut Self, bytes: span_const_u8) {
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
        vector_u8::__Cr_push_back_u8_ref_b487e(
            (*this).out_,
            if value { kEncodedTrue_.p() } else { kEncodedFalse_.p() },
        );
    }

    #[inline]
    pub unsafe fn HandleNull(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        // See RFC 7049 Section 2.3, Table 2.
        vector_u8::__Cr_push_back_u8_ref_b487e((*this).out_, kEncodedNull_.p());
    }

    #[inline]
    pub unsafe fn HandleError(this: *mut Self, error: Status) {
        if !(*(*this).status_).ok() {
            return;
        }
        *(*this).status_ = error;
        vector_u8::clear((*this).out_);
    }
}

pub unsafe fn NewCBOREncoder(out: *mut vector_u8, status: *mut Status) -> unique_ptr_ParserHandler {
    unique_ptr_ParserHandler::new_default_delete_ParserHandler_0(rt::new_at(
        rt::operator_new(size_of::<CBOREncoder>()) as *mut CBOREncoder,
        CBOREncoder::new(out, status),
    ) as *mut ParserHandler)
}

impl CBORTokenizer {
    pub unsafe fn ctor(this: *mut Self, bytes: span_const_u8) {
        (*this).bytes_ = bytes;
        (*this).status_ = Status::new_Error(error::OK, 0);
        (*this).token_byte_length_ = 0;
        (*this).envelope_header_ = EnvelopeHeader::new();
        Self::ReadNextToken(this);
    }

    pub unsafe fn dtor(this: *mut Self) {}

    pub unsafe fn TokenTag(this: *const Self) -> CBORTokenTag { (*this).token_tag_ }

    pub unsafe fn Next(this: *mut Self) {
        if (*this).token_tag_ == cbor_token_tag::ERROR_VALUE || (*this).token_tag_ == cbor_token_tag::DONE {
            return;
        }
        Self::ReadNextToken(this);
    }

    pub unsafe fn EnterEnvelope(this: *mut Self) {
        (*this).token_byte_length_ = (*Self::GetEnvelopeHeader(this)).header_size();
        Self::ReadNextToken(this);
    }

    pub unsafe fn Status(this: *const Self) -> Status { (*this).status_ }

    pub unsafe fn GetInt32(this: *const Self) -> i32 {
        // The range checks happen in ::ReadNextToken().
        (if (*this).token_start_type_ == major_type::UNSIGNED {
            (*this).token_start_internal_value_
        } else {
            ((*this).token_start_internal_value_ as isize).wrapping_neg().wrapping_sub(1) as usize
        }) as i32
    }

    pub unsafe fn GetDouble(this: *const Self) -> f64 {
        let mut reinterpret = rt::room!(CBORTokenizer_GetDouble_Union);
        reinterpret.from_uint64 = ReadBytesMostSignificantByteFirst_usize(
            (*this).bytes_.subspan((*this).status_.pos.wrapping_add(1), dynamic_extent),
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
    pub unsafe fn GetString8(this: *const Self) -> span_const_u8 {
        let length = (*this).token_start_internal_value_;
        (*this)
            .bytes_
            .subspan((*this).status_.pos.wrapping_add((*this).token_byte_length_.wrapping_sub(length)), length)
    }

    pub unsafe fn GetString16WireRep(this: *const Self) -> span_const_u8 {
        let length = (*this).token_start_internal_value_;
        (*this)
            .bytes_
            .subspan((*this).status_.pos.wrapping_add((*this).token_byte_length_.wrapping_sub(length)), length)
    }

    pub unsafe fn GetBinary(this: *const Self) -> span_const_u8 {
        let length = (*this).token_start_internal_value_;
        (*this)
            .bytes_
            .subspan((*this).status_.pos.wrapping_add((*this).token_byte_length_.wrapping_sub(length)), length)
    }

    pub unsafe fn GetEnvelope(this: *const Self) -> span_const_u8 {
        (*this).bytes_.subspan((*this).status_.pos, (*Self::GetEnvelopeHeader(this)).outer_size())
    }

    pub unsafe fn GetEnvelopeContents(this: *const Self) -> span_const_u8 {
        let header: *const EnvelopeHeader = Self::GetEnvelopeHeader(this);
        (*this).bytes_.subspan((*this).status_.pos.wrapping_add((*header).header_size()), (*header).content_size())
    }

    pub unsafe fn GetEnvelopeHeader(this: *const Self) -> *const EnvelopeHeader { &raw const (*this).envelope_header_ }
}

// All error checking happens in ::ReadNextToken, so that the accessors
// can avoid having to carry an error return value.
//
// With respect to checking the encoded lengths of strings, arrays, etc:
// On the wire, CBOR uses 1,2,4, and 8 byte unsigned integers, so
// we initially read them as uint64_t, usually into token_start_internal_value_.
//
// However, since these containers have a representation on the machine,
// we need to do corresponding size computations on the input byte array,
// output span (e.g. the payload for a string), etc., and size_t is
// machine specific (in practice either 32 bit or 64 bit).
//
// Further, we must avoid overflowing size_t. Therefore, we use this
// kMaxValidLength constant to:
// - Reject values that are larger than the architecture specific
//   max size_t (differs between 32 bit and 64 bit arch).
// - Reserve at least one bit so that we can check against overflows
//   when adding lengths (array / string length / etc.); we do this by
//   ensuring that the inputs to an addition are <= kMaxValidLength,
//   and then checking whether the sum went past it.
//
// See also
// https://chromium.googlesource.com/chromium/src/+/main/docs/security/integer-semantics.md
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
        let remaining_bytes: usize = (*this).bytes_.size().wrapping_sub((*this).status_.pos);
        match *(*this).bytes_.op_index((*this).status_.pos) {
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
                let bytes_read = ReadTokenStart(
                    (*this).bytes_.subspan((*this).status_.pos.wrapping_add(1), dynamic_extent),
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
                let token_byte_length: usize =
                    (*this).token_start_internal_value_.wrapping_add(1).wrapping_add(bytes_read);
                if token_byte_length > remaining_bytes {
                    Self::SetError(this, error::CBOR_INVALID_BINARY);
                    return;
                }
                Self::SetToken(this, cbor_token_tag::BINARY, token_byte_length);
            }
            kInitialByteForDouble => {
                if kEncodedDoubleSize > remaining_bytes {
                    Self::SetError(this, error::CBOR_INVALID_DOUBLE);
                    return;
                }
                Self::SetToken(this, cbor_token_tag::DOUBLE, kEncodedDoubleSize);
            }
            kInitialByteForEnvelope => {
                let mut status_or_header =
                    EnvelopeHeader::Parse((*this).bytes_.subspan((*this).status_.pos, dynamic_extent));
                if !StatusOr_EnvelopeHeader::ok(&raw const status_or_header) {
                    (*this).status_.pos = (*this)
                        .status_
                        .pos
                        .wrapping_add((*StatusOr_EnvelopeHeader::status(&raw const status_or_header)).pos);
                    Self::SetError(this, (*StatusOr_EnvelopeHeader::status(&raw const status_or_header)).error);
                    return;
                }
                (*this).envelope_header_ = *StatusOr_EnvelopeHeader::op_deref(&raw mut status_or_header);
                Self::SetToken(this, cbor_token_tag::ENVELOPE, (*this).envelope_header_.outer_size());
            }
            _ => {
                let bytes_read = ReadTokenStart(
                    (*this).bytes_.subspan((*this).status_.pos, dynamic_extent),
                    &raw mut (*this).token_start_type_,
                    &raw mut (*this).token_start_internal_value_,
                );
                match (*this).token_start_type_ {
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
                        if bytes_read == 0 || (*this).token_start_internal_value_ > kMaxValidLength {
                            Self::SetError(this, error::CBOR_INVALID_STRING8);
                            return;
                        }
                        let token_byte_length: usize = (*this).token_start_internal_value_.wrapping_add(bytes_read);
                        if token_byte_length > remaining_bytes {
                            Self::SetError(this, error::CBOR_INVALID_STRING8);
                            return;
                        }
                        Self::SetToken(this, cbor_token_tag::STRING8, token_byte_length);
                    }
                    major_type::BYTE_STRING => {
                        // Length must be divisible by 2 since UTF16 is 2 bytes per
                        // character, hence the &1 check.
                        if bytes_read == 0
                            || (*this).token_start_internal_value_ > kMaxValidLength
                            || ((*this).token_start_internal_value_ & 1) != 0
                        {
                            Self::SetError(this, error::CBOR_INVALID_STRING16);
                            return;
                        }
                        let token_byte_length: usize = (*this).token_start_internal_value_.wrapping_add(bytes_read);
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

// When parsing CBOR, we limit recursion depth for objects and arrays
// to this constant.
pub const kStackLimit: i32 = 300;

pub unsafe fn ParseUTF16String(tokenizer: *mut CBORTokenizer, out: *mut ParserHandler) {
    let mut value = __Cr_vector_u16_afb8d::new();
    let _value = rt::guard(&raw mut value);
    let rep = CBORTokenizer::GetString16WireRep(tokenizer);
    let mut ii: usize = 0;
    while ii < rep.size() {
        __Cr_vector_u16_afb8d::__Cr_push_back_u16_ref_ccd42(
            &raw mut value,
            &mut (((*rep.op_index(ii.wrapping_add(1)) as u16) << 8) | *rep.op_index(ii) as u16),
        );
        ii = ii.wrapping_add(2);
    }
    ((**(out as *const *const ParserHandler_vtable)).HandleString16)(
        out,
        span_const_u16::new_vector_u16_ref(&raw mut value),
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
    let pos_past_envelope: usize =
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

// |bytes| must start with the indefinite length array byte, so basically,
// ParseArray may only be called after an indefinite length array has been
// detected.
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

// |bytes| must start with the indefinite length array byte, so basically,
// ParseArray may only be called after an indefinite length array has been
// detected.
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

pub unsafe fn ParseCBOR(bytes: span_const_u8, out: *mut ParserHandler) {
    if bytes.empty() {
        ((**(out as *const *const ParserHandler_vtable)).HandleError)(
            out,
            Status::new_Error(error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 0),
        );
        return;
    }
    let mut tokenizer = rt::room!(CBORTokenizer);
    CBORTokenizer::ctor(&raw mut tokenizer, bytes);
    let _tokenizer = rt::guard(&raw mut tokenizer);
    if CBORTokenizer::TokenTag(&raw const tokenizer) == cbor_token_tag::ERROR_VALUE {
        ((**(out as *const *const ParserHandler_vtable)).HandleError)(out, CBORTokenizer::Status(&raw const tokenizer));
        return;
    }
    if !ParseValue(0, &raw mut tokenizer, out) {
        return;
    }
    if CBORTokenizer::TokenTag(&raw const tokenizer) == cbor_token_tag::DONE {
        return;
    }
    if CBORTokenizer::TokenTag(&raw const tokenizer) == cbor_token_tag::ERROR_VALUE {
        ((**(out as *const *const ParserHandler_vtable)).HandleError)(out, CBORTokenizer::Status(&raw const tokenizer));
        return;
    }
    ((**(out as *const *const ParserHandler_vtable)).HandleError)(
        out,
        Status::new_Error(error::CBOR_TRAILING_JUNK, CBORTokenizer::Status(&raw const tokenizer).pos),
    );
}

pub unsafe fn AppendString8EntryToCBORMap(
    string8_key: span_const_u8,
    string8_value: span_const_u8,
    cbor: *mut vector_u8,
) -> Status {
    let bytes = span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(cbor);
    let mut tokenizer = rt::room!(CBORTokenizer);
    CBORTokenizer::ctor(&raw mut tokenizer, bytes);
    let _tokenizer = rt::guard(&raw mut tokenizer);
    if CBORTokenizer::TokenTag(&raw const tokenizer) == cbor_token_tag::ERROR_VALUE {
        return CBORTokenizer::Status(&raw const tokenizer);
    }
    if CBORTokenizer::TokenTag(&raw const tokenizer) != cbor_token_tag::ENVELOPE {
        return Status::new_Error(error::CBOR_INVALID_ENVELOPE, 0);
    }
    let env_header = *CBORTokenizer::GetEnvelopeHeader(&raw const tokenizer);
    let old_size = vector_u8::size(cbor);
    if old_size != env_header.outer_size() {
        return Status::new_Error(error::CBOR_INVALID_ENVELOPE, 0);
    }
    if *CBORTokenizer::GetEnvelopeContents(&raw const tokenizer).op_index(0) != EncodeIndefiniteLengthMapStart() {
        return Status::new_Error(error::CBOR_MAP_START_EXPECTED, env_header.header_size());
    }
    if *bytes.op_index(bytes.size().wrapping_sub(1)) != EncodeStop() {
        return Status::new_Error(error::CBOR_MAP_STOP_EXPECTED, vector_u8::size(cbor).wrapping_sub(1));
    }
    // We generally accept envelope headers with size specified in all possible
    // widths, but when it comes to modifying, we only support the fixed 4 byte
    // widths that we produce.
    let byte_string_pos = if *bytes.op_index(1) == kCBOREnvelopeTag { 2i32 } else { 1i32 } as usize;
    if *bytes.op_index(byte_string_pos) != kInitialByteFor32BitLengthByteString {
        return Status::new_Error(error::CBOR_INVALID_ENVELOPE, byte_string_pos);
    }
    vector_u8::pop_back(cbor);
    EncodeString8(string8_key, cbor);
    EncodeString8(string8_value, cbor);
    vector_u8::__Cr_push_back_u8_ref_069f1(cbor, &mut EncodeStop());
    let new_envelope_size: usize = env_header.content_size().wrapping_add(vector_u8::size(cbor).wrapping_sub(old_size));
    if new_envelope_size > u32::MAX as usize {
        return Status::new_Error(error::CBOR_ENVELOPE_SIZE_LIMIT_EXCEEDED, 0);
    }
    let mut out: __wrap_iter_u8_ptr =
        vector_u8::begin(cbor).op_add(env_header.header_size() as isize).op_sub(size_of::<i32>() as isize);
    *__wrap_iter_u8_ptr::op_post_inc(&raw mut out, 0).op_deref() = ((new_envelope_size >> 24) & 0xff) as u8;
    *__wrap_iter_u8_ptr::op_post_inc(&raw mut out, 0).op_deref() = ((new_envelope_size >> 16) & 0xff) as u8;
    *__wrap_iter_u8_ptr::op_post_inc(&raw mut out, 0).op_deref() = ((new_envelope_size >> 8) & 0xff) as u8;
    *out.op_deref() = (new_envelope_size & 0xff) as u8;
    Status::new()
}

pub unsafe fn GetString8ValueFromMap(message: span_const_u8, string8_key: span_const_u8) -> span_const_u8 {
    let mut tokenizer = rt::room!(CBORTokenizer);
    CBORTokenizer::ctor(&raw mut tokenizer, message);
    let _tokenizer = rt::guard(&raw mut tokenizer);
    if CBORTokenizer::TokenTag(&raw const tokenizer) != cbor_token_tag::ENVELOPE {
        return span_const_u8::new();
    }
    CBORTokenizer::EnterEnvelope(&raw mut tokenizer);
    if CBORTokenizer::TokenTag(&raw const tokenizer) != cbor_token_tag::MAP_START {
        return span_const_u8::new();
    }
    CBORTokenizer::Next(&raw mut tokenizer);
    let mut result = span_const_u8::new();
    let mut found_key: bool = false;
    let mut found_value: bool = false;
    let mut is_key: bool = true;
    while CBORTokenizer::TokenTag(&raw const tokenizer) != cbor_token_tag::STOP
        && CBORTokenizer::TokenTag(&raw const tokenizer) != cbor_token_tag::DONE
        && CBORTokenizer::TokenTag(&raw const tokenizer) != cbor_token_tag::ERROR_VALUE
    {
        if CBORTokenizer::TokenTag(&raw const tokenizer) == cbor_token_tag::MAP_START
            || CBORTokenizer::TokenTag(&raw const tokenizer) == cbor_token_tag::ARRAY_START
        {
            return span_const_u8::new();
        }
        if is_key {
            if CBORTokenizer::TokenTag(&raw const tokenizer) == cbor_token_tag::STRING8
                && SpanEquals_span_const_u8(CBORTokenizer::GetString8(&raw const tokenizer), string8_key)
            {
                if found_key {
                    return span_const_u8::new();
                }
                found_key = true;
            }
        } else if found_key && !found_value {
            if CBORTokenizer::TokenTag(&raw const tokenizer) == cbor_token_tag::STRING8 {
                result = CBORTokenizer::GetString8(&raw const tokenizer);
            }
            found_value = true;
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        is_key = !is_key;
    }
    if CBORTokenizer::TokenTag(&raw const tokenizer) != cbor_token_tag::STOP {
        return span_const_u8::new();
    }
    result
}

pub unsafe fn HasKeyInMap(message: span_const_u8, key: span_const_u8) -> bool {
    let mut tokenizer = rt::room!(CBORTokenizer);
    CBORTokenizer::ctor(&raw mut tokenizer, message);
    let _tokenizer = rt::guard(&raw mut tokenizer);
    if CBORTokenizer::TokenTag(&raw const tokenizer) != cbor_token_tag::ENVELOPE {
        return false;
    }
    CBORTokenizer::EnterEnvelope(&raw mut tokenizer);
    if CBORTokenizer::TokenTag(&raw const tokenizer) != cbor_token_tag::MAP_START {
        return false;
    }
    CBORTokenizer::Next(&raw mut tokenizer);
    let mut is_key: bool = true;
    let mut nested_depth: usize = 0;
    while CBORTokenizer::TokenTag(&raw const tokenizer) != cbor_token_tag::DONE
        && CBORTokenizer::TokenTag(&raw const tokenizer) != cbor_token_tag::ERROR_VALUE
    {
        if CBORTokenizer::TokenTag(&raw const tokenizer) == cbor_token_tag::STOP {
            if nested_depth == 0 {
                break;
            }
            nested_depth = nested_depth.wrapping_sub(1);
            if nested_depth == 0 {
                is_key = !is_key;
            }
            CBORTokenizer::Next(&raw mut tokenizer);
            continue;
        }
        if CBORTokenizer::TokenTag(&raw const tokenizer) == cbor_token_tag::MAP_START
            || CBORTokenizer::TokenTag(&raw const tokenizer) == cbor_token_tag::ARRAY_START
        {
            nested_depth = nested_depth.wrapping_add(1);
            CBORTokenizer::Next(&raw mut tokenizer);
            continue;
        }
        if nested_depth > 0 {
            CBORTokenizer::Next(&raw mut tokenizer);
            continue;
        }
        if is_key {
            if CBORTokenizer::TokenTag(&raw const tokenizer) == cbor_token_tag::STRING8
                && SpanEquals_span_const_u8(CBORTokenizer::GetString8(&raw const tokenizer), key)
            {
                return true;
            }
        }
        CBORTokenizer::Next(&raw mut tokenizer);
        is_key = !is_key;
    }
    false
}

// An envelope indicates the byte length of a wrapped item.
// We use this for maps and array, which allows the decoder
// to skip such (nested) values whole sale.
// It's implemented as a CBOR tag (major type 6) with additional
// info = 24, followed by a byte string with a 32 bit length value;
// so the maximal structure that we can wrap is 2^32 bits long.
// See also: https://tools.ietf.org/html/rfc7049#section-2.4.4.1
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

// Tags for the tokens within a CBOR message that CBORTokenizer understands.
// Note that this is not the same terminology as the CBOR spec (RFC 7049),
// but rather, our adaptation. For instance, we lump unsigned and signed
// major type into INT32 here (and disallow values outside the int32_t range).
pub type CBORTokenTag = i32;
pub mod cbor_token_tag {
    pub const ERROR_VALUE: i32 = 0;
    pub const TRUE_VALUE: i32 = 1;
    pub const FALSE_VALUE: i32 = 2;
    pub const NULL_VALUE: i32 = 3;
    pub const INT32: i32 = 4;
    pub const DOUBLE: i32 = 5;
    pub const STRING8: i32 = 6;
    pub const STRING16: i32 = 7;
    pub const BINARY: i32 = 8;
    pub const MAP_START: i32 = 9;
    pub const ARRAY_START: i32 = 10;
    pub const STOP: i32 = 11;
    pub const ENVELOPE: i32 = 12;
    pub const DONE: i32 = 13;
}

// The major types from RFC 7049 Section 2.1.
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

// CBORTokenizer segments a CBOR message, presenting the tokens therein as
// numbers, strings, etc. This is not a complete CBOR parser, but makes it much
// easier to implement one (e.g. ParseCBOR, above). It can also be used to parse
// messages partially.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CBORTokenizer {
    pub bytes_: span_const_u8,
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
