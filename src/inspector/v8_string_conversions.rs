// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-string-conversions.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::copies::lib::__memory::allocator::__Cr_allocator_u16_bd7c8;
use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_c6c82;
use crate::src::copies::lib::string::u16string;

pub unsafe fn isASCII(c: u16) -> bool { (c as i32 & !0x7F) == 0 }

pub const replacementCharacter: u16 = 0xFFFD;

#[inline]
pub unsafe fn inlineUTF8SequenceLengthNonASCII(b0: i8) -> i32 {
    if (b0 as i32 & 0xC0) != 0xC0 {
        return 0;
    }
    if (b0 as i32 & 0xE0) == 0xC0 {
        return 2;
    }
    if (b0 as i32 & 0xF0) == 0xE0 {
        return 3;
    }
    if (b0 as i32 & 0xF8) == 0xF0 {
        return 4;
    }
    0
}

#[inline]
pub unsafe fn inlineUTF8SequenceLength(b0: i8) -> i32 {
    if isASCII(b0 as u16) { 1 } else { inlineUTF8SequenceLengthNonASCII(b0) }
}

// Once the bits are split out into bytes of UTF-8, this is a mask OR-ed
// into the first byte, depending on how many bytes follow.  There are
// as many entries in this table as there are UTF-8 sequence types.
// (I.e., one byte sequence, two byte... etc.). Remember that sequences
// for *legal* UTF-8 will be 4 or fewer bytes total.
pub static firstByteMark: rt::Const<[u8; 7]> = rt::Const::new([0, 0, 0xC0, 0xE0, 0xF0, 0xF8, 0xFC]);

pub type ConversionResult = u32;
pub const conversionOK: ConversionResult = 0;
pub const sourceExhausted: ConversionResult = 1;
pub const targetExhausted: ConversionResult = 2;
pub const sourceIllegal: ConversionResult = 3;

pub unsafe fn convertUTF16ToUTF8(
    sourceStart: *mut *const u16,
    sourceEnd: *const u16,
    targetStart: *mut *mut i8,
    targetEnd: *mut i8,
    strict: bool,
) -> ConversionResult {
    let mut result: ConversionResult = conversionOK;
    let mut source = *sourceStart;
    let mut target = *targetStart;
    while source < sourceEnd {
        let mut bytesToWrite: u32 = 0;
        let byteMask: u32 = 0xBF;
        let byteMark: u32 = 0x80;
        let oldSource = source;
        let mut ch: u32 = *source as u32;
        source = source.add(1);
        // If we have a surrogate pair, convert to UChar32 first.
        if ch >= 0xD800 && ch <= 0xDBFF {
            // If the 16 bits following the high surrogate are in the source buffer...
            if source < sourceEnd {
                let ch2 = *source as u32;
                // If it's a low surrogate, convert to UChar32.
                if ch2 >= 0xDC00 && ch2 <= 0xDFFF {
                    ch = (ch.wrapping_sub(0xD800) << 10).wrapping_add(ch2.wrapping_sub(0xDC00)).wrapping_add(0x0010000);
                    source = source.add(1);
                } else if strict {
                    source = source.sub(1);
                    result = sourceIllegal;
                    break;
                }
            } else {
                source = source.sub(1);
                result = sourceExhausted;
                break;
            }
        } else if strict {
            // UTF-16 surrogate values are illegal in UTF-32
            if ch >= 0xDC00 && ch <= 0xDFFF {
                source = source.sub(1);
                result = sourceIllegal;
                break;
            }
        }
        // Figure out how many bytes the result will require
        if ch < 0x80 {
            bytesToWrite = 1;
        } else if ch < 0x800 {
            bytesToWrite = 2;
        } else if ch < 0x10000 {
            bytesToWrite = 3;
        } else if ch < 0x110000 {
            bytesToWrite = 4;
        } else {
            bytesToWrite = 3;
            ch = replacementCharacter as u32;
        }
        target = target.offset(bytesToWrite as isize);
        if target > targetEnd {
            source = oldSource;
            target = target.offset((bytesToWrite as isize).wrapping_neg());
            result = targetExhausted;
            break;
        }
        match bytesToWrite {
            4 | 3 | 2 | 1 => {
                'case: {
                    'case2: {
                        'case3: {
                            match bytesToWrite {
                                4 => {}
                                3 => break 'case3,
                                2 => break 'case2,
                                _ => break 'case,
                            }
                            target = target.sub(1);
                            *target = ((ch | byteMark) & byteMask) as i8;
                            ch >>= 6;
                        }
                        target = target.sub(1);
                        *target = ((ch | byteMark) & byteMask) as i8;
                        ch >>= 6;
                    }
                    target = target.sub(1);
                    *target = ((ch | byteMark) & byteMask) as i8;
                    ch >>= 6;
                }
                target = target.sub(1);
                *target = (ch | *(firstByteMark.p() as *const u8).offset(bytesToWrite as isize) as u32) as i8;
            }
            _ => {}
        }
        target = target.offset(bytesToWrite as isize);
    }
    *sourceStart = source;
    *targetStart = target;
    result
}

// This must be called with the length pre-determined by the first byte.
// If presented with a length > 4, this returns false.  The Unicode
// definition of UTF-8 goes up to 4-byte sequences.
pub unsafe fn isLegalUTF8(source: *const u8, length: i32) -> bool {
    let mut a: u8 = 0;
    let mut srcptr: *const u8 = source.offset(length as isize);
    match length {
        4 | 3 | 2 | 1 => {
            'case: {
                'case2: {
                    'case3: {
                        match length {
                            4 => {}
                            3 => break 'case3,
                            2 => break 'case2,
                            _ => break 'case,
                        }
                        srcptr = srcptr.sub(1);
                        a = *srcptr;
                        if a < 0x80 || a > 0xBF {
                            return false;
                        }
                    }
                    srcptr = srcptr.sub(1);
                    a = *srcptr;
                    if a < 0x80 || a > 0xBF {
                        return false;
                    }
                }
                srcptr = srcptr.sub(1);
                a = *srcptr;
                if a > 0xBF {
                    return false;
                }
                // no fall-through in this inner switch
                match *source {
                    224 => {
                        if a < 0xA0 {
                            return false;
                        }
                    }
                    237 => {
                        if a > 0x9F {
                            return false;
                        }
                    }
                    240 => {
                        if a < 0x90 {
                            return false;
                        }
                    }
                    244 => {
                        if a > 0x8F {
                            return false;
                        }
                    }
                    _ => {
                        if a < 0x80 {
                            return false;
                        }
                    }
                }
            }
            if *source >= 0x80 && *source < 0xC2 {
                return false;
            }
        }
        _ => return false,
    }
    if *source > 0xF4 {
        return false;
    }
    true
}

// Magic values subtracted from a buffer value during UTF8 conversion.
// This table contains as many values as there might be trailing bytes
// in a UTF-8 sequence.
pub static offsetsFromUTF8: rt::Const<[u32; 6]> =
    rt::Const::new([0, 0x00003080, 0x000E2080, 0x03C82080, 0xFA082080, 0x82082080]);

#[inline]
pub unsafe fn readUTF8Sequence(sequence: *mut *const i8, length: usize) -> u32 {
    let mut character: u32 = 0;
    // The cases all fall through.
    match length {
        6 | 5 | 4 | 3 | 2 | 1 => {
            'case: {
                'case2: {
                    'case3: {
                        'case4: {
                            'case5: {
                                match length {
                                    6 => {}
                                    5 => break 'case5,
                                    4 => break 'case4,
                                    3 => break 'case3,
                                    2 => break 'case2,
                                    _ => break 'case,
                                }
                                character = character.wrapping_add(*{
                                    let v_1 = *sequence;
                                    *sequence = v_1.add(1);
                                    v_1
                                } as u8 as u32);
                                character <<= 6;
                            }
                            character = character.wrapping_add(*{
                                let v_2 = *sequence;
                                *sequence = v_2.add(1);
                                v_2
                            } as u8 as u32);
                            character <<= 6;
                        }
                        character = character.wrapping_add(*{
                            let v_3 = *sequence;
                            *sequence = v_3.add(1);
                            v_3
                        } as u8 as u32);
                        character <<= 6;
                    }
                    character = character.wrapping_add(*{
                        let v_4 = *sequence;
                        *sequence = v_4.add(1);
                        v_4
                    } as u8 as u32);
                    character <<= 6;
                }
                character = character.wrapping_add(*{
                    let v_5 = *sequence;
                    *sequence = v_5.add(1);
                    v_5
                } as u8 as u32);
                character <<= 6;
            }
            character = character.wrapping_add(*{
                let v_6 = *sequence;
                *sequence = v_6.add(1);
                v_6
            } as u8 as u32);
        }
        _ => {}
    }
    character.wrapping_sub(*(offsetsFromUTF8.p() as *const u32).add(length.wrapping_sub(1)))
}

pub unsafe fn convertUTF8ToUTF16(
    sourceStart: *mut *const i8,
    sourceEnd: *const i8,
    targetStart: *mut *mut u16,
    targetEnd: *mut u16,
    sourceAllASCII: *mut bool,
    strict: bool,
) -> ConversionResult {
    let mut result: ConversionResult = conversionOK;
    let mut source = *sourceStart;
    let mut target = *targetStart;
    let mut orAllData: u16 = 0;
    while source < sourceEnd {
        let utf8SequenceLength = inlineUTF8SequenceLength(*source);
        if rt::ptr_diff(sourceEnd, source) < utf8SequenceLength as isize {
            result = sourceExhausted;
            break;
        }
        // Do this check whether lenient or strict
        if !isLegalUTF8(source as *const u8, utf8SequenceLength) {
            result = sourceIllegal;
            break;
        }
        let character = readUTF8Sequence(&raw mut source, utf8SequenceLength as usize);
        if target >= targetEnd {
            source = source.offset((utf8SequenceLength as isize).wrapping_neg());
            result = targetExhausted;
            break;
        }
        if character <= 0xFFFF {
            // UTF-16 surrogate values are illegal in UTF-32
            if (character & 0xFFFFF800) == 0xD800 {
                if strict {
                    source = source.offset((utf8SequenceLength as isize).wrapping_neg());
                    result = sourceIllegal;
                    break;
                }
                let v_1 = target;
                target = v_1.add(1);
                *v_1 = replacementCharacter;
                orAllData |= replacementCharacter;
            } else {
                let v_2 = target;
                target = v_2.add(1);
                *v_2 = character as u16;
                orAllData |= character as u16;
            }
        } else if character.wrapping_sub(0x010000) <= 0xFFFFF {
            // target is a character in range 0xFFFF - 0x10FFFF
            if target.add(1) >= targetEnd {
                source = source.offset((utf8SequenceLength as isize).wrapping_neg());
                result = targetExhausted;
                break;
            }
            let v_3 = target;
            target = v_3.add(1);
            *v_3 = (character >> 10).wrapping_add(0xD7C0) as u16;
            let v_4 = target;
            target = v_4.add(1);
            *v_4 = ((character & 0x3FF) | 0xDC00) as u16;
            orAllData = 0xFFFF;
        } else if strict {
            source = source.offset((utf8SequenceLength as isize).wrapping_neg());
            result = sourceIllegal;
            break;
        } else {
            let v_5 = target;
            target = v_5.add(1);
            *v_5 = replacementCharacter;
            orAllData |= replacementCharacter;
        }
    }
    *sourceStart = source;
    *targetStart = target;
    if !sourceAllASCII.is_null() {
        *sourceAllASCII = (orAllData as i32 & !0x7F) == 0;
    }
    result
}

// Helper to write a three-byte UTF-8 code point to the buffer, caller must
// check room is available.
#[inline]
pub unsafe fn putUTF8Triple(buffer: *mut *mut i8, ch: u16) {
    let v_1 = *buffer;
    *buffer = v_1.add(1);
    *v_1 = (((ch as i32 >> 12) & 0x0F) | 0xE0) as i8;
    let v_2 = *buffer;
    *buffer = v_2.add(1);
    *v_2 = (((ch as i32 >> 6) & 0x3F) | 0x80) as i8;
    let v_3 = *buffer;
    *buffer = v_3.add(1);
    *v_3 = ((ch & 0x3F) | 0x80) as i8;
}

pub unsafe fn UTF16ToUTF8(ret: *mut string, stringStart: *const u16, length: usize) {
    if stringStart.is_null() || length == 0 {
        string::ctor(ret);
        return;
    }
    // Allocate a buffer big enough to hold all the characters
    // (an individual UTF-16 UChar can only expand to 3 UTF-8 bytes).
    // Optimization ideas, if we find this function is hot:
    //  * We could speculatively create a CStringBuffer to contain 'length'
    //    characters, and resize if necessary (i.e. if the buffer contains
    //    non-ascii characters). (Alternatively, scan the buffer first for
    //    ascii characters, so we know this will be sufficient).
    //  * We could allocate a CStringBuffer with an appropriate size to
    //    have a good chance of being able to write the string into the
    //    buffer without reallocing (say, 1.5 x length).
    if length > (u32::MAX / 3) as usize {
        string::ctor(ret);
        return;
    }
    string::ctor_0_usize(ret, length.wrapping_mul(3), 0, rt::zeroed!(allocator_i8));
    let _output = rt::guard(ret);
    let mut characters = stringStart;
    let characters_end: *const u16 = characters.add(length);
    let mut buffer: *mut i8 = string::begin(ret).__Cr_op_deref_const_31ed8();
    // Dereferencing output.end() is not allowed in some STL libraries, like
    // Microsoft STL. Compute the end pointer without dereferencing.
    let buffer_end: *mut i8 = buffer.add(string::size(ret));
    while characters < characters_end {
        // Use strict conversion to detect unpaired surrogates.
        let result = convertUTF16ToUTF8(&raw mut characters, characters_end, &raw mut buffer, buffer_end, true);
        // Conversion fails when there is an unpaired surrogate.  Put
        // replacement character (U+FFFD) instead of the unpaired
        // surrogate.
        if result as i32 != conversionOK as i32 {
            putUTF8Triple(&raw mut buffer, replacementCharacter);
            characters = characters.add(1);
        }
    }
    string::resize(ret, rt::ptr_diff(buffer, string::data(ret)) as usize);
    _output.forget();
}

pub unsafe fn UTF8ToUTF16(ret: *mut u16string, stringStart: *const i8, length: usize) {
    if stringStart.is_null() || length == 0 {
        u16string::ctor(ret);
        return;
    }
    let mut buffer = rt::room!(__Cr_vector_u16_c6c82);
    __Cr_vector_u16_c6c82::ctor(&raw mut buffer, length);
    let _buffer = rt::guard(&raw mut buffer);
    let bufferStart = __Cr_vector_u16_c6c82::data(&raw mut buffer);
    let mut bufferCurrent = bufferStart;
    let mut stringCurrent = stringStart;
    if convertUTF8ToUTF16(
        &raw mut stringCurrent,
        stringStart.add(length),
        &raw mut bufferCurrent,
        bufferCurrent.add(__Cr_vector_u16_c6c82::size(&raw const buffer)),
        std::ptr::null_mut::<bool>(),
        true,
    ) as i32
        != conversionOK as i32
    {
        u16string::ctor(ret);
        return;
    }
    let utf16Length = rt::ptr_diff(bufferCurrent, bufferStart) as usize;
    u16string::ctor_u16_ptr_0(ret, bufferStart, bufferStart.add(utf16Length), rt::zeroed!(__Cr_allocator_u16_bd7c8));
}
