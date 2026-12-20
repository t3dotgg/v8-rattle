// From third_party/utf8-decoder/utf8-decoder.h

use crate::third_party::utf8_decoder::generalized_utf8_decoder::Decode;

// See http://bjoern.hoehrmann.de/utf-8/decoder/dfa/ for details.
// The remapped transition table is justified at
// https://docs.google.com/spreadsheets/d/1AZcQwuEL93HmNCljJWUwFMGqf7JAQ0puawZaUgP0E14

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8DfaDecoder {
    pub _empty: u8,
}

pub type Utf8DfaDecoderState = u8;
impl Utf8DfaDecoder {
    pub const REJECT: Utf8DfaDecoderState = 0;
    pub const ACCEPT: Utf8DfaDecoderState = 12;
    pub const TWO_BYTE: Utf8DfaDecoderState = 24;
    pub const THREE_BYTE: Utf8DfaDecoderState = 36;
    pub const THREE_BYTE_LOW_MID: Utf8DfaDecoderState = 48;
    pub const FOUR_BYTE: Utf8DfaDecoderState = 60;
    pub const FOUR_BYTE_LOW: Utf8DfaDecoderState = 72;
    pub const THREE_BYTE_HIGH: Utf8DfaDecoderState = 84;
    pub const FOUR_BYTE_MID_HIGH: Utf8DfaDecoderState = 96;

    #[inline]
    pub unsafe fn decode(byte: u8, state: *mut Utf8DfaDecoderState, buffer: *mut u32) {
        // This first table maps bytes to character to a transition.
        // This second table maps a state to a new state when adding a transition.
        //  00-7F
        //  |   80-8F
        //  |   |   90-9F
        //  |   |   |   A0-BF
        //  |   |   |   |   C2-DF
        //  |   |   |   |   |   E1-EC, EE, EF
        //  |   |   |   |   |   |   ED
        //  |   |   |   |   |   |   |   F1-F3
        //  |   |   |   |   |   |   |   |   F4
        //  |   |   |   |   |   |   |   |   |   C0, C1, F5-FF
        //  |   |   |   |   |   |   |   |   |   |  E0
        //  |   |   |   |   |   |   |   |   |   |  |   F0
        let type_ = *(DECODE_TRANSITIONS.p() as *const u8).offset(byte as isize);
        *state = *(DECODE_STATES.p() as *const u8).offset((*state as i32 + type_ as i32) as isize);
        *buffer = (*buffer << 6) | (byte as i32 & 0x7Fi32.wrapping_shr((type_ as i32 >> 1) as u32)) as u32;
    }
}

/// This first table maps bytes to character to a transition.
pub static DECODE_TRANSITIONS: rt::Const<[u8; 256]> = rt::Const::new([
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2,
    2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3,
    3, 3, 9, 9, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 10, 5, 5, 5,
    5, 5, 5, 5, 5, 5, 5, 5, 5, 6, 5, 5, 11, 7, 7, 7, 8, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9,
]);

/// This second table maps a state to a new state when adding a transition.
///  00-7F
///  |   80-8F
///  |   |   90-9F
///  |   |   |   A0-BF
///  |   |   |   |   C2-DF
///  |   |   |   |   |   E1-EC, EE, EF
///  |   |   |   |   |   |   ED
///  |   |   |   |   |   |   |   F1-F3
///  |   |   |   |   |   |   |   |   F4
///  |   |   |   |   |   |   |   |   |   C0, C1, F5-FF
///  |   |   |   |   |   |   |   |   |   |  E0
///  |   |   |   |   |   |   |   |   |   |  |   F0
pub static DECODE_STATES: rt::Const<[u8; 108]> = rt::Const::new([
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 24, 36, 48, 60, 72, 0, 84, 96, 0, 12, 12, 12, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 24, 24, 24, 0, 0, 0, 0, 0, 0, 0, 0, 0, 24, 24, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 36, 36, 36, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 36, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 36, 36, 0, 0, 0, 0, 0, 0, 0, 0,
]);

impl Decode for Utf8DfaDecoder {
    #[inline(always)]
    unsafe fn decode(byte: u8, state: *mut Utf8DfaDecoderState, buffer: *mut u32) {
        Utf8DfaDecoder::decode(byte, state, buffer)
    }
}
