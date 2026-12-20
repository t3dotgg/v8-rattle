// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-string-conversions.cc

use std::ptr;
use crate::lib::memory::allocator;
use crate::lib::string::{__char_traits_base, string, u16string};
use crate::lib::vector::vector;

pub unsafe fn is_ascii(c: u16) -> bool { (c as i32 & !0x7F) == 0 }

pub const REPLACEMENT_CHARACTER: u16 = 0xFFFD;

#[inline]
pub unsafe fn inline_utf8_sequence_length_non_ascii(b0: i8) -> i32 {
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
pub unsafe fn inline_utf8_sequence_length(b0: i8) -> i32 {
    if is_ascii(b0 as u16) { 1 } else { inline_utf8_sequence_length_non_ascii(b0) }
}

/// Once the bits are split out into bytes of UTF-8, this is a mask OR-ed
/// into the first byte, depending on how many bytes follow.  There are
/// as many entries in this table as there are UTF-8 sequence types.
/// (I.e., one byte sequence, two byte... etc.). Remember that sequences
/// for *legal* UTF-8 will be 4 or fewer bytes total.
pub static FIRST_BYTE_MARK: rt::Const<[u8; 7]> = rt::Const::new([0, 0, 0xC0, 0xE0, 0xF0, 0xF8, 0xFC]);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConversionResult {
    /// conversion successful
    ConversionOK,
    /// partial character in source, but hit end
    SourceExhausted,
    /// insuff. room in target for conversion
    TargetExhausted,
    /// source sequence is illegal/malformed
    SourceIllegal,
}

pub unsafe fn convert_utf16_to_utf8(
    source_start: *mut *const u16,
    source_end: *const u16,
    target_start: *mut *mut i8,
    target_end: *mut i8,
    strict: bool,
) -> ConversionResult {
    let mut result = ConversionResult::ConversionOK;
    let mut source = *source_start;
    let mut target = *target_start;
    while source < source_end {
        let byte_mask: u32 = 0xBF;
        let byte_mark: u32 = 0x80;
        let old_source = source; // In case we have to back up because of target overflow.
        let mut ch = *source as u32;
        source = source.add(1);
        // If we have a surrogate pair, convert to UChar32 first.
        if ch >= 0xD800 && ch <= 0xDBFF {
            // If the 16 bits following the high surrogate are in the source buffer...
            if source < source_end {
                let ch2 = *source as u32;
                // If it's a low surrogate, convert to UChar32.
                if ch2 >= 0xDC00 && ch2 <= 0xDFFF {
                    ch = (ch.wrapping_sub(0xD800) << 10).wrapping_add(ch2 - 0xDC00).wrapping_add(0x0010000);
                    source = source.add(1);
                } else if strict {
                    // it's an unpaired high surrogate
                    source = source.sub(1); // return to the illegal value itself
                    result = ConversionResult::SourceIllegal;
                    break;
                }
            } else {
                // We don't have the 16 bits following the high surrogate.
                source = source.sub(1); // return to the high surrogate
                result = ConversionResult::SourceExhausted;
                break;
            }
        } else if strict {
            // UTF-16 surrogate values are illegal in UTF-32
            if ch >= 0xDC00 && ch <= 0xDFFF {
                source = source.sub(1); // return to the illegal value itself
                result = ConversionResult::SourceIllegal;
                break;
            }
        }
        // Figure out how many bytes the result will require
        let bytes_to_write: u32;
        if ch < 0x80 {
            bytes_to_write = 1;
        } else if ch < 0x800 {
            bytes_to_write = 2;
        } else if ch < 0x10000 {
            bytes_to_write = 3;
        } else if ch < 0x110000 {
            bytes_to_write = 4;
        } else {
            bytes_to_write = 3;
            ch = REPLACEMENT_CHARACTER as u32;
        }
        target = target.offset(bytes_to_write as isize);
        if target > target_end {
            source = old_source; // Back up source pointer!
            target = target.offset((bytes_to_write as isize).wrapping_neg());
            result = ConversionResult::TargetExhausted;
            break;
        }
        match bytes_to_write {
            4 | 3 | 2 | 1 => {
                'case: {
                    'case2: {
                        'case3: {
                            match bytes_to_write {
                                4 => {}
                                3 => break 'case3,
                                2 => break 'case2,
                                _ => break 'case,
                            }
                            target = target.sub(1);
                            *target = ((ch | byte_mark) & byte_mask) as i8;
                            ch >>= 6;
                        }
                        target = target.sub(1);
                        *target = ((ch | byte_mark) & byte_mask) as i8;
                        ch >>= 6;
                    }
                    target = target.sub(1);
                    *target = ((ch | byte_mark) & byte_mask) as i8;
                    ch >>= 6;
                }
                target = target.sub(1);
                *target = (ch | *(FIRST_BYTE_MARK.p() as *const u8).offset(bytes_to_write as isize) as u32) as i8;
            }
            _ => {}
        }
        target = target.offset(bytes_to_write as isize);
    }
    *source_start = source;
    *target_start = target;
    result
}

// Is this code point a BMP code point (U+0000..U+ffff)?
// @param c 32-bit code point
// @return TRUE or FALSE
// @stable ICU 2.8

// Is this code point a supplementary code point (U+010000..U+10FFFF)?
// @param c 32-bit code point
// @return TRUE or FALSE
// @stable ICU 2.8

// Is this code point a surrogate (U+d800..U+dfff)?
// @param c 32-bit code point
// @return TRUE or FALSE
// @stable ICU 2.4

// Get the lead surrogate (0xD800..0xDBFF) for a
// supplementary code point (0x010000..0x10FFFF).
// @param supplementary 32-bit code point (U+010000..U+10FFFF)
// @return lead surrogate (U+D800..U+DBFF) for supplementary
// @stable ICU 2.4

// Get the trail surrogate (0xDC00..0xDFFF) for a
// supplementary code point (0x010000..0x10FFFF).
// @param supplementary 32-bit code point (U+010000..U+10FFFF)
// @return trail surrogate (U+DC00..U+DFFF) for supplementary
// @stable ICU 2.4

/// This must be called with the length pre-determined by the first byte.
/// If presented with a length > 4, this returns false.  The Unicode
/// definition of UTF-8 goes up to 4-byte sequences.
pub unsafe fn is_legal_utf8(source: *const u8, length: i32) -> bool {
    let mut a: u8 = 0;
    let mut srcptr = source.offset(length as isize);
    match length {
        // Everything else falls through when "true"...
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

/// Magic values subtracted from a buffer value during UTF8 conversion.
/// This table contains as many values as there might be trailing bytes
/// in a UTF-8 sequence.
pub static OFFSETS_FROM_UTF8: rt::Const<[u32; 6]> =
    rt::Const::new([0, 0x00003080, 0x000E2080, 0x03C82080, 0xFA082080, 0x82082080]);

#[inline]
pub unsafe fn read_utf8_sequence(sequence: *mut *const i8, length: usize) -> u32 {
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
                                    let v = *sequence;
                                    *sequence = v.add(1);
                                    v
                                } as u8 as u32);
                                character <<= 6;
                            }
                            character = character.wrapping_add(*{
                                let v = *sequence;
                                *sequence = v.add(1);
                                v
                            } as u8 as u32);
                            character <<= 6;
                        }
                        character = character.wrapping_add(*{
                            let v = *sequence;
                            *sequence = v.add(1);
                            v
                        } as u8 as u32);
                        character <<= 6;
                    }
                    character = character.wrapping_add(*{
                        let v = *sequence;
                        *sequence = v.add(1);
                        v
                    } as u8 as u32);
                    character <<= 6;
                }
                character = character.wrapping_add(*{
                    let v = *sequence;
                    *sequence = v.add(1);
                    v
                } as u8 as u32);
                character <<= 6;
            }
            character = character.wrapping_add(*{
                let v = *sequence;
                *sequence = v.add(1);
                v
            } as u8 as u32);
        }
        _ => {}
    }
    character.wrapping_sub(*(OFFSETS_FROM_UTF8.p() as *const u32).add(length.wrapping_sub(1)))
}

pub unsafe fn convert_utf8_to_utf16(
    source_start: *mut *const i8,
    source_end: *const i8,
    target_start: *mut *mut u16,
    target_end: *mut u16,
    source_all_ascii: *mut bool,
    strict: bool,
) -> ConversionResult {
    let mut result = ConversionResult::ConversionOK;
    let mut source = *source_start;
    let mut target = *target_start;
    let mut or_all_data: u16 = 0;
    while source < source_end {
        let utf8_sequence_length = inline_utf8_sequence_length(*source);
        if rt::ptr_diff(source_end, source) < utf8_sequence_length as isize {
            result = ConversionResult::SourceExhausted;
            break;
        }
        // Do this check whether lenient or strict
        if !is_legal_utf8(source as *const u8, utf8_sequence_length) {
            result = ConversionResult::SourceIllegal;
            break;
        }
        let character = read_utf8_sequence(&raw mut source, utf8_sequence_length as usize);
        if target >= target_end {
            source = source.offset((utf8_sequence_length as isize).wrapping_neg()); // Back up source pointer!
            result = ConversionResult::TargetExhausted;
            break;
        }
        if character <= 0xFFFF {
            // UTF-16 surrogate values are illegal in UTF-32
            if (character & 0xFFFFF800) == 0xD800 {
                if strict {
                    source = source.offset((utf8_sequence_length as isize).wrapping_neg()); // return to the illegal value itself
                    result = ConversionResult::SourceIllegal;
                    break;
                }
                let v = target;
                target = v.add(1);
                *v = REPLACEMENT_CHARACTER;
                or_all_data |= REPLACEMENT_CHARACTER;
            } else {
                let v = target;
                target = v.add(1);
                *v = character as u16; // normal case
                or_all_data |= character as u16;
            }
        } else if character.wrapping_sub(0x010000) <= 0xFFFFF {
            // target is a character in range 0xFFFF - 0x10FFFF
            if target.add(1) >= target_end {
                source = source.offset((utf8_sequence_length as isize).wrapping_neg()); // Back up source pointer!
                result = ConversionResult::TargetExhausted;
                break;
            }
            let v = target;
            target = v.add(1);
            *v = ((character >> 10) + 0xD7C0) as u16;
            let v_2 = target;
            target = v_2.add(1);
            *v_2 = ((character & 0x3FF) | 0xDC00) as u16;
            or_all_data = 0xFFFF;
        } else if strict {
            source = source.offset((utf8_sequence_length as isize).wrapping_neg()); // return to the start
            result = ConversionResult::SourceIllegal;
            // Bail out; shouldn't continue
            break;
        } else {
            let v = target;
            target = v.add(1);
            *v = REPLACEMENT_CHARACTER;
            or_all_data |= REPLACEMENT_CHARACTER;
        }
    }
    *source_start = source;
    *target_start = target;
    if !source_all_ascii.is_null() {
        *source_all_ascii = (or_all_data as i32 & !0x7F) == 0;
    }
    result
}

/// Helper to write a three-byte UTF-8 code point to the buffer, caller must
/// check room is available.
#[inline]
pub unsafe fn put_utf8_triple(buffer: *mut *mut i8, ch: u16) {
    let v = *buffer;
    *buffer = v.add(1);
    *v = (((ch as i32 >> 12) & 0x0F) | 0xE0) as i8;
    let v_2 = *buffer;
    *buffer = v_2.add(1);
    *v_2 = (((ch as i32 >> 6) & 0x3F) | 0x80) as i8;
    let v_3 = *buffer;
    *buffer = v_3.add(1);
    *v_3 = ((ch & 0x3F) | 0x80) as i8;
}

pub unsafe fn utf16_to_utf8(ret: *mut string, string_start: *const u16, length: usize) {
    if string_start.is_null() || length == 0 {
        *ret = string::new();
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
        *ret = string::new();
        return;
    }
    *ret = string::with_n(length * 3, 0, rt::zeroed!(allocator<i8>));
    let _output = rt::guard(ret);
    let mut characters = string_start;
    let characters_end = characters.add(length);
    let mut buffer = string::begin_mut(ret).deref();
    // Dereferencing output.end() is not allowed in some STL libraries, like
    // Microsoft STL. Compute the end pointer without dereferencing.
    let buffer_end = buffer.add(string::size(ret));
    while characters < characters_end {
        // Use strict conversion to detect unpaired surrogates.
        let result = convert_utf16_to_utf8(
            &raw mut characters,
            characters_end,
            &raw mut buffer,
            buffer_end,
            /* strict= */ true,
        );
        rt::dcheck!(!matches!(result, ConversionResult::TargetExhausted));
        // Conversion fails when there is an unpaired surrogate.  Put
        // replacement character (U+FFFD) instead of the unpaired
        // surrogate.
        if !matches!(result, ConversionResult::ConversionOK) {
            rt::dcheck!(0xD800 <= *characters);
            rt::dcheck!(*characters <= 0xDFFF);
            // There should be room left, since one UChar hasn't been
            // converted.
            rt::dcheck!(buffer.add(3) <= buffer_end);
            put_utf8_triple(&raw mut buffer, REPLACEMENT_CHARACTER);
            characters = characters.add(1);
        }
    }
    string::resize(ret, rt::ptr_diff(buffer, string::data_mut_i8(ret)) as usize);
    core::mem::forget(_output);
}

// Conversion routines between UT8 and UTF16, used by string-16.{h,cc}. You may
// want to use string-16.h directly rather than these.

pub unsafe fn utf8_to_utf16(ret: *mut u16string, string_start: *const i8, length: usize) {
    if string_start.is_null() || length == 0 {
        *ret = u16string::new();
        return;
    }
    rt::scoped!(vector<u16, allocator<u16>>, buffer = vector::<u16, allocator<u16>>::with_n(length));
    let buffer_start = vector::data_mut(&raw mut buffer);
    let mut buffer_current = buffer_start;
    let mut string_current = string_start;
    if !matches!(
        convert_utf8_to_utf16(
            &raw mut string_current,
            string_start.add(length),
            &raw mut buffer_current,
            buffer_current.add(vector::size(&raw const buffer)),
            ptr::null_mut(),
            true
        ),
        ConversionResult::ConversionOK
    ) {
        *ret = u16string::new();
        return;
    }
    let utf16_length = rt::ptr_diff(buffer_current, buffer_start) as usize;
    *ret = u16string::with_first::<_, __char_traits_base<u16, u16>>(
        buffer_start,
        buffer_start.add(utf16_length),
        rt::zeroed!(allocator<u16>),
    );
}
