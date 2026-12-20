// From third_party/utf8-decoder/generalized-utf8-decoder.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneralizedUtf8DfaDecoder {
    pub _empty: u8,
}

pub type GeneralizedUtf8DfaDecoder_State = u8;
impl GeneralizedUtf8DfaDecoder {
    pub const kReject: GeneralizedUtf8DfaDecoder_State = 0;
    pub const kAccept: GeneralizedUtf8DfaDecoder_State = 11;
    pub const kTwoByte: GeneralizedUtf8DfaDecoder_State = 22;
    pub const kThreeByte: GeneralizedUtf8DfaDecoder_State = 33;
    pub const kFourByte: GeneralizedUtf8DfaDecoder_State = 44;
    pub const kFourByteLow: GeneralizedUtf8DfaDecoder_State = 55;
    pub const kThreeByteHigh: GeneralizedUtf8DfaDecoder_State = 66;
    pub const kFourByteMidHigh: GeneralizedUtf8DfaDecoder_State = 77;

    #[inline]
    pub unsafe fn Decode(byte: u8, state: *mut GeneralizedUtf8DfaDecoder_State, buffer: *mut u32) {
        //   1. The transition value for 1-byte encodings should have the value 0 or
        //      1 so that we preserve all of the low 7 bits.
        //   2. Continuation bytes (0x80 to 0xBF) are of the form 0b10xxxxxx, and
        //      therefore should have transition value between 0 and 3.
        //   3. Leading bytes for 2-byte encodings are of the form 0b110yyyyy, and
        //      therefore the transition value can be between 2 and 5.
        //   4. Leading bytes for 3-byte encodings (0b1110zzzz) need transition
        //      value between 4 and 7.
        //   5. Leading bytes for 4-byte encodings (0b11110uuu) need transition
        //      value between 6 and 9.
        //   6. We need more states to impose irregular constraints.  Sometimes we
        //      can use the knowldege that e.g. some high significant bits of the
        //      xxxx in 0b1110xxxx are 0, then we can use a higher transition value.
        //   7. Transitions to invalid states can use any transition value.
        // This second table maps a state to a new state when adding a transition.
        //  00-7F
        //  |   80-8F
        //  |   |   90-9F
        //  |   |   |   A0-BF
        //  |   |   |   |   C2-DF
        //  |   |   |   |   |   E1-EF
        //  |   |   |   |   |   |   F1-F3
        //  |   |   |   |   |   |   |   F4
        //  |   |   |   |   |   |   |   |   C0, C1, F5-FF
        //  |   |   |   |   |   |   |   |   |  E0
        //  |   |   |   |   |   |   |   |   |  |   F0
        let type_ = *(GeneralizedUtf8DfaDecoder_Decode_transitions.p() as *const u8).offset(byte as isize);
        *state = *(GeneralizedUtf8DfaDecoder_Decode_states.p() as *const u8)
            .offset((*state as i32).wrapping_add(type_ as i32) as isize);
        *buffer = (*buffer << 6) | (byte as i32 & 0x7Fi32.wrapping_shr((type_ as i32 >> 1) as u32)) as u32;
    }
}

//   1. The transition value for 1-byte encodings should have the value 0 or
//      1 so that we preserve all of the low 7 bits.
//   2. Continuation bytes (0x80 to 0xBF) are of the form 0b10xxxxxx, and
//      therefore should have transition value between 0 and 3.
//   3. Leading bytes for 2-byte encodings are of the form 0b110yyyyy, and
//      therefore the transition value can be between 2 and 5.
//   4. Leading bytes for 3-byte encodings (0b1110zzzz) need transition
//      value between 4 and 7.
//   5. Leading bytes for 4-byte encodings (0b11110uuu) need transition
//      value between 6 and 9.
//   6. We need more states to impose irregular constraints.  Sometimes we
//      can use the knowldege that e.g. some high significant bits of the
//      xxxx in 0b1110xxxx are 0, then we can use a higher transition value.
//   7. Transitions to invalid states can use any transition value.
pub static GeneralizedUtf8DfaDecoder_Decode_transitions: rt::Const<[u8; 256]> = rt::Const::new([
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2,
    2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3,
    3, 3, 8, 8, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 9, 5, 5, 5,
    5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 10, 6, 6, 6, 7, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8,
]);

// This second table maps a state to a new state when adding a transition.
//  00-7F
//  |   80-8F
//  |   |   90-9F
//  |   |   |   A0-BF
//  |   |   |   |   C2-DF
//  |   |   |   |   |   E1-EF
//  |   |   |   |   |   |   F1-F3
//  |   |   |   |   |   |   |   F4
//  |   |   |   |   |   |   |   |   C0, C1, F5-FF
//  |   |   |   |   |   |   |   |   |  E0
//  |   |   |   |   |   |   |   |   |  |   F0
pub static GeneralizedUtf8DfaDecoder_Decode_states: rt::Const<[u8; 88]> = rt::Const::new([
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 11, 0, 0, 0, 22, 33, 44, 55, 0, 66, 77, 0, 11, 11, 11, 0, 0, 0, 0, 0, 0, 0, 0, 22,
    22, 22, 0, 0, 0, 0, 0, 0, 0, 0, 33, 33, 33, 0, 0, 0, 0, 0, 0, 0, 0, 33, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 22, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 33, 33, 0, 0, 0, 0, 0, 0, 0,
]);
