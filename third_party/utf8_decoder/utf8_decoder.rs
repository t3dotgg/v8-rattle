// From third_party/utf8-decoder/utf8-decoder.h

// See http://bjoern.hoehrmann.de/utf-8/decoder/dfa/ for details.
// The remapped transition table is justified at
// https://docs.google.com/spreadsheets/d/1AZcQwuEL93HmNCljJWUwFMGqf7JAQ0puawZaUgP0E14

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8DfaDecoder {
    pub _empty: u8,
}

pub type Utf8DfaDecoder_State = u8;
impl Utf8DfaDecoder {
    pub const kReject: Utf8DfaDecoder_State = 0;
    pub const kAccept: Utf8DfaDecoder_State = 12;
    pub const kTwoByte: Utf8DfaDecoder_State = 24;
    pub const kThreeByte: Utf8DfaDecoder_State = 36;
    pub const kThreeByteLowMid: Utf8DfaDecoder_State = 48;
    pub const kFourByte: Utf8DfaDecoder_State = 60;
    pub const kFourByteLow: Utf8DfaDecoder_State = 72;
    pub const kThreeByteHigh: Utf8DfaDecoder_State = 84;
    pub const kFourByteMidHigh: Utf8DfaDecoder_State = 96;

    #[inline]
    pub unsafe fn Decode(byte: u8, state: *mut Utf8DfaDecoder_State, buffer: *mut u32) {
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
        let type_ = *(Utf8DfaDecoder_Decode_transitions.p() as *const u8).offset(byte as isize);
        *state = *(Utf8DfaDecoder_Decode_states.p() as *const u8)
            .offset((*state as i32).wrapping_add(type_ as i32) as isize);
        *buffer = (*buffer << 6) | (byte as i32 & 0x7Fi32.wrapping_shr((type_ as i32 >> 1) as u32)) as u32;
    }
}

/// This first table maps bytes to character to a transition.
pub static Utf8DfaDecoder_Decode_transitions: rt::Const<[u8; 256]> = rt::Const::new([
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
pub static Utf8DfaDecoder_Decode_states: rt::Const<[u8; 108]> = rt::Const::new([
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 24, 36, 48, 60, 72, 0, 84, 96, 0, 12, 12, 12, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 24, 24, 24, 0, 0, 0, 0, 0, 0, 0, 0, 0, 24, 24, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 36, 36, 36, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 36, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 36, 36, 0, 0, 0, 0, 0, 0, 0, 0,
]);
