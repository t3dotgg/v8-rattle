// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/string-search.h

use crate::lib::string::memchr_void_ptr_i32_usize_a01e3;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{Vector_const_u16, Vector_const_u8};
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::string::String_;

// Class holding constants and methods that apply to all string search variants,
// independently of subject and pattern char size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSearchBase {
    pub _empty: u8,
}

impl StringSearchBase {
    // Cap on the maximal shift in the Boyer-Moore implementation. By setting a
    // limit, we can fix the size of tables. For a needle longer than this limit,
    // search will not be optimal, since we only build tables for a suffix
    // of the string, but it is a safe approximation.
    pub const kBMMaxShift: i32 = Isolate::kBMMaxShift;

    // Reduce alphabet to this size.
    // One of the tables used by Boyer-Moore and Boyer-Moore-Horspool has size
    // proportional to the input alphabet. We reduce the alphabet size by
    // equating input characters modulo a smaller alphabet size. This gives
    // a potentially less efficient searching, but is a safe approximation.
    // For needles using only characters in the same Unicode 256-code point page,
    // there is no search speed degradation.
    pub const kLatin1AlphabetSize: i32 = 256;

    pub const kUC16AlphabetSize: i32 = Isolate::kUC16AlphabetSize;

    // Bad-char shift table stored in the state. It's length is the alphabet size.
    // For patterns below this length, the skip length of Boyer-Moore is too short
    // to compensate for the algorithmic overhead compared to simple brute force.
    pub const kBMMinPatternLength: i32 = 7;

    #[inline]
    pub unsafe fn IsOneByteString(string: Vector_const_u8) -> bool { true }

    #[inline]
    pub unsafe fn IsOneByteString_Vector_const_u16(string: Vector_const_u16) -> bool {
        String_::IsOneByte(string.begin(), string.length() as u32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSearch_u8_u8 {
    pub isolate_: *mut Isolate,
    // The pattern to search for.
    pub pattern_: Vector_const_u8,
    // Pointer to implementation of the search.
    pub strategy_: Option<unsafe fn(*mut StringSearch_u8_u8, Vector_const_u8, i32) -> i32>,
    // Cache value of max(0, pattern_length() - kBMMaxShift)
    pub start_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSearch_u8_u16 {
    pub isolate_: *mut Isolate,
    // The pattern to search for.
    pub pattern_: Vector_const_u8,
    // Pointer to implementation of the search.
    pub strategy_: Option<unsafe fn(*mut StringSearch_u8_u16, Vector_const_u16, i32) -> i32>,
    // Cache value of max(0, pattern_length() - kBMMaxShift)
    pub start_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSearch_u16_u8 {
    pub isolate_: *mut Isolate,
    // The pattern to search for.
    pub pattern_: Vector_const_u16,
    // Pointer to implementation of the search.
    pub strategy_: Option<unsafe fn(*mut StringSearch_u16_u8, Vector_const_u8, i32) -> i32>,
    // Cache value of max(0, pattern_length() - kBMMaxShift)
    pub start_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSearch_u16_u16 {
    pub isolate_: *mut Isolate,
    // The pattern to search for.
    pub pattern_: Vector_const_u16,
    // Pointer to implementation of the search.
    pub strategy_: Option<unsafe fn(*mut StringSearch_u16_u16, Vector_const_u16, i32) -> i32>,
    // Cache value of max(0, pattern_length() - kBMMaxShift)
    pub start_: i32,
}

impl StringSearch_u8_u8 {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, pattern: Vector_const_u8) -> Self {
        let mut this = Self {
            isolate_: isolate,
            pattern_: pattern,
            strategy_: None,
            start_: pattern.length().wrapping_sub(StringSearchBase::kBMMaxShift).max(0),
        };
        if size_of::<u8>() > size_of::<u8>() {
            if !StringSearchBase::IsOneByteString(this.pattern_) {
                this.strategy_ = Some(Self::FailSearch);
                return this;
            }
        }
        let pattern_length: i32 = this.pattern_.length();
        if pattern_length < StringSearchBase::kBMMinPatternLength {
            if pattern_length == 1 {
                this.strategy_ = Some(Self::SingleCharSearch);
                return this;
            }
            this.strategy_ = Some(Self::LinearSearch);
            return this;
        }
        this.strategy_ = Some(Self::InitialSearch);
        this
    }
}

impl StringSearch_u8_u16 {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, pattern: Vector_const_u8) -> Self {
        let mut this = Self {
            isolate_: isolate,
            pattern_: pattern,
            strategy_: None,
            start_: pattern.length().wrapping_sub(StringSearchBase::kBMMaxShift).max(0),
        };
        if size_of::<u8>() > size_of::<u16>() {
            if !StringSearchBase::IsOneByteString(this.pattern_) {
                this.strategy_ = Some(Self::FailSearch);
                return this;
            }
        }
        let pattern_length: i32 = this.pattern_.length();
        if pattern_length < StringSearchBase::kBMMinPatternLength {
            if pattern_length == 1 {
                this.strategy_ = Some(Self::SingleCharSearch);
                return this;
            }
            this.strategy_ = Some(Self::LinearSearch);
            return this;
        }
        this.strategy_ = Some(Self::InitialSearch);
        this
    }
}

impl StringSearch_u16_u8 {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, pattern: Vector_const_u16) -> Self {
        let mut this = Self {
            isolate_: isolate,
            pattern_: pattern,
            strategy_: None,
            start_: pattern.length().wrapping_sub(StringSearchBase::kBMMaxShift).max(0),
        };
        if size_of::<u16>() > size_of::<u8>() {
            if !StringSearchBase::IsOneByteString_Vector_const_u16(this.pattern_) {
                this.strategy_ = Some(Self::FailSearch);
                return this;
            }
        }
        let pattern_length: i32 = this.pattern_.length();
        if pattern_length < StringSearchBase::kBMMinPatternLength {
            if pattern_length == 1 {
                this.strategy_ = Some(Self::SingleCharSearch);
                return this;
            }
            this.strategy_ = Some(Self::LinearSearch);
            return this;
        }
        this.strategy_ = Some(Self::InitialSearch);
        this
    }
}

impl StringSearch_u16_u16 {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, pattern: Vector_const_u16) -> Self {
        let mut this = Self {
            isolate_: isolate,
            pattern_: pattern,
            strategy_: None,
            start_: pattern.length().wrapping_sub(StringSearchBase::kBMMaxShift).max(0),
        };
        if size_of::<u16>() > size_of::<u16>() {
            if !StringSearchBase::IsOneByteString_Vector_const_u16(this.pattern_) {
                this.strategy_ = Some(Self::FailSearch);
                return this;
            }
        }
        let pattern_length: i32 = this.pattern_.length();
        if pattern_length < StringSearchBase::kBMMinPatternLength {
            if pattern_length == 1 {
                this.strategy_ = Some(Self::SingleCharSearch);
                return this;
            }
            this.strategy_ = Some(Self::LinearSearch);
            return this;
        }
        this.strategy_ = Some(Self::InitialSearch);
        this
    }
}

impl StringSearch_u8_u8 {
    #[inline]
    pub unsafe fn Search(this: *mut Self, subject: Vector_const_u8, index: i32) -> i32 {
        rt::known((*this).strategy_)(this, subject, index)
    }
}

impl StringSearch_u8_u16 {
    #[inline]
    pub unsafe fn Search(this: *mut Self, subject: Vector_const_u16, index: i32) -> i32 {
        rt::known((*this).strategy_)(this, subject, index)
    }
}

impl StringSearch_u16_u8 {
    #[inline]
    pub unsafe fn Search(this: *mut Self, subject: Vector_const_u8, index: i32) -> i32 {
        rt::known((*this).strategy_)(this, subject, index)
    }
}

impl StringSearch_u16_u16 {
    #[inline]
    pub unsafe fn Search(this: *mut Self, subject: Vector_const_u16, index: i32) -> i32 {
        rt::known((*this).strategy_)(this, subject, index)
    }
}

impl StringSearch_u8_u8 {
    #[inline]
    pub unsafe fn AlphabetSize() -> i32 {
        if size_of::<u8>() == 1 {
            // Latin1 needle.
            StringSearchBase::kLatin1AlphabetSize
        } else {
            // UC16 needle.
            StringSearchBase::kUC16AlphabetSize
        }
    }
}

impl StringSearch_u8_u16 {
    #[inline]
    pub unsafe fn AlphabetSize() -> i32 {
        if size_of::<u8>() == 1 {
            // Latin1 needle.
            StringSearchBase::kLatin1AlphabetSize
        } else {
            // UC16 needle.
            StringSearchBase::kUC16AlphabetSize
        }
    }
}

impl StringSearch_u16_u8 {
    #[inline]
    pub unsafe fn AlphabetSize() -> i32 {
        if size_of::<u16>() == 1 {
            // Latin1 needle.
            StringSearchBase::kLatin1AlphabetSize
        } else {
            // UC16 needle.
            StringSearchBase::kUC16AlphabetSize
        }
    }
}

impl StringSearch_u16_u16 {
    #[inline]
    pub unsafe fn AlphabetSize() -> i32 {
        if size_of::<u16>() == 1 {
            // Latin1 needle.
            StringSearchBase::kLatin1AlphabetSize
        } else {
            // UC16 needle.
            StringSearchBase::kUC16AlphabetSize
        }
    }
}

impl StringSearch_u8_u8 {
    #[inline]
    pub unsafe fn FailSearch(p1: *mut Self, p2: Vector_const_u8, p3: i32) -> i32 { -1 }
}

impl StringSearch_u8_u16 {
    #[inline]
    pub unsafe fn FailSearch(p1: *mut Self, p2: Vector_const_u16, p3: i32) -> i32 { -1 }
}

impl StringSearch_u16_u8 {
    #[inline]
    pub unsafe fn FailSearch(p1: *mut Self, p2: Vector_const_u8, p3: i32) -> i32 { -1 }
}

impl StringSearch_u16_u16 {
    #[inline]
    pub unsafe fn FailSearch(p1: *mut Self, p2: Vector_const_u16, p3: i32) -> i32 { -1 }
}

impl StringSearch_u8_u8 {
    #[inline]
    pub unsafe fn exceedsOneByte(c: u8) -> bool { false }
}

impl StringSearch_u8_u16 {
    #[inline]
    pub unsafe fn exceedsOneByte(c: u8) -> bool { false }
}

impl StringSearch_u16_u8 {
    #[inline]
    pub unsafe fn exceedsOneByte(c: u8) -> bool { false }
}

impl StringSearch_u8_u16 {
    #[inline]
    pub unsafe fn exceedsOneByte_u16(c: u16) -> bool { c as u32 > String_::kMaxOneByteCharCodeU }
}

impl StringSearch_u16_u8 {
    #[inline]
    pub unsafe fn exceedsOneByte_u16(c: u16) -> bool { c as u32 > String_::kMaxOneByteCharCodeU }
}

impl StringSearch_u16_u16 {
    #[inline]
    pub unsafe fn exceedsOneByte(c: u16) -> bool { c as u32 > String_::kMaxOneByteCharCodeU }
}

impl StringSearch_u8_u8 {
    #[inline]
    pub unsafe fn CharOccurrence(bad_char_occurrence: *mut i32, char_code: u8) -> i32 {
        if size_of::<u8>() == 1 {
            return *bad_char_occurrence.offset(char_code as isize);
        }
        if size_of::<u8>() == 1 {
            if Self::exceedsOneByte(char_code) {
                return -1;
            }
            return *bad_char_occurrence.offset(char_code as isize);
        }
        // Both pattern and subject are UC16. Reduce character to equivalence
        // class.
        let equiv_class: i32 = char_code as i32 % StringSearchBase::kUC16AlphabetSize;
        *bad_char_occurrence.offset(equiv_class as isize)
    }
}

impl StringSearch_u8_u16 {
    #[inline]
    pub unsafe fn CharOccurrence(bad_char_occurrence: *mut i32, char_code: u16) -> i32 {
        if size_of::<u16>() == 1 {
            return *bad_char_occurrence.offset(char_code as isize);
        }
        if size_of::<u8>() == 1 {
            if Self::exceedsOneByte_u16(char_code) {
                return -1;
            }
            return *bad_char_occurrence.offset(char_code as isize);
        }
        // Both pattern and subject are UC16. Reduce character to equivalence
        // class.
        let equiv_class: i32 = char_code as i32 % StringSearchBase::kUC16AlphabetSize;
        *bad_char_occurrence.offset(equiv_class as isize)
    }
}

impl StringSearch_u16_u8 {
    #[inline]
    pub unsafe fn CharOccurrence(bad_char_occurrence: *mut i32, char_code: u8) -> i32 {
        if size_of::<u8>() == 1 {
            return *bad_char_occurrence.offset(char_code as isize);
        }
        if size_of::<u16>() == 1 {
            if Self::exceedsOneByte(char_code) {
                return -1;
            }
            return *bad_char_occurrence.offset(char_code as isize);
        }
        // Both pattern and subject are UC16. Reduce character to equivalence
        // class.
        let equiv_class: i32 = char_code as i32 % StringSearchBase::kUC16AlphabetSize;
        *bad_char_occurrence.offset(equiv_class as isize)
    }
}

impl StringSearch_u16_u16 {
    #[inline]
    pub unsafe fn CharOccurrence(bad_char_occurrence: *mut i32, char_code: u16) -> i32 {
        if size_of::<u16>() == 1 {
            return *bad_char_occurrence.offset(char_code as isize);
        }
        if size_of::<u16>() == 1 {
            if Self::exceedsOneByte(char_code) {
                return -1;
            }
            return *bad_char_occurrence.offset(char_code as isize);
        }
        // Both pattern and subject are UC16. Reduce character to equivalence
        // class.
        let equiv_class: i32 = char_code as i32 % StringSearchBase::kUC16AlphabetSize;
        *bad_char_occurrence.offset(equiv_class as isize)
    }
}

impl StringSearch_u8_u8 {
    // Store for the BoyerMoore(Horspool) bad char shift table.
    // Return a table covering the last kBMMaxShift+1 positions of
    // pattern.
    #[inline]
    pub unsafe fn bad_char_table(this: *mut Self) -> *mut i32 { Isolate::bad_char_shift_table((*this).isolate_) }
}

impl StringSearch_u8_u16 {
    #[inline]
    pub unsafe fn bad_char_table(this: *mut Self) -> *mut i32 { Isolate::bad_char_shift_table((*this).isolate_) }
}

impl StringSearch_u16_u8 {
    #[inline]
    pub unsafe fn bad_char_table(this: *mut Self) -> *mut i32 { Isolate::bad_char_shift_table((*this).isolate_) }
}

impl StringSearch_u16_u16 {
    #[inline]
    pub unsafe fn bad_char_table(this: *mut Self) -> *mut i32 { Isolate::bad_char_shift_table((*this).isolate_) }
}

impl StringSearch_u8_u8 {
    // Store for the BoyerMoore good suffix shift table.
    #[inline]
    pub unsafe fn good_suffix_shift_table(this: *mut Self) -> *mut i32 {
        // Return biased pointer that maps the range  [start_..pattern_.length()
        // to the kGoodSuffixShiftTable array.
        Isolate::good_suffix_shift_table((*this).isolate_).offset(((*this).start_ as isize).wrapping_neg())
    }
}

impl StringSearch_u8_u16 {
    #[inline]
    pub unsafe fn good_suffix_shift_table(this: *mut Self) -> *mut i32 {
        // Return biased pointer that maps the range  [start_..pattern_.length()
        // to the kGoodSuffixShiftTable array.
        Isolate::good_suffix_shift_table((*this).isolate_).offset(((*this).start_ as isize).wrapping_neg())
    }
}

impl StringSearch_u16_u8 {
    #[inline]
    pub unsafe fn good_suffix_shift_table(this: *mut Self) -> *mut i32 {
        // Return biased pointer that maps the range  [start_..pattern_.length()
        // to the kGoodSuffixShiftTable array.
        Isolate::good_suffix_shift_table((*this).isolate_).offset(((*this).start_ as isize).wrapping_neg())
    }
}

impl StringSearch_u16_u16 {
    #[inline]
    pub unsafe fn good_suffix_shift_table(this: *mut Self) -> *mut i32 {
        // Return biased pointer that maps the range  [start_..pattern_.length()
        // to the kGoodSuffixShiftTable array.
        Isolate::good_suffix_shift_table((*this).isolate_).offset(((*this).start_ as isize).wrapping_neg())
    }
}

impl StringSearch_u8_u8 {
    // Table used temporarily while building the BoyerMoore good suffix
    // shift table.
    #[inline]
    pub unsafe fn suffix_table(this: *mut Self) -> *mut i32 {
        // Return biased pointer that maps the range  [start_..pattern_.length()
        // to the kSuffixTable array.
        Isolate::suffix_table((*this).isolate_).offset(((*this).start_ as isize).wrapping_neg())
    }
}

impl StringSearch_u8_u16 {
    #[inline]
    pub unsafe fn suffix_table(this: *mut Self) -> *mut i32 {
        // Return biased pointer that maps the range  [start_..pattern_.length()
        // to the kSuffixTable array.
        Isolate::suffix_table((*this).isolate_).offset(((*this).start_ as isize).wrapping_neg())
    }
}

impl StringSearch_u16_u8 {
    #[inline]
    pub unsafe fn suffix_table(this: *mut Self) -> *mut i32 {
        // Return biased pointer that maps the range  [start_..pattern_.length()
        // to the kSuffixTable array.
        Isolate::suffix_table((*this).isolate_).offset(((*this).start_ as isize).wrapping_neg())
    }
}

impl StringSearch_u16_u16 {
    #[inline]
    pub unsafe fn suffix_table(this: *mut Self) -> *mut i32 {
        // Return biased pointer that maps the range  [start_..pattern_.length()
        // to the kSuffixTable array.
        Isolate::suffix_table((*this).isolate_).offset(((*this).start_ as isize).wrapping_neg())
    }
}

#[inline]
pub unsafe fn AlignDown_const_u8_ptr_usize(value: *const u8, alignment: usize) -> *const u8 {
    (value as usize & !alignment.wrapping_sub(1)) as *const u8
}

#[inline]
pub unsafe fn AlignDown_const_u16_ptr_usize(value: *const u16, alignment: usize) -> *const u16 {
    (value as usize & !alignment.wrapping_sub(1)) as *const u16
}

#[inline]
pub unsafe fn GetHighestValueByte_u16(character: u16) -> u8 {
    ((character & 0xFF) as u8).max((character as i32 >> 8) as u8)
}

#[inline]
pub unsafe fn GetHighestValueByte(character: u8) -> u8 { character }

#[inline]
pub unsafe fn FindFirstCharacter_u8_u8(pattern: Vector_const_u8, subject: Vector_const_u8, index: i32) -> i32 {
    let pattern_first_char = *pattern.op_index(0);
    let max_n: i32 = subject.length().wrapping_sub(pattern.length()).wrapping_add(1);
    if size_of::<u8>() == 2 && pattern_first_char == 0 {
        // Special-case looking for the 0 char in other than one-byte strings.
        // memchr mostly fails in this case due to every other byte being 0 in text
        // that is mostly ascii characters.
        for i in index..max_n {
            if *subject.op_index(i as usize) == 0 {
                return i;
            }
        }
        return -1;
    }
    let search_byte = GetHighestValueByte(pattern_first_char);
    let search_char = pattern_first_char;
    let mut pos = index;
    loop {
        let mut char_pos = memchr_void_ptr_i32_usize_a01e3(
            subject.begin().offset(pos as isize) as *const rt::c_void,
            search_byte as i32,
            (max_n.wrapping_sub(pos) as usize).wrapping_mul(size_of::<u8>()),
        ) as *const u8;
        if char_pos.is_null() {
            return -1;
        }
        char_pos = AlignDown_const_u8_ptr_usize(char_pos, size_of::<u8>());
        pos = rt::ptr_diff(char_pos, subject.begin()) as i32;
        if *subject.op_index(pos as usize) == search_char {
            return pos;
        }
        pos = pos.wrapping_add(1);
        if pos >= max_n {
            break;
        }
    }
    -1
}

#[inline]
pub unsafe fn FindFirstCharacter_u8_u16(pattern: Vector_const_u8, subject: Vector_const_u16, index: i32) -> i32 {
    let pattern_first_char = *pattern.op_index(0);
    let max_n: i32 = subject.length().wrapping_sub(pattern.length()).wrapping_add(1);
    if size_of::<u16>() == 2 && pattern_first_char == 0 {
        // Special-case looking for the 0 char in other than one-byte strings.
        // memchr mostly fails in this case due to every other byte being 0 in text
        // that is mostly ascii characters.
        for i in index..max_n {
            if *subject.op_index(i as usize) == 0 {
                return i;
            }
        }
        return -1;
    }
    let search_byte = GetHighestValueByte(pattern_first_char);
    let search_char = pattern_first_char as u16;
    let mut pos = index;
    loop {
        let mut char_pos = memchr_void_ptr_i32_usize_a01e3(
            subject.begin().offset(pos as isize) as *const rt::c_void,
            search_byte as i32,
            (max_n.wrapping_sub(pos) as usize).wrapping_mul(size_of::<u16>()),
        ) as *const u16;
        if char_pos.is_null() {
            return -1;
        }
        char_pos = AlignDown_const_u16_ptr_usize(char_pos, size_of::<u16>());
        pos = rt::ptr_diff(char_pos, subject.begin()) as i32;
        if *subject.op_index(pos as usize) == search_char {
            return pos;
        }
        pos = pos.wrapping_add(1);
        if pos >= max_n {
            break;
        }
    }
    -1
}

#[inline]
pub unsafe fn FindFirstCharacter_u16_u8(pattern: Vector_const_u16, subject: Vector_const_u8, index: i32) -> i32 {
    let pattern_first_char = *pattern.op_index(0);
    let max_n: i32 = subject.length().wrapping_sub(pattern.length()).wrapping_add(1);
    if size_of::<u8>() == 2 && pattern_first_char == 0 {
        // Special-case looking for the 0 char in other than one-byte strings.
        // memchr mostly fails in this case due to every other byte being 0 in text
        // that is mostly ascii characters.
        for i in index..max_n {
            if *subject.op_index(i as usize) == 0 {
                return i;
            }
        }
        return -1;
    }
    let search_byte = GetHighestValueByte_u16(pattern_first_char);
    let search_char = pattern_first_char as u8;
    let mut pos = index;
    loop {
        let mut char_pos = memchr_void_ptr_i32_usize_a01e3(
            subject.begin().offset(pos as isize) as *const rt::c_void,
            search_byte as i32,
            (max_n.wrapping_sub(pos) as usize).wrapping_mul(size_of::<u8>()),
        ) as *const u8;
        if char_pos.is_null() {
            return -1;
        }
        char_pos = AlignDown_const_u8_ptr_usize(char_pos, size_of::<u8>());
        pos = rt::ptr_diff(char_pos, subject.begin()) as i32;
        if *subject.op_index(pos as usize) == search_char {
            return pos;
        }
        pos = pos.wrapping_add(1);
        if pos >= max_n {
            break;
        }
    }
    -1
}

#[inline]
pub unsafe fn FindFirstCharacter_u16_u16(pattern: Vector_const_u16, subject: Vector_const_u16, index: i32) -> i32 {
    let pattern_first_char = *pattern.op_index(0);
    let max_n: i32 = subject.length().wrapping_sub(pattern.length()).wrapping_add(1);
    if size_of::<u16>() == 2 && pattern_first_char == 0 {
        // Special-case looking for the 0 char in other than one-byte strings.
        // memchr mostly fails in this case due to every other byte being 0 in text
        // that is mostly ascii characters.
        for i in index..max_n {
            if *subject.op_index(i as usize) == 0 {
                return i;
            }
        }
        return -1;
    }
    let search_byte = GetHighestValueByte_u16(pattern_first_char);
    let search_char = pattern_first_char;
    let mut pos = index;
    loop {
        let mut char_pos = memchr_void_ptr_i32_usize_a01e3(
            subject.begin().offset(pos as isize) as *const rt::c_void,
            search_byte as i32,
            (max_n.wrapping_sub(pos) as usize).wrapping_mul(size_of::<u16>()),
        ) as *const u16;
        if char_pos.is_null() {
            return -1;
        }
        char_pos = AlignDown_const_u16_ptr_usize(char_pos, size_of::<u16>());
        pos = rt::ptr_diff(char_pos, subject.begin()) as i32;
        if *subject.op_index(pos as usize) == search_char {
            return pos;
        }
        pos = pos.wrapping_add(1);
        if pos >= max_n {
            break;
        }
    }
    -1
}

impl StringSearch_u8_u8 {
    pub unsafe fn SingleCharSearch(search: *mut Self, subject: Vector_const_u8, index: i32) -> i32 {
        let pattern_first_char = *(*search).pattern_.op_index(0);
        if size_of::<u8>() > size_of::<u8>() {
            if Self::exceedsOneByte(pattern_first_char) {
                return -1;
            }
        }
        FindFirstCharacter_u8_u8((*search).pattern_, subject, index)
    }
}

impl StringSearch_u8_u16 {
    pub unsafe fn SingleCharSearch(search: *mut Self, subject: Vector_const_u16, index: i32) -> i32 {
        let pattern_first_char = *(*search).pattern_.op_index(0);
        if size_of::<u8>() > size_of::<u16>() {
            if Self::exceedsOneByte(pattern_first_char) {
                return -1;
            }
        }
        FindFirstCharacter_u8_u16((*search).pattern_, subject, index)
    }
}

impl StringSearch_u16_u8 {
    pub unsafe fn SingleCharSearch(search: *mut Self, subject: Vector_const_u8, index: i32) -> i32 {
        let pattern_first_char = *(*search).pattern_.op_index(0);
        if size_of::<u16>() > size_of::<u8>() {
            if Self::exceedsOneByte_u16(pattern_first_char) {
                return -1;
            }
        }
        FindFirstCharacter_u16_u8((*search).pattern_, subject, index)
    }
}

impl StringSearch_u16_u16 {
    pub unsafe fn SingleCharSearch(search: *mut Self, subject: Vector_const_u16, index: i32) -> i32 {
        let pattern_first_char = *(*search).pattern_.op_index(0);
        if size_of::<u16>() > size_of::<u16>() {
            if Self::exceedsOneByte(pattern_first_char) {
                return -1;
            }
        }
        FindFirstCharacter_u16_u16((*search).pattern_, subject, index)
    }
}

#[inline]
pub unsafe fn CharCompare_u8_u8(pattern: *const u8, subject: *const u8, length: i32) -> bool {
    let mut pos: i32 = 0;
    loop {
        if *pattern.offset(pos as isize) != *subject.offset(pos as isize) {
            return false;
        }
        pos = pos.wrapping_add(1);
        if pos >= length {
            break;
        }
    }
    true
}

#[inline]
pub unsafe fn CharCompare_u8_u16(pattern: *const u8, subject: *const u16, length: i32) -> bool {
    let mut pos: i32 = 0;
    loop {
        if *pattern.offset(pos as isize) as i32 != *subject.offset(pos as isize) as i32 {
            return false;
        }
        pos = pos.wrapping_add(1);
        if pos >= length {
            break;
        }
    }
    true
}

#[inline]
pub unsafe fn CharCompare_u16_u8(pattern: *const u16, subject: *const u8, length: i32) -> bool {
    let mut pos: i32 = 0;
    loop {
        if *pattern.offset(pos as isize) as i32 != *subject.offset(pos as isize) as i32 {
            return false;
        }
        pos = pos.wrapping_add(1);
        if pos >= length {
            break;
        }
    }
    true
}

#[inline]
pub unsafe fn CharCompare_u16_u16(pattern: *const u16, subject: *const u16, length: i32) -> bool {
    let mut pos: i32 = 0;
    loop {
        if *pattern.offset(pos as isize) != *subject.offset(pos as isize) {
            return false;
        }
        pos = pos.wrapping_add(1);
        if pos >= length {
            break;
        }
    }
    true
}

impl StringSearch_u8_u8 {
    // Simple linear search for short patterns. Never bails out.
    pub unsafe fn LinearSearch(search: *mut Self, subject: Vector_const_u8, index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let pattern_length: i32 = pattern.length();
        let mut i = index;
        let n: i32 = subject.length().wrapping_sub(pattern_length);
        while i <= n {
            i = FindFirstCharacter_u8_u8(pattern, subject, i);
            if i == -1 {
                return -1;
            }
            i = i.wrapping_add(1);
            // Loop extracted to separate function to allow using return to do
            // a deeper break.
            if CharCompare_u8_u8(
                pattern.begin().add(1),
                subject.begin().offset(i as isize),
                pattern_length.wrapping_sub(1),
            ) {
                return i.wrapping_sub(1);
            }
        }
        -1
    }
}

impl StringSearch_u8_u16 {
    pub unsafe fn LinearSearch(search: *mut Self, subject: Vector_const_u16, index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let pattern_length: i32 = pattern.length();
        let mut i = index;
        let n: i32 = subject.length().wrapping_sub(pattern_length);
        while i <= n {
            i = FindFirstCharacter_u8_u16(pattern, subject, i);
            if i == -1 {
                return -1;
            }
            i = i.wrapping_add(1);
            // Loop extracted to separate function to allow using return to do
            // a deeper break.
            if CharCompare_u8_u16(
                pattern.begin().add(1),
                subject.begin().offset(i as isize),
                pattern_length.wrapping_sub(1),
            ) {
                return i.wrapping_sub(1);
            }
        }
        -1
    }
}

impl StringSearch_u16_u8 {
    pub unsafe fn LinearSearch(search: *mut Self, subject: Vector_const_u8, index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let pattern_length: i32 = pattern.length();
        let mut i = index;
        let n: i32 = subject.length().wrapping_sub(pattern_length);
        while i <= n {
            i = FindFirstCharacter_u16_u8(pattern, subject, i);
            if i == -1 {
                return -1;
            }
            i = i.wrapping_add(1);
            // Loop extracted to separate function to allow using return to do
            // a deeper break.
            if CharCompare_u16_u8(
                pattern.begin().add(1),
                subject.begin().offset(i as isize),
                pattern_length.wrapping_sub(1),
            ) {
                return i.wrapping_sub(1);
            }
        }
        -1
    }
}

impl StringSearch_u16_u16 {
    pub unsafe fn LinearSearch(search: *mut Self, subject: Vector_const_u16, index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let pattern_length: i32 = pattern.length();
        let mut i = index;
        let n: i32 = subject.length().wrapping_sub(pattern_length);
        while i <= n {
            i = FindFirstCharacter_u16_u16(pattern, subject, i);
            if i == -1 {
                return -1;
            }
            i = i.wrapping_add(1);
            // Loop extracted to separate function to allow using return to do
            // a deeper break.
            if CharCompare_u16_u16(
                pattern.begin().add(1),
                subject.begin().offset(i as isize),
                pattern_length.wrapping_sub(1),
            ) {
                return i.wrapping_sub(1);
            }
        }
        -1
    }
}

impl StringSearch_u8_u8 {
    pub unsafe fn BoyerMooreSearch(search: *mut Self, subject: Vector_const_u8, start_index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let subject_length: i32 = subject.length();
        let pattern_length: i32 = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(start_index, 0);
        rt::check!(_cmp, V8_Fatal, c"start_index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data: *const u8 = pattern.data();
        let subject_data: *const u8 = subject.data();
        // Only preprocess at most kBMMaxShift last characters of pattern.
        let start = (*search).start_;
        let bad_char_occurence = Self::bad_char_table(search);
        let good_suffix_shift = Self::good_suffix_shift_table(search);
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let mut index = start_index;
        // Continue search from i.
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j: i32 = pattern_length.wrapping_sub(1);
            let mut c: i32 = 0;
            while last_char as i32 != {
                c = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                c
            } {
                let mut shift: i32 = j.wrapping_sub(Self::CharOccurrence(bad_char_occurence, c as u8));
                index = index.wrapping_add(shift);
                if index > subject_length.wrapping_sub(pattern_length) {
                    return -1;
                }
            }
            while j >= 0
                && *pattern_data.offset(j as isize) as i32 == {
                    c = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                    c
                }
            {
                j = j.wrapping_sub(1);
            }
            if j < 0 {
                return index;
            } else if j < start {
                // we have matched more than our tables allow us to be smart about.
                // Fall back on BMH shift.
                index = index.wrapping_add(
                    pattern_length.wrapping_sub(1).wrapping_sub(Self::CharOccurrence(bad_char_occurence, last_char)),
                );
            } else {
                let gs_shift = *good_suffix_shift.offset(j.wrapping_add(1) as isize);
                let bc_occ = Self::CharOccurrence(bad_char_occurence, c as u8);
                let mut shift: i32 = j.wrapping_sub(bc_occ);
                if gs_shift > shift {
                    shift = gs_shift;
                }
                index = index.wrapping_add(shift);
            }
        }
        -1
    }
}

impl StringSearch_u8_u16 {
    pub unsafe fn BoyerMooreSearch(search: *mut Self, subject: Vector_const_u16, start_index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let subject_length: i32 = subject.length();
        let pattern_length: i32 = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(start_index, 0);
        rt::check!(_cmp, V8_Fatal, c"start_index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data: *const u8 = pattern.data();
        let subject_data: *const u16 = subject.data();
        // Only preprocess at most kBMMaxShift last characters of pattern.
        let start = (*search).start_;
        let bad_char_occurence = Self::bad_char_table(search);
        let good_suffix_shift = Self::good_suffix_shift_table(search);
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let mut index = start_index;
        // Continue search from i.
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j: i32 = pattern_length.wrapping_sub(1);
            let mut c: i32 = 0;
            while last_char as i32 != {
                c = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                c
            } {
                let mut shift: i32 = j.wrapping_sub(Self::CharOccurrence(bad_char_occurence, c as u16));
                index = index.wrapping_add(shift);
                if index > subject_length.wrapping_sub(pattern_length) {
                    return -1;
                }
            }
            while j >= 0
                && *pattern_data.offset(j as isize) as i32 == {
                    c = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                    c
                }
            {
                j = j.wrapping_sub(1);
            }
            if j < 0 {
                return index;
            } else if j < start {
                // we have matched more than our tables allow us to be smart about.
                // Fall back on BMH shift.
                index = index.wrapping_add(
                    pattern_length
                        .wrapping_sub(1)
                        .wrapping_sub(Self::CharOccurrence(bad_char_occurence, last_char as u16)),
                );
            } else {
                let gs_shift = *good_suffix_shift.offset(j.wrapping_add(1) as isize);
                let bc_occ = Self::CharOccurrence(bad_char_occurence, c as u16);
                let mut shift: i32 = j.wrapping_sub(bc_occ);
                if gs_shift > shift {
                    shift = gs_shift;
                }
                index = index.wrapping_add(shift);
            }
        }
        -1
    }
}

impl StringSearch_u16_u8 {
    pub unsafe fn BoyerMooreSearch(search: *mut Self, subject: Vector_const_u8, start_index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let subject_length: i32 = subject.length();
        let pattern_length: i32 = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(start_index, 0);
        rt::check!(_cmp, V8_Fatal, c"start_index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data: *const u16 = pattern.data();
        let subject_data: *const u8 = subject.data();
        // Only preprocess at most kBMMaxShift last characters of pattern.
        let start = (*search).start_;
        let bad_char_occurence = Self::bad_char_table(search);
        let good_suffix_shift = Self::good_suffix_shift_table(search);
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let mut index = start_index;
        // Continue search from i.
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j: i32 = pattern_length.wrapping_sub(1);
            let mut c: i32 = 0;
            while last_char as i32 != {
                c = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                c
            } {
                let mut shift: i32 = j.wrapping_sub(Self::CharOccurrence(bad_char_occurence, c as u8));
                index = index.wrapping_add(shift);
                if index > subject_length.wrapping_sub(pattern_length) {
                    return -1;
                }
            }
            while j >= 0
                && *pattern_data.offset(j as isize) as i32 == {
                    c = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                    c
                }
            {
                j = j.wrapping_sub(1);
            }
            if j < 0 {
                return index;
            } else if j < start {
                // we have matched more than our tables allow us to be smart about.
                // Fall back on BMH shift.
                index = index.wrapping_add(
                    pattern_length
                        .wrapping_sub(1)
                        .wrapping_sub(Self::CharOccurrence(bad_char_occurence, last_char as u8)),
                );
            } else {
                let gs_shift = *good_suffix_shift.offset(j.wrapping_add(1) as isize);
                let bc_occ = Self::CharOccurrence(bad_char_occurence, c as u8);
                let mut shift: i32 = j.wrapping_sub(bc_occ);
                if gs_shift > shift {
                    shift = gs_shift;
                }
                index = index.wrapping_add(shift);
            }
        }
        -1
    }
}

impl StringSearch_u16_u16 {
    pub unsafe fn BoyerMooreSearch(search: *mut Self, subject: Vector_const_u16, start_index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let subject_length: i32 = subject.length();
        let pattern_length: i32 = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(start_index, 0);
        rt::check!(_cmp, V8_Fatal, c"start_index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data: *const u16 = pattern.data();
        let subject_data: *const u16 = subject.data();
        // Only preprocess at most kBMMaxShift last characters of pattern.
        let start = (*search).start_;
        let bad_char_occurence = Self::bad_char_table(search);
        let good_suffix_shift = Self::good_suffix_shift_table(search);
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let mut index = start_index;
        // Continue search from i.
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j: i32 = pattern_length.wrapping_sub(1);
            let mut c: i32 = 0;
            while last_char as i32 != {
                c = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                c
            } {
                let mut shift: i32 = j.wrapping_sub(Self::CharOccurrence(bad_char_occurence, c as u16));
                index = index.wrapping_add(shift);
                if index > subject_length.wrapping_sub(pattern_length) {
                    return -1;
                }
            }
            while j >= 0
                && *pattern_data.offset(j as isize) as i32 == {
                    c = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                    c
                }
            {
                j = j.wrapping_sub(1);
            }
            if j < 0 {
                return index;
            } else if j < start {
                // we have matched more than our tables allow us to be smart about.
                // Fall back on BMH shift.
                index = index.wrapping_add(
                    pattern_length.wrapping_sub(1).wrapping_sub(Self::CharOccurrence(bad_char_occurence, last_char)),
                );
            } else {
                let gs_shift = *good_suffix_shift.offset(j.wrapping_add(1) as isize);
                let bc_occ = Self::CharOccurrence(bad_char_occurence, c as u16);
                let mut shift: i32 = j.wrapping_sub(bc_occ);
                if gs_shift > shift {
                    shift = gs_shift;
                }
                index = index.wrapping_add(shift);
            }
        }
        -1
    }
}

impl StringSearch_u8_u8 {
    pub unsafe fn PopulateBoyerMooreTable(this: *mut Self) {
        let pattern_length: i32 = (*this).pattern_.length();
        let pattern: *const u8 = (*this).pattern_.data();
        // Only look at the last kBMMaxShift characters of pattern (from start_
        // to pattern_length).
        let start = (*this).start_;
        let _cmp = CmpGEImpl_i32_i32(start, 0);
        rt::check!(_cmp, V8_Fatal, c"start >= 0");
        let length: i32 = pattern_length.wrapping_sub(start);
        // Biased tables so that we can use pattern indices as table indices,
        // even if we only cover the part of the pattern from offset start.
        let shift_table = Self::good_suffix_shift_table(this);
        let suffix_table = Self::suffix_table(this);
        // Initialize table.
        for i in start..pattern_length {
            *shift_table.offset(i as isize) = length;
        }
        *shift_table.offset(pattern_length as isize) = 1;
        *suffix_table.offset(pattern_length as isize) = pattern_length.wrapping_add(1);
        if pattern_length <= start {
            return;
        }
        // Find suffixes.
        let last_char = *pattern.offset(pattern_length.wrapping_sub(1) as isize);
        let mut suffix: i32 = pattern_length.wrapping_add(1);
        let mut i = pattern_length;
        while i > start {
            let c = *pattern.offset(i.wrapping_sub(1) as isize);
            while suffix <= pattern_length && c != *pattern.offset(suffix.wrapping_sub(1) as isize) {
                if *shift_table.offset(suffix as isize) == length {
                    *shift_table.offset(suffix as isize) = suffix.wrapping_sub(i);
                }
                suffix = *suffix_table.offset(suffix as isize);
            }
            suffix = suffix.wrapping_sub(1);
            *suffix_table.offset({
                i = i.wrapping_sub(1);
                i
            } as isize) = suffix;
            if suffix == pattern_length {
                // No suffix to extend, so we check against last_char only.
                while i > start && *pattern.offset(i.wrapping_sub(1) as isize) != last_char {
                    if *shift_table.offset(pattern_length as isize) == length {
                        *shift_table.offset(pattern_length as isize) = pattern_length.wrapping_sub(i);
                    }
                    i = i.wrapping_sub(1);
                    *suffix_table.offset(i as isize) = pattern_length;
                }
                if i > start {
                    suffix = suffix.wrapping_sub(1);
                    *suffix_table.offset({
                        i = i.wrapping_sub(1);
                        i
                    } as isize) = suffix;
                }
            }
        }
        // Build shift table using suffixes.
        if suffix < pattern_length {
            let mut i = start;
            while i <= pattern_length {
                if *shift_table.offset(i as isize) == length {
                    *shift_table.offset(i as isize) = suffix.wrapping_sub(start);
                }
                if i == suffix {
                    suffix = *suffix_table.offset(suffix as isize);
                }
                i = i.wrapping_add(1);
            }
        }
    }
}

impl StringSearch_u8_u16 {
    pub unsafe fn PopulateBoyerMooreTable(this: *mut Self) {
        let pattern_length: i32 = (*this).pattern_.length();
        let pattern: *const u8 = (*this).pattern_.data();
        // Only look at the last kBMMaxShift characters of pattern (from start_
        // to pattern_length).
        let start = (*this).start_;
        let _cmp = CmpGEImpl_i32_i32(start, 0);
        rt::check!(_cmp, V8_Fatal, c"start >= 0");
        let length: i32 = pattern_length.wrapping_sub(start);
        // Biased tables so that we can use pattern indices as table indices,
        // even if we only cover the part of the pattern from offset start.
        let shift_table = Self::good_suffix_shift_table(this);
        let suffix_table = Self::suffix_table(this);
        // Initialize table.
        for i in start..pattern_length {
            *shift_table.offset(i as isize) = length;
        }
        *shift_table.offset(pattern_length as isize) = 1;
        *suffix_table.offset(pattern_length as isize) = pattern_length.wrapping_add(1);
        if pattern_length <= start {
            return;
        }
        // Find suffixes.
        let last_char = *pattern.offset(pattern_length.wrapping_sub(1) as isize);
        let mut suffix: i32 = pattern_length.wrapping_add(1);
        let mut i = pattern_length;
        while i > start {
            let c = *pattern.offset(i.wrapping_sub(1) as isize);
            while suffix <= pattern_length && c != *pattern.offset(suffix.wrapping_sub(1) as isize) {
                if *shift_table.offset(suffix as isize) == length {
                    *shift_table.offset(suffix as isize) = suffix.wrapping_sub(i);
                }
                suffix = *suffix_table.offset(suffix as isize);
            }
            suffix = suffix.wrapping_sub(1);
            *suffix_table.offset({
                i = i.wrapping_sub(1);
                i
            } as isize) = suffix;
            if suffix == pattern_length {
                // No suffix to extend, so we check against last_char only.
                while i > start && *pattern.offset(i.wrapping_sub(1) as isize) != last_char {
                    if *shift_table.offset(pattern_length as isize) == length {
                        *shift_table.offset(pattern_length as isize) = pattern_length.wrapping_sub(i);
                    }
                    i = i.wrapping_sub(1);
                    *suffix_table.offset(i as isize) = pattern_length;
                }
                if i > start {
                    suffix = suffix.wrapping_sub(1);
                    *suffix_table.offset({
                        i = i.wrapping_sub(1);
                        i
                    } as isize) = suffix;
                }
            }
        }
        // Build shift table using suffixes.
        if suffix < pattern_length {
            let mut i = start;
            while i <= pattern_length {
                if *shift_table.offset(i as isize) == length {
                    *shift_table.offset(i as isize) = suffix.wrapping_sub(start);
                }
                if i == suffix {
                    suffix = *suffix_table.offset(suffix as isize);
                }
                i = i.wrapping_add(1);
            }
        }
    }
}

impl StringSearch_u16_u8 {
    pub unsafe fn PopulateBoyerMooreTable(this: *mut Self) {
        let pattern_length: i32 = (*this).pattern_.length();
        let pattern: *const u16 = (*this).pattern_.data();
        // Only look at the last kBMMaxShift characters of pattern (from start_
        // to pattern_length).
        let start = (*this).start_;
        let _cmp = CmpGEImpl_i32_i32(start, 0);
        rt::check!(_cmp, V8_Fatal, c"start >= 0");
        let length: i32 = pattern_length.wrapping_sub(start);
        // Biased tables so that we can use pattern indices as table indices,
        // even if we only cover the part of the pattern from offset start.
        let shift_table = Self::good_suffix_shift_table(this);
        let suffix_table = Self::suffix_table(this);
        // Initialize table.
        for i in start..pattern_length {
            *shift_table.offset(i as isize) = length;
        }
        *shift_table.offset(pattern_length as isize) = 1;
        *suffix_table.offset(pattern_length as isize) = pattern_length.wrapping_add(1);
        if pattern_length <= start {
            return;
        }
        // Find suffixes.
        let last_char = *pattern.offset(pattern_length.wrapping_sub(1) as isize);
        let mut suffix: i32 = pattern_length.wrapping_add(1);
        let mut i = pattern_length;
        while i > start {
            let c = *pattern.offset(i.wrapping_sub(1) as isize);
            while suffix <= pattern_length && c != *pattern.offset(suffix.wrapping_sub(1) as isize) {
                if *shift_table.offset(suffix as isize) == length {
                    *shift_table.offset(suffix as isize) = suffix.wrapping_sub(i);
                }
                suffix = *suffix_table.offset(suffix as isize);
            }
            suffix = suffix.wrapping_sub(1);
            *suffix_table.offset({
                i = i.wrapping_sub(1);
                i
            } as isize) = suffix;
            if suffix == pattern_length {
                // No suffix to extend, so we check against last_char only.
                while i > start && *pattern.offset(i.wrapping_sub(1) as isize) != last_char {
                    if *shift_table.offset(pattern_length as isize) == length {
                        *shift_table.offset(pattern_length as isize) = pattern_length.wrapping_sub(i);
                    }
                    i = i.wrapping_sub(1);
                    *suffix_table.offset(i as isize) = pattern_length;
                }
                if i > start {
                    suffix = suffix.wrapping_sub(1);
                    *suffix_table.offset({
                        i = i.wrapping_sub(1);
                        i
                    } as isize) = suffix;
                }
            }
        }
        // Build shift table using suffixes.
        if suffix < pattern_length {
            let mut i = start;
            while i <= pattern_length {
                if *shift_table.offset(i as isize) == length {
                    *shift_table.offset(i as isize) = suffix.wrapping_sub(start);
                }
                if i == suffix {
                    suffix = *suffix_table.offset(suffix as isize);
                }
                i = i.wrapping_add(1);
            }
        }
    }
}

impl StringSearch_u16_u16 {
    pub unsafe fn PopulateBoyerMooreTable(this: *mut Self) {
        let pattern_length: i32 = (*this).pattern_.length();
        let pattern: *const u16 = (*this).pattern_.data();
        // Only look at the last kBMMaxShift characters of pattern (from start_
        // to pattern_length).
        let start = (*this).start_;
        let _cmp = CmpGEImpl_i32_i32(start, 0);
        rt::check!(_cmp, V8_Fatal, c"start >= 0");
        let length: i32 = pattern_length.wrapping_sub(start);
        // Biased tables so that we can use pattern indices as table indices,
        // even if we only cover the part of the pattern from offset start.
        let shift_table = Self::good_suffix_shift_table(this);
        let suffix_table = Self::suffix_table(this);
        // Initialize table.
        for i in start..pattern_length {
            *shift_table.offset(i as isize) = length;
        }
        *shift_table.offset(pattern_length as isize) = 1;
        *suffix_table.offset(pattern_length as isize) = pattern_length.wrapping_add(1);
        if pattern_length <= start {
            return;
        }
        // Find suffixes.
        let last_char = *pattern.offset(pattern_length.wrapping_sub(1) as isize);
        let mut suffix: i32 = pattern_length.wrapping_add(1);
        let mut i = pattern_length;
        while i > start {
            let c = *pattern.offset(i.wrapping_sub(1) as isize);
            while suffix <= pattern_length && c != *pattern.offset(suffix.wrapping_sub(1) as isize) {
                if *shift_table.offset(suffix as isize) == length {
                    *shift_table.offset(suffix as isize) = suffix.wrapping_sub(i);
                }
                suffix = *suffix_table.offset(suffix as isize);
            }
            suffix = suffix.wrapping_sub(1);
            *suffix_table.offset({
                i = i.wrapping_sub(1);
                i
            } as isize) = suffix;
            if suffix == pattern_length {
                // No suffix to extend, so we check against last_char only.
                while i > start && *pattern.offset(i.wrapping_sub(1) as isize) != last_char {
                    if *shift_table.offset(pattern_length as isize) == length {
                        *shift_table.offset(pattern_length as isize) = pattern_length.wrapping_sub(i);
                    }
                    i = i.wrapping_sub(1);
                    *suffix_table.offset(i as isize) = pattern_length;
                }
                if i > start {
                    suffix = suffix.wrapping_sub(1);
                    *suffix_table.offset({
                        i = i.wrapping_sub(1);
                        i
                    } as isize) = suffix;
                }
            }
        }
        // Build shift table using suffixes.
        if suffix < pattern_length {
            let mut i = start;
            while i <= pattern_length {
                if *shift_table.offset(i as isize) == length {
                    *shift_table.offset(i as isize) = suffix.wrapping_sub(start);
                }
                if i == suffix {
                    suffix = *suffix_table.offset(suffix as isize);
                }
                i = i.wrapping_add(1);
            }
        }
    }
}

impl StringSearch_u8_u8 {
    pub unsafe fn BoyerMooreHorspoolSearch(search: *mut Self, subject: Vector_const_u8, start_index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let subject_length: i32 = subject.length();
        let pattern_length: i32 = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(start_index, 0);
        rt::check!(_cmp, V8_Fatal, c"start_index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data: *const u8 = pattern.data();
        let subject_data: *const u8 = subject.data();
        let char_occurrences = Self::bad_char_table(search);
        let mut badness: i32 = pattern_length.wrapping_neg();
        // How bad we are doing without a good-suffix table.
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let last_char_shift: i32 =
            pattern_length.wrapping_sub(1).wrapping_sub(Self::CharOccurrence(char_occurrences, last_char));
        // Perform search
        let mut index = start_index;
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j: i32 = pattern_length.wrapping_sub(1);
            let mut subject_char: i32 = 0;
            while last_char as i32 != {
                subject_char = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                subject_char
            } {
                let bc_occ = Self::CharOccurrence(char_occurrences, subject_char as u8);
                let shift: i32 = j.wrapping_sub(bc_occ);
                index = index.wrapping_add(shift);
                badness = badness.wrapping_add(1i32.wrapping_sub(shift));
                if index > subject_length.wrapping_sub(pattern_length) {
                    return -1;
                }
            }
            j = j.wrapping_sub(1);
            while j >= 0 && *pattern_data.offset(j as isize) == *subject_data.offset(index.wrapping_add(j) as isize) {
                j = j.wrapping_sub(1);
            }
            if j < 0 {
                return index;
            } else {
                index = index.wrapping_add(last_char_shift);
                // Badness increases by the number of characters we have
                // checked, and decreases by the number of characters we
                // can skip by shifting. It's a measure of how we are doing
                // compared to reading each character exactly once.
                badness = badness.wrapping_add(pattern_length.wrapping_sub(j).wrapping_sub(last_char_shift));
                if badness > 0 {
                    Self::PopulateBoyerMooreTable(search);
                    (*search).strategy_ = Some(Self::BoyerMooreSearch);
                    return Self::BoyerMooreSearch(search, subject, index);
                }
            }
        }
        -1
    }
}

impl StringSearch_u8_u16 {
    pub unsafe fn BoyerMooreHorspoolSearch(search: *mut Self, subject: Vector_const_u16, start_index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let subject_length: i32 = subject.length();
        let pattern_length: i32 = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(start_index, 0);
        rt::check!(_cmp, V8_Fatal, c"start_index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data: *const u8 = pattern.data();
        let subject_data: *const u16 = subject.data();
        let char_occurrences = Self::bad_char_table(search);
        let mut badness: i32 = pattern_length.wrapping_neg();
        // How bad we are doing without a good-suffix table.
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let last_char_shift: i32 =
            pattern_length.wrapping_sub(1).wrapping_sub(Self::CharOccurrence(char_occurrences, last_char as u16));
        // Perform search
        let mut index = start_index;
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j: i32 = pattern_length.wrapping_sub(1);
            let mut subject_char: i32 = 0;
            while last_char as i32 != {
                subject_char = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                subject_char
            } {
                let bc_occ = Self::CharOccurrence(char_occurrences, subject_char as u16);
                let shift: i32 = j.wrapping_sub(bc_occ);
                index = index.wrapping_add(shift);
                badness = badness.wrapping_add(1i32.wrapping_sub(shift));
                if index > subject_length.wrapping_sub(pattern_length) {
                    return -1;
                }
            }
            j = j.wrapping_sub(1);
            while j >= 0
                && *pattern_data.offset(j as isize) as i32
                    == *subject_data.offset(index.wrapping_add(j) as isize) as i32
            {
                j = j.wrapping_sub(1);
            }
            if j < 0 {
                return index;
            } else {
                index = index.wrapping_add(last_char_shift);
                // Badness increases by the number of characters we have
                // checked, and decreases by the number of characters we
                // can skip by shifting. It's a measure of how we are doing
                // compared to reading each character exactly once.
                badness = badness.wrapping_add(pattern_length.wrapping_sub(j).wrapping_sub(last_char_shift));
                if badness > 0 {
                    Self::PopulateBoyerMooreTable(search);
                    (*search).strategy_ = Some(Self::BoyerMooreSearch);
                    return Self::BoyerMooreSearch(search, subject, index);
                }
            }
        }
        -1
    }
}

impl StringSearch_u16_u8 {
    pub unsafe fn BoyerMooreHorspoolSearch(search: *mut Self, subject: Vector_const_u8, start_index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let subject_length: i32 = subject.length();
        let pattern_length: i32 = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(start_index, 0);
        rt::check!(_cmp, V8_Fatal, c"start_index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data: *const u16 = pattern.data();
        let subject_data: *const u8 = subject.data();
        let char_occurrences = Self::bad_char_table(search);
        let mut badness: i32 = pattern_length.wrapping_neg();
        // How bad we are doing without a good-suffix table.
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let last_char_shift: i32 =
            pattern_length.wrapping_sub(1).wrapping_sub(Self::CharOccurrence(char_occurrences, last_char as u8));
        // Perform search
        let mut index = start_index;
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j: i32 = pattern_length.wrapping_sub(1);
            let mut subject_char: i32 = 0;
            while last_char as i32 != {
                subject_char = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                subject_char
            } {
                let bc_occ = Self::CharOccurrence(char_occurrences, subject_char as u8);
                let shift: i32 = j.wrapping_sub(bc_occ);
                index = index.wrapping_add(shift);
                badness = badness.wrapping_add(1i32.wrapping_sub(shift));
                if index > subject_length.wrapping_sub(pattern_length) {
                    return -1;
                }
            }
            j = j.wrapping_sub(1);
            while j >= 0
                && *pattern_data.offset(j as isize) as i32
                    == *subject_data.offset(index.wrapping_add(j) as isize) as i32
            {
                j = j.wrapping_sub(1);
            }
            if j < 0 {
                return index;
            } else {
                index = index.wrapping_add(last_char_shift);
                // Badness increases by the number of characters we have
                // checked, and decreases by the number of characters we
                // can skip by shifting. It's a measure of how we are doing
                // compared to reading each character exactly once.
                badness = badness.wrapping_add(pattern_length.wrapping_sub(j).wrapping_sub(last_char_shift));
                if badness > 0 {
                    Self::PopulateBoyerMooreTable(search);
                    (*search).strategy_ = Some(Self::BoyerMooreSearch);
                    return Self::BoyerMooreSearch(search, subject, index);
                }
            }
        }
        -1
    }
}

impl StringSearch_u16_u16 {
    pub unsafe fn BoyerMooreHorspoolSearch(search: *mut Self, subject: Vector_const_u16, start_index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let subject_length: i32 = subject.length();
        let pattern_length: i32 = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(start_index, 0);
        rt::check!(_cmp, V8_Fatal, c"start_index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data: *const u16 = pattern.data();
        let subject_data: *const u16 = subject.data();
        let char_occurrences = Self::bad_char_table(search);
        let mut badness: i32 = pattern_length.wrapping_neg();
        // How bad we are doing without a good-suffix table.
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let last_char_shift: i32 =
            pattern_length.wrapping_sub(1).wrapping_sub(Self::CharOccurrence(char_occurrences, last_char));
        // Perform search
        let mut index = start_index;
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j: i32 = pattern_length.wrapping_sub(1);
            let mut subject_char: i32 = 0;
            while last_char as i32 != {
                subject_char = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                subject_char
            } {
                let bc_occ = Self::CharOccurrence(char_occurrences, subject_char as u16);
                let shift: i32 = j.wrapping_sub(bc_occ);
                index = index.wrapping_add(shift);
                badness = badness.wrapping_add(1i32.wrapping_sub(shift));
                if index > subject_length.wrapping_sub(pattern_length) {
                    return -1;
                }
            }
            j = j.wrapping_sub(1);
            while j >= 0 && *pattern_data.offset(j as isize) == *subject_data.offset(index.wrapping_add(j) as isize) {
                j = j.wrapping_sub(1);
            }
            if j < 0 {
                return index;
            } else {
                index = index.wrapping_add(last_char_shift);
                // Badness increases by the number of characters we have
                // checked, and decreases by the number of characters we
                // can skip by shifting. It's a measure of how we are doing
                // compared to reading each character exactly once.
                badness = badness.wrapping_add(pattern_length.wrapping_sub(j).wrapping_sub(last_char_shift));
                if badness > 0 {
                    Self::PopulateBoyerMooreTable(search);
                    (*search).strategy_ = Some(Self::BoyerMooreSearch);
                    return Self::BoyerMooreSearch(search, subject, index);
                }
            }
        }
        -1
    }
}

impl StringSearch_u8_u8 {
    pub unsafe fn PopulateBoyerMooreHorspoolTable(this: *mut Self) {
        let pattern_length: i32 = (*this).pattern_.length();
        let pattern: *const u8 = (*this).pattern_.data();
        let bad_char_occurrence = Self::bad_char_table(this);
        // Only preprocess at most kBMMaxShift last characters of pattern.
        let start = (*this).start_;
        let _cmp = CmpGEImpl_i32_i32(start, 0);
        rt::check!(_cmp, V8_Fatal, c"start >= 0");
        // Run forwards to populate bad_char_table, so that *last* instance
        // of character equivalence class is the one registered.
        // Notice: Doesn't include the last character.
        let table_size = Self::AlphabetSize();
        if start == 0 {
            rt::memset(
                bad_char_occurrence as *mut rt::c_void,
                -1i32,
                (table_size as usize).wrapping_mul(size_of::<i32>()),
            );
        } else {
            for i in 0..table_size {
                *bad_char_occurrence.offset(i as isize) = start.wrapping_sub(1);
            }
        }
        for i in start..pattern_length.wrapping_sub(1) {
            let c = *pattern.offset(i as isize);
            let bucket: i32 = if size_of::<u8>() == 1 { c as i32 } else { rt::rem(c as i32, Self::AlphabetSize()) };
            *bad_char_occurrence.offset(bucket as isize) = i;
        }
    }
}

impl StringSearch_u8_u16 {
    pub unsafe fn PopulateBoyerMooreHorspoolTable(this: *mut Self) {
        let pattern_length: i32 = (*this).pattern_.length();
        let pattern: *const u8 = (*this).pattern_.data();
        let bad_char_occurrence = Self::bad_char_table(this);
        // Only preprocess at most kBMMaxShift last characters of pattern.
        let start = (*this).start_;
        let _cmp = CmpGEImpl_i32_i32(start, 0);
        rt::check!(_cmp, V8_Fatal, c"start >= 0");
        // Run forwards to populate bad_char_table, so that *last* instance
        // of character equivalence class is the one registered.
        // Notice: Doesn't include the last character.
        let table_size = Self::AlphabetSize();
        if start == 0 {
            rt::memset(
                bad_char_occurrence as *mut rt::c_void,
                -1i32,
                (table_size as usize).wrapping_mul(size_of::<i32>()),
            );
        } else {
            for i in 0..table_size {
                *bad_char_occurrence.offset(i as isize) = start.wrapping_sub(1);
            }
        }
        for i in start..pattern_length.wrapping_sub(1) {
            let c = *pattern.offset(i as isize);
            let bucket: i32 = if size_of::<u8>() == 1 { c as i32 } else { rt::rem(c as i32, Self::AlphabetSize()) };
            *bad_char_occurrence.offset(bucket as isize) = i;
        }
    }
}

impl StringSearch_u16_u8 {
    pub unsafe fn PopulateBoyerMooreHorspoolTable(this: *mut Self) {
        let pattern_length: i32 = (*this).pattern_.length();
        let pattern: *const u16 = (*this).pattern_.data();
        let bad_char_occurrence = Self::bad_char_table(this);
        // Only preprocess at most kBMMaxShift last characters of pattern.
        let start = (*this).start_;
        let _cmp = CmpGEImpl_i32_i32(start, 0);
        rt::check!(_cmp, V8_Fatal, c"start >= 0");
        // Run forwards to populate bad_char_table, so that *last* instance
        // of character equivalence class is the one registered.
        // Notice: Doesn't include the last character.
        let table_size = Self::AlphabetSize();
        if start == 0 {
            rt::memset(
                bad_char_occurrence as *mut rt::c_void,
                -1i32,
                (table_size as usize).wrapping_mul(size_of::<i32>()),
            );
        } else {
            for i in 0..table_size {
                *bad_char_occurrence.offset(i as isize) = start.wrapping_sub(1);
            }
        }
        for i in start..pattern_length.wrapping_sub(1) {
            let c = *pattern.offset(i as isize);
            let bucket: i32 = if size_of::<u16>() == 1 { c as i32 } else { rt::rem(c as i32, Self::AlphabetSize()) };
            *bad_char_occurrence.offset(bucket as isize) = i;
        }
    }
}

impl StringSearch_u16_u16 {
    pub unsafe fn PopulateBoyerMooreHorspoolTable(this: *mut Self) {
        let pattern_length: i32 = (*this).pattern_.length();
        let pattern: *const u16 = (*this).pattern_.data();
        let bad_char_occurrence = Self::bad_char_table(this);
        // Only preprocess at most kBMMaxShift last characters of pattern.
        let start = (*this).start_;
        let _cmp = CmpGEImpl_i32_i32(start, 0);
        rt::check!(_cmp, V8_Fatal, c"start >= 0");
        // Run forwards to populate bad_char_table, so that *last* instance
        // of character equivalence class is the one registered.
        // Notice: Doesn't include the last character.
        let table_size = Self::AlphabetSize();
        if start == 0 {
            rt::memset(
                bad_char_occurrence as *mut rt::c_void,
                -1i32,
                (table_size as usize).wrapping_mul(size_of::<i32>()),
            );
        } else {
            for i in 0..table_size {
                *bad_char_occurrence.offset(i as isize) = start.wrapping_sub(1);
            }
        }
        for i in start..pattern_length.wrapping_sub(1) {
            let c = *pattern.offset(i as isize);
            let bucket: i32 = if size_of::<u16>() == 1 { c as i32 } else { rt::rem(c as i32, Self::AlphabetSize()) };
            *bad_char_occurrence.offset(bucket as isize) = i;
        }
    }
}

impl StringSearch_u8_u8 {
    // Simple linear search for short patterns, which bails out if the string
    // isn't found very early in the subject. Upgrades to BoyerMooreHorspool.
    pub unsafe fn InitialSearch(search: *mut Self, subject: Vector_const_u8, index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let pattern_length: i32 = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(index, 0);
        rt::check!(_cmp, V8_Fatal, c"index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data: *const u8 = pattern.data();
        let subject_data: *const u8 = subject.data();
        // Badness is a count of how much work we have done.  When we have
        // done enough work we decide it's probably worth switching to a better
        // algorithm.
        let mut badness: i32 = (-10i32).wrapping_sub(pattern_length << 2);
        // We know our pattern is at least 2 characters, we cache the first so
        // the common case of the first character not matching is faster.
        let mut i = index;
        let n: i32 = subject.length().wrapping_sub(pattern_length);
        while i <= n {
            badness = badness.wrapping_add(1);
            if badness <= 0 {
                i = FindFirstCharacter_u8_u8(pattern, subject, i);
                if i == -1 {
                    return -1;
                }
                let mut j: i32 = 1;
                loop {
                    if *pattern_data.offset(j as isize) != *subject_data.offset(i.wrapping_add(j) as isize) {
                        break;
                    }
                    j = j.wrapping_add(1);
                    if j >= pattern_length {
                        break;
                    }
                }
                if j == pattern_length {
                    return i;
                }
                badness = badness.wrapping_add(j);
            } else {
                Self::PopulateBoyerMooreHorspoolTable(search);
                (*search).strategy_ = Some(Self::BoyerMooreHorspoolSearch);
                return Self::BoyerMooreHorspoolSearch(search, subject, i);
            }
            i = i.wrapping_add(1);
        }
        -1
    }
}

impl StringSearch_u8_u16 {
    pub unsafe fn InitialSearch(search: *mut Self, subject: Vector_const_u16, index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let pattern_length: i32 = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(index, 0);
        rt::check!(_cmp, V8_Fatal, c"index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data: *const u8 = pattern.data();
        let subject_data: *const u16 = subject.data();
        // Badness is a count of how much work we have done.  When we have
        // done enough work we decide it's probably worth switching to a better
        // algorithm.
        let mut badness: i32 = (-10i32).wrapping_sub(pattern_length << 2);
        // We know our pattern is at least 2 characters, we cache the first so
        // the common case of the first character not matching is faster.
        let mut i = index;
        let n: i32 = subject.length().wrapping_sub(pattern_length);
        while i <= n {
            badness = badness.wrapping_add(1);
            if badness <= 0 {
                i = FindFirstCharacter_u8_u16(pattern, subject, i);
                if i == -1 {
                    return -1;
                }
                let mut j: i32 = 1;
                loop {
                    if *pattern_data.offset(j as isize) as i32
                        != *subject_data.offset(i.wrapping_add(j) as isize) as i32
                    {
                        break;
                    }
                    j = j.wrapping_add(1);
                    if j >= pattern_length {
                        break;
                    }
                }
                if j == pattern_length {
                    return i;
                }
                badness = badness.wrapping_add(j);
            } else {
                Self::PopulateBoyerMooreHorspoolTable(search);
                (*search).strategy_ = Some(Self::BoyerMooreHorspoolSearch);
                return Self::BoyerMooreHorspoolSearch(search, subject, i);
            }
            i = i.wrapping_add(1);
        }
        -1
    }
}

impl StringSearch_u16_u8 {
    pub unsafe fn InitialSearch(search: *mut Self, subject: Vector_const_u8, index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let pattern_length: i32 = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(index, 0);
        rt::check!(_cmp, V8_Fatal, c"index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data: *const u16 = pattern.data();
        let subject_data: *const u8 = subject.data();
        // Badness is a count of how much work we have done.  When we have
        // done enough work we decide it's probably worth switching to a better
        // algorithm.
        let mut badness: i32 = (-10i32).wrapping_sub(pattern_length << 2);
        // We know our pattern is at least 2 characters, we cache the first so
        // the common case of the first character not matching is faster.
        let mut i = index;
        let n: i32 = subject.length().wrapping_sub(pattern_length);
        while i <= n {
            badness = badness.wrapping_add(1);
            if badness <= 0 {
                i = FindFirstCharacter_u16_u8(pattern, subject, i);
                if i == -1 {
                    return -1;
                }
                let mut j: i32 = 1;
                loop {
                    if *pattern_data.offset(j as isize) as i32
                        != *subject_data.offset(i.wrapping_add(j) as isize) as i32
                    {
                        break;
                    }
                    j = j.wrapping_add(1);
                    if j >= pattern_length {
                        break;
                    }
                }
                if j == pattern_length {
                    return i;
                }
                badness = badness.wrapping_add(j);
            } else {
                Self::PopulateBoyerMooreHorspoolTable(search);
                (*search).strategy_ = Some(Self::BoyerMooreHorspoolSearch);
                return Self::BoyerMooreHorspoolSearch(search, subject, i);
            }
            i = i.wrapping_add(1);
        }
        -1
    }
}

impl StringSearch_u16_u16 {
    pub unsafe fn InitialSearch(search: *mut Self, subject: Vector_const_u16, index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let pattern_length: i32 = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(index, 0);
        rt::check!(_cmp, V8_Fatal, c"index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data: *const u16 = pattern.data();
        let subject_data: *const u16 = subject.data();
        // Badness is a count of how much work we have done.  When we have
        // done enough work we decide it's probably worth switching to a better
        // algorithm.
        let mut badness: i32 = (-10i32).wrapping_sub(pattern_length << 2);
        // We know our pattern is at least 2 characters, we cache the first so
        // the common case of the first character not matching is faster.
        let mut i = index;
        let n: i32 = subject.length().wrapping_sub(pattern_length);
        while i <= n {
            badness = badness.wrapping_add(1);
            if badness <= 0 {
                i = FindFirstCharacter_u16_u16(pattern, subject, i);
                if i == -1 {
                    return -1;
                }
                let mut j: i32 = 1;
                loop {
                    if *pattern_data.offset(j as isize) != *subject_data.offset(i.wrapping_add(j) as isize) {
                        break;
                    }
                    j = j.wrapping_add(1);
                    if j >= pattern_length {
                        break;
                    }
                }
                if j == pattern_length {
                    return i;
                }
                badness = badness.wrapping_add(j);
            } else {
                Self::PopulateBoyerMooreHorspoolTable(search);
                (*search).strategy_ = Some(Self::BoyerMooreHorspoolSearch);
                return Self::BoyerMooreHorspoolSearch(search, subject, i);
            }
            i = i.wrapping_add(1);
        }
        -1
    }
}

// Perform a a single stand-alone search.
// If searching multiple times for the same pattern, a search
// object should be constructed once and the Search function then called
// for each search.
pub unsafe fn SearchString_u8_u8(
    isolate: *mut Isolate,
    subject: Vector_const_u8,
    pattern: Vector_const_u8,
    start_index: i32,
) -> i32 {
    let mut search = StringSearch_u8_u8::new(isolate, pattern);
    StringSearch_u8_u8::Search(&raw mut search, subject, start_index)
}

pub unsafe fn SearchString_u8_u16(
    isolate: *mut Isolate,
    subject: Vector_const_u8,
    pattern: Vector_const_u16,
    start_index: i32,
) -> i32 {
    let mut search = StringSearch_u16_u8::new(isolate, pattern);
    StringSearch_u16_u8::Search(&raw mut search, subject, start_index)
}

pub unsafe fn SearchString_u16_u8(
    isolate: *mut Isolate,
    subject: Vector_const_u16,
    pattern: Vector_const_u8,
    start_index: i32,
) -> i32 {
    let mut search = StringSearch_u8_u16::new(isolate, pattern);
    StringSearch_u8_u16::Search(&raw mut search, subject, start_index)
}

pub unsafe fn SearchString_u16_u16(
    isolate: *mut Isolate,
    subject: Vector_const_u16,
    pattern: Vector_const_u16,
    start_index: i32,
) -> i32 {
    let mut search = StringSearch_u16_u16::new(isolate, pattern);
    StringSearch_u16_u16::Search(&raw mut search, subject, start_index)
}

// A wrapper function around SearchString that wraps raw pointers to the subject
// and pattern as vectors before calling SearchString. Used from the
// StringIndexOf builtin.
pub unsafe fn SearchStringRaw_const_u8_const_u8(
    isolate: *mut Isolate,
    subject_ptr: *const u8,
    subject_length: i32,
    pattern_ptr: *const u8,
    pattern_length: i32,
    start_index: i32,
) -> isize {
    let subject = Vector_const_u8::new_u8_ptr(subject_ptr, subject_length as usize);
    let pattern = Vector_const_u8::new_u8_ptr(pattern_ptr, pattern_length as usize);
    SearchString_u8_u8(isolate, subject, pattern, start_index) as isize
}

pub unsafe fn SearchStringRaw_const_u8_const_u16(
    isolate: *mut Isolate,
    subject_ptr: *const u8,
    subject_length: i32,
    pattern_ptr: *const u16,
    pattern_length: i32,
    start_index: i32,
) -> isize {
    let subject = Vector_const_u8::new_u8_ptr(subject_ptr, subject_length as usize);
    let pattern = Vector_const_u16::new_u16_ptr(pattern_ptr, pattern_length as usize);
    SearchString_u8_u16(isolate, subject, pattern, start_index) as isize
}

pub unsafe fn SearchStringRaw_const_u16_const_u8(
    isolate: *mut Isolate,
    subject_ptr: *const u16,
    subject_length: i32,
    pattern_ptr: *const u8,
    pattern_length: i32,
    start_index: i32,
) -> isize {
    let subject = Vector_const_u16::new_u16_ptr(subject_ptr, subject_length as usize);
    let pattern = Vector_const_u8::new_u8_ptr(pattern_ptr, pattern_length as usize);
    SearchString_u16_u8(isolate, subject, pattern, start_index) as isize
}

pub unsafe fn SearchStringRaw_const_u16_const_u16(
    isolate: *mut Isolate,
    subject_ptr: *const u16,
    subject_length: i32,
    pattern_ptr: *const u16,
    pattern_length: i32,
    start_index: i32,
) -> isize {
    let subject = Vector_const_u16::new_u16_ptr(subject_ptr, subject_length as usize);
    let pattern = Vector_const_u16::new_u16_ptr(pattern_ptr, pattern_length as usize);
    SearchString_u16_u16(isolate, subject, pattern, start_index) as isize
}
