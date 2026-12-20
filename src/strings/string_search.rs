// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/string-search.h

use crate::lib::string::memchr_void_ptr_i32_usize_a01e3;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_Vector_d161b;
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
    pub unsafe fn IsOneByteString(string: base_Vector_d161b<u8>) -> bool { true }

    #[inline]
    pub unsafe fn IsOneByteString_Vector_const_u16(string: base_Vector_d161b<u16>) -> bool {
        String_::IsOneByte(string.begin(), string.length() as u32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSearch<PatternChar, SubjectChar> {
    pub isolate_: *mut Isolate,
    // The pattern to search for.
    pub pattern_: base_Vector_d161b<PatternChar>,
    // Pointer to implementation of the search.
    pub strategy_:
        Option<unsafe fn(*mut StringSearch<PatternChar, SubjectChar>, base_Vector_d161b<SubjectChar>, i32) -> i32>,
    // Cache value of max(0, pattern_length() - kBMMaxShift)
    pub start_: i32,
}

impl StringSearch<u8, u8> {
    #[inline]
    pub unsafe fn internal_new_Isolate_ptr_Vector_const_u8_65b61(
        isolate: *mut Isolate,
        pattern: base_Vector_d161b<u8>,
    ) -> Self {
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
        let pattern_length = this.pattern_.length();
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

    #[inline]
    pub unsafe fn FailSearch(p1: *mut Self, p2: base_Vector_d161b<u8>, p3: i32) -> i32 { -1 }

    pub unsafe fn SingleCharSearch(search: *mut Self, subject: base_Vector_d161b<u8>, index: i32) -> i32 {
        let pattern_first_char = *(*search).pattern_.op_index(0);
        if size_of::<u8>() > size_of::<u8>() {
            if Self::exceedsOneByte(pattern_first_char) {
                return -1;
            }
        }
        FindFirstCharacter_u8_u8((*search).pattern_, subject, index)
    }

    // Simple linear search for short patterns. Never bails out.
    pub unsafe fn LinearSearch(search: *mut Self, subject: base_Vector_d161b<u8>, index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let pattern_length = pattern.length();
        let mut i = index;
        let n = subject.length().wrapping_sub(pattern_length);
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

    pub unsafe fn BoyerMooreSearch(search: *mut Self, subject: base_Vector_d161b<u8>, start_index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let subject_length = subject.length();
        let pattern_length = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(start_index, 0);
        rt::check!(_cmp, V8_Fatal, c"start_index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        // Only preprocess at most kBMMaxShift last characters of pattern.
        let start = (*search).start_;
        let bad_char_occurence = Self::bad_char_table(search);
        let good_suffix_shift = Self::good_suffix_shift_table(search);
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let mut index = start_index;
        // Continue search from i.
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j = pattern_length.wrapping_sub(1);
            let mut c: i32 = 0;
            while last_char as i32 != {
                c = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                c
            } {
                let mut shift = j.wrapping_sub(Self::CharOccurrence(bad_char_occurence, c as u8));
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
                let mut shift = j.wrapping_sub(bc_occ);
                if gs_shift > shift {
                    shift = gs_shift;
                }
                index = index.wrapping_add(shift);
            }
        }
        -1
    }

    pub unsafe fn BoyerMooreHorspoolSearch(search: *mut Self, subject: base_Vector_d161b<u8>, start_index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let subject_length = subject.length();
        let pattern_length = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(start_index, 0);
        rt::check!(_cmp, V8_Fatal, c"start_index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        let char_occurrences = Self::bad_char_table(search);
        let mut badness = pattern_length.wrapping_neg();
        // How bad we are doing without a good-suffix table.
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let last_char_shift =
            pattern_length.wrapping_sub(1).wrapping_sub(Self::CharOccurrence(char_occurrences, last_char));
        // Perform search
        let mut index = start_index;
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j = pattern_length.wrapping_sub(1);
            let mut subject_char: i32 = 0;
            while last_char as i32 != {
                subject_char = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                subject_char
            } {
                let bc_occ = Self::CharOccurrence(char_occurrences, subject_char as u8);
                let shift = j.wrapping_sub(bc_occ);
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
                    Self::internal_PopulateBoyerMooreTable_6baab(search);
                    (*search).strategy_ = Some(Self::BoyerMooreSearch);
                    return Self::BoyerMooreSearch(search, subject, index);
                }
            }
        }
        -1
    }

    // Simple linear search for short patterns, which bails out if the string
    // isn't found very early in the subject. Upgrades to BoyerMooreHorspool.
    pub unsafe fn InitialSearch(search: *mut Self, subject: base_Vector_d161b<u8>, index: i32) -> i32 {
        let pattern = (*search).pattern_;
        let pattern_length = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(index, 0);
        rt::check!(_cmp, V8_Fatal, c"index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        // Badness is a count of how much work we have done.  When we have
        // done enough work we decide it's probably worth switching to a better
        // algorithm.
        let mut badness: i32 = (-10i32).wrapping_sub(pattern_length << 2);
        // We know our pattern is at least 2 characters, we cache the first so
        // the common case of the first character not matching is faster.
        let mut i = index;
        let n = subject.length().wrapping_sub(pattern_length);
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
                Self::internal_PopulateBoyerMooreHorspoolTable_300f3(search);
                (*search).strategy_ = Some(Self::BoyerMooreHorspoolSearch);
                return Self::BoyerMooreHorspoolSearch(search, subject, i);
            }
            i = i.wrapping_add(1);
        }
        -1
    }
}

impl StringSearch<u8, u16> {
    #[inline]
    pub unsafe fn internal_new_Isolate_ptr_Vector_const_u8_6f7ab(
        isolate: *mut Isolate,
        pattern: base_Vector_d161b<u8>,
    ) -> Self {
        let mut this = Self {
            isolate_: isolate,
            pattern_: pattern,
            strategy_: None,
            start_: pattern.length().wrapping_sub(StringSearchBase::kBMMaxShift).max(0),
        };
        if size_of::<u8>() > size_of::<u16>() {
            if !StringSearchBase::IsOneByteString(this.pattern_) {
                this.strategy_ = Some(Self::FailSearch_StringSearch_u8_u16_ptr);
                return this;
            }
        }
        let pattern_length = this.pattern_.length();
        if pattern_length < StringSearchBase::kBMMinPatternLength {
            if pattern_length == 1 {
                this.strategy_ = Some(Self::SingleCharSearch_StringSearch_u8_u16_ptr);
                return this;
            }
            this.strategy_ = Some(Self::LinearSearch_StringSearch_u8_u16_ptr);
            return this;
        }
        this.strategy_ = Some(Self::InitialSearch_StringSearch_u8_u16_ptr);
        this
    }

    #[inline]
    pub unsafe fn FailSearch_StringSearch_u8_u16_ptr(p1: *mut Self, p2: base_Vector_d161b<u16>, p3: i32) -> i32 { -1 }

    pub unsafe fn SingleCharSearch_StringSearch_u8_u16_ptr(
        search: *mut Self,
        subject: base_Vector_d161b<u16>,
        index: i32,
    ) -> i32 {
        let pattern_first_char = *(*search).pattern_.op_index(0);
        if size_of::<u8>() > size_of::<u16>() {
            if Self::exceedsOneByte(pattern_first_char) {
                return -1;
            }
        }
        FindFirstCharacter_u8_u16((*search).pattern_, subject, index)
    }

    pub unsafe fn LinearSearch_StringSearch_u8_u16_ptr(
        search: *mut Self,
        subject: base_Vector_d161b<u16>,
        index: i32,
    ) -> i32 {
        let pattern = (*search).pattern_;
        let pattern_length = pattern.length();
        let mut i = index;
        let n = subject.length().wrapping_sub(pattern_length);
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

    pub unsafe fn BoyerMooreSearch_StringSearch_u8_u16_ptr(
        search: *mut Self,
        subject: base_Vector_d161b<u16>,
        start_index: i32,
    ) -> i32 {
        let pattern = (*search).pattern_;
        let subject_length = subject.length();
        let pattern_length = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(start_index, 0);
        rt::check!(_cmp, V8_Fatal, c"start_index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        // Only preprocess at most kBMMaxShift last characters of pattern.
        let start = (*search).start_;
        let bad_char_occurence = Self::bad_char_table(search);
        let good_suffix_shift = Self::good_suffix_shift_table(search);
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let mut index = start_index;
        // Continue search from i.
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j = pattern_length.wrapping_sub(1);
            let mut c: i32 = 0;
            while last_char as i32 != {
                c = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                c
            } {
                let mut shift = j.wrapping_sub(Self::CharOccurrence_u16(bad_char_occurence, c as u16));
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
                        .wrapping_sub(Self::CharOccurrence_u16(bad_char_occurence, last_char as u16)),
                );
            } else {
                let gs_shift = *good_suffix_shift.offset(j.wrapping_add(1) as isize);
                let bc_occ = Self::CharOccurrence_u16(bad_char_occurence, c as u16);
                let mut shift = j.wrapping_sub(bc_occ);
                if gs_shift > shift {
                    shift = gs_shift;
                }
                index = index.wrapping_add(shift);
            }
        }
        -1
    }

    pub unsafe fn BoyerMooreHorspoolSearch_StringSearch_u8_u16_ptr(
        search: *mut Self,
        subject: base_Vector_d161b<u16>,
        start_index: i32,
    ) -> i32 {
        let pattern = (*search).pattern_;
        let subject_length = subject.length();
        let pattern_length = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(start_index, 0);
        rt::check!(_cmp, V8_Fatal, c"start_index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        let char_occurrences = Self::bad_char_table(search);
        let mut badness = pattern_length.wrapping_neg();
        // How bad we are doing without a good-suffix table.
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let last_char_shift =
            pattern_length.wrapping_sub(1).wrapping_sub(Self::CharOccurrence_u16(char_occurrences, last_char as u16));
        // Perform search
        let mut index = start_index;
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j = pattern_length.wrapping_sub(1);
            let mut subject_char: i32 = 0;
            while last_char as i32 != {
                subject_char = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                subject_char
            } {
                let bc_occ = Self::CharOccurrence_u16(char_occurrences, subject_char as u16);
                let shift = j.wrapping_sub(bc_occ);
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
                    Self::internal_PopulateBoyerMooreTable_6baab(search);
                    (*search).strategy_ = Some(Self::BoyerMooreSearch_StringSearch_u8_u16_ptr);
                    return Self::BoyerMooreSearch_StringSearch_u8_u16_ptr(search, subject, index);
                }
            }
        }
        -1
    }

    pub unsafe fn InitialSearch_StringSearch_u8_u16_ptr(
        search: *mut Self,
        subject: base_Vector_d161b<u16>,
        index: i32,
    ) -> i32 {
        let pattern = (*search).pattern_;
        let pattern_length = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(index, 0);
        rt::check!(_cmp, V8_Fatal, c"index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        // Badness is a count of how much work we have done.  When we have
        // done enough work we decide it's probably worth switching to a better
        // algorithm.
        let mut badness: i32 = (-10i32).wrapping_sub(pattern_length << 2);
        // We know our pattern is at least 2 characters, we cache the first so
        // the common case of the first character not matching is faster.
        let mut i = index;
        let n = subject.length().wrapping_sub(pattern_length);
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
                Self::internal_PopulateBoyerMooreHorspoolTable_300f3(search);
                (*search).strategy_ = Some(Self::BoyerMooreHorspoolSearch_StringSearch_u8_u16_ptr);
                return Self::BoyerMooreHorspoolSearch_StringSearch_u8_u16_ptr(search, subject, i);
            }
            i = i.wrapping_add(1);
        }
        -1
    }
}

impl StringSearch<u16, u8> {
    #[inline]
    pub unsafe fn internal_new_Isolate_ptr_Vector_const_u16_12b32(
        isolate: *mut Isolate,
        pattern: base_Vector_d161b<u16>,
    ) -> Self {
        let mut this = Self {
            isolate_: isolate,
            pattern_: pattern,
            strategy_: None,
            start_: pattern.length().wrapping_sub(StringSearchBase::kBMMaxShift).max(0),
        };
        if size_of::<u16>() > size_of::<u8>() {
            if !StringSearchBase::IsOneByteString_Vector_const_u16(this.pattern_) {
                this.strategy_ = Some(Self::FailSearch_StringSearch_u16_u8_ptr);
                return this;
            }
        }
        let pattern_length = this.pattern_.length();
        if pattern_length < StringSearchBase::kBMMinPatternLength {
            if pattern_length == 1 {
                this.strategy_ = Some(Self::SingleCharSearch_StringSearch_u16_u8_ptr);
                return this;
            }
            this.strategy_ = Some(Self::LinearSearch_StringSearch_u16_u8_ptr);
            return this;
        }
        this.strategy_ = Some(Self::InitialSearch_StringSearch_u16_u8_ptr);
        this
    }

    #[inline]
    pub unsafe fn FailSearch_StringSearch_u16_u8_ptr(p1: *mut Self, p2: base_Vector_d161b<u8>, p3: i32) -> i32 { -1 }

    pub unsafe fn SingleCharSearch_StringSearch_u16_u8_ptr(
        search: *mut Self,
        subject: base_Vector_d161b<u8>,
        index: i32,
    ) -> i32 {
        let pattern_first_char = *(*search).pattern_.op_index(0);
        if size_of::<u16>() > size_of::<u8>() {
            if Self::exceedsOneByte_u16(pattern_first_char) {
                return -1;
            }
        }
        FindFirstCharacter_u16_u8((*search).pattern_, subject, index)
    }

    pub unsafe fn LinearSearch_StringSearch_u16_u8_ptr(
        search: *mut Self,
        subject: base_Vector_d161b<u8>,
        index: i32,
    ) -> i32 {
        let pattern = (*search).pattern_;
        let pattern_length = pattern.length();
        let mut i = index;
        let n = subject.length().wrapping_sub(pattern_length);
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

    pub unsafe fn BoyerMooreSearch_StringSearch_u16_u8_ptr(
        search: *mut Self,
        subject: base_Vector_d161b<u8>,
        start_index: i32,
    ) -> i32 {
        let pattern = (*search).pattern_;
        let subject_length = subject.length();
        let pattern_length = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(start_index, 0);
        rt::check!(_cmp, V8_Fatal, c"start_index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        // Only preprocess at most kBMMaxShift last characters of pattern.
        let start = (*search).start_;
        let bad_char_occurence = Self::bad_char_table(search);
        let good_suffix_shift = Self::good_suffix_shift_table(search);
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let mut index = start_index;
        // Continue search from i.
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j = pattern_length.wrapping_sub(1);
            let mut c: i32 = 0;
            while last_char as i32 != {
                c = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                c
            } {
                let mut shift = j.wrapping_sub(Self::CharOccurrence(bad_char_occurence, c as u8));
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
                let mut shift = j.wrapping_sub(bc_occ);
                if gs_shift > shift {
                    shift = gs_shift;
                }
                index = index.wrapping_add(shift);
            }
        }
        -1
    }

    pub unsafe fn BoyerMooreHorspoolSearch_StringSearch_u16_u8_ptr(
        search: *mut Self,
        subject: base_Vector_d161b<u8>,
        start_index: i32,
    ) -> i32 {
        let pattern = (*search).pattern_;
        let subject_length = subject.length();
        let pattern_length = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(start_index, 0);
        rt::check!(_cmp, V8_Fatal, c"start_index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        let char_occurrences = Self::bad_char_table(search);
        let mut badness = pattern_length.wrapping_neg();
        // How bad we are doing without a good-suffix table.
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let last_char_shift =
            pattern_length.wrapping_sub(1).wrapping_sub(Self::CharOccurrence(char_occurrences, last_char as u8));
        // Perform search
        let mut index = start_index;
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j = pattern_length.wrapping_sub(1);
            let mut subject_char: i32 = 0;
            while last_char as i32 != {
                subject_char = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                subject_char
            } {
                let bc_occ = Self::CharOccurrence(char_occurrences, subject_char as u8);
                let shift = j.wrapping_sub(bc_occ);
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
                    Self::internal_PopulateBoyerMooreTable_6dd23(search);
                    (*search).strategy_ = Some(Self::BoyerMooreSearch_StringSearch_u16_u8_ptr);
                    return Self::BoyerMooreSearch_StringSearch_u16_u8_ptr(search, subject, index);
                }
            }
        }
        -1
    }

    pub unsafe fn InitialSearch_StringSearch_u16_u8_ptr(
        search: *mut Self,
        subject: base_Vector_d161b<u8>,
        index: i32,
    ) -> i32 {
        let pattern = (*search).pattern_;
        let pattern_length = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(index, 0);
        rt::check!(_cmp, V8_Fatal, c"index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        // Badness is a count of how much work we have done.  When we have
        // done enough work we decide it's probably worth switching to a better
        // algorithm.
        let mut badness: i32 = (-10i32).wrapping_sub(pattern_length << 2);
        // We know our pattern is at least 2 characters, we cache the first so
        // the common case of the first character not matching is faster.
        let mut i = index;
        let n = subject.length().wrapping_sub(pattern_length);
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
                Self::internal_PopulateBoyerMooreHorspoolTable_d3547(search);
                (*search).strategy_ = Some(Self::BoyerMooreHorspoolSearch_StringSearch_u16_u8_ptr);
                return Self::BoyerMooreHorspoolSearch_StringSearch_u16_u8_ptr(search, subject, i);
            }
            i = i.wrapping_add(1);
        }
        -1
    }
}

impl StringSearch<u16, u16> {
    #[inline]
    pub unsafe fn internal_new_Isolate_ptr_Vector_const_u16_054a8(
        isolate: *mut Isolate,
        pattern: base_Vector_d161b<u16>,
    ) -> Self {
        let mut this = Self {
            isolate_: isolate,
            pattern_: pattern,
            strategy_: None,
            start_: pattern.length().wrapping_sub(StringSearchBase::kBMMaxShift).max(0),
        };
        if size_of::<u16>() > size_of::<u16>() {
            if !StringSearchBase::IsOneByteString_Vector_const_u16(this.pattern_) {
                this.strategy_ = Some(Self::FailSearch_StringSearch_u16_u16_ptr);
                return this;
            }
        }
        let pattern_length = this.pattern_.length();
        if pattern_length < StringSearchBase::kBMMinPatternLength {
            if pattern_length == 1 {
                this.strategy_ = Some(Self::SingleCharSearch_StringSearch_u16_u16_ptr);
                return this;
            }
            this.strategy_ = Some(Self::LinearSearch_StringSearch_u16_u16_ptr);
            return this;
        }
        this.strategy_ = Some(Self::InitialSearch_StringSearch_u16_u16_ptr);
        this
    }

    #[inline]
    pub unsafe fn FailSearch_StringSearch_u16_u16_ptr(p1: *mut Self, p2: base_Vector_d161b<u16>, p3: i32) -> i32 { -1 }

    pub unsafe fn SingleCharSearch_StringSearch_u16_u16_ptr(
        search: *mut Self,
        subject: base_Vector_d161b<u16>,
        index: i32,
    ) -> i32 {
        let pattern_first_char = *(*search).pattern_.op_index(0);
        if size_of::<u16>() > size_of::<u16>() {
            if Self::exceedsOneByte_u16(pattern_first_char) {
                return -1;
            }
        }
        FindFirstCharacter_u16_u16((*search).pattern_, subject, index)
    }

    pub unsafe fn LinearSearch_StringSearch_u16_u16_ptr(
        search: *mut Self,
        subject: base_Vector_d161b<u16>,
        index: i32,
    ) -> i32 {
        let pattern = (*search).pattern_;
        let pattern_length = pattern.length();
        let mut i = index;
        let n = subject.length().wrapping_sub(pattern_length);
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

    pub unsafe fn BoyerMooreSearch_StringSearch_u16_u16_ptr(
        search: *mut Self,
        subject: base_Vector_d161b<u16>,
        start_index: i32,
    ) -> i32 {
        let pattern = (*search).pattern_;
        let subject_length = subject.length();
        let pattern_length = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(start_index, 0);
        rt::check!(_cmp, V8_Fatal, c"start_index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        // Only preprocess at most kBMMaxShift last characters of pattern.
        let start = (*search).start_;
        let bad_char_occurence = Self::bad_char_table(search);
        let good_suffix_shift = Self::good_suffix_shift_table(search);
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let mut index = start_index;
        // Continue search from i.
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j = pattern_length.wrapping_sub(1);
            let mut c: i32 = 0;
            while last_char as i32 != {
                c = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                c
            } {
                let mut shift = j.wrapping_sub(Self::CharOccurrence_u16(bad_char_occurence, c as u16));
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
                        .wrapping_sub(Self::CharOccurrence_u16(bad_char_occurence, last_char)),
                );
            } else {
                let gs_shift = *good_suffix_shift.offset(j.wrapping_add(1) as isize);
                let bc_occ = Self::CharOccurrence_u16(bad_char_occurence, c as u16);
                let mut shift = j.wrapping_sub(bc_occ);
                if gs_shift > shift {
                    shift = gs_shift;
                }
                index = index.wrapping_add(shift);
            }
        }
        -1
    }

    pub unsafe fn BoyerMooreHorspoolSearch_StringSearch_u16_u16_ptr(
        search: *mut Self,
        subject: base_Vector_d161b<u16>,
        start_index: i32,
    ) -> i32 {
        let pattern = (*search).pattern_;
        let subject_length = subject.length();
        let pattern_length = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(start_index, 0);
        rt::check!(_cmp, V8_Fatal, c"start_index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        let char_occurrences = Self::bad_char_table(search);
        let mut badness = pattern_length.wrapping_neg();
        // How bad we are doing without a good-suffix table.
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let last_char_shift =
            pattern_length.wrapping_sub(1).wrapping_sub(Self::CharOccurrence_u16(char_occurrences, last_char));
        // Perform search
        let mut index = start_index;
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j = pattern_length.wrapping_sub(1);
            let mut subject_char: i32 = 0;
            while last_char as i32 != {
                subject_char = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                subject_char
            } {
                let bc_occ = Self::CharOccurrence_u16(char_occurrences, subject_char as u16);
                let shift = j.wrapping_sub(bc_occ);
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
                    Self::internal_PopulateBoyerMooreTable_6dd23(search);
                    (*search).strategy_ = Some(Self::BoyerMooreSearch_StringSearch_u16_u16_ptr);
                    return Self::BoyerMooreSearch_StringSearch_u16_u16_ptr(search, subject, index);
                }
            }
        }
        -1
    }

    pub unsafe fn InitialSearch_StringSearch_u16_u16_ptr(
        search: *mut Self,
        subject: base_Vector_d161b<u16>,
        index: i32,
    ) -> i32 {
        let pattern = (*search).pattern_;
        let pattern_length = pattern.length();
        let _cmp = CmpGEImpl_i32_i32(index, 0);
        rt::check!(_cmp, V8_Fatal, c"index >= 0");
        let _cmp = CmpGEImpl_i32_i32(pattern_length, StringSearchBase::kBMMinPatternLength);
        rt::check!(_cmp, V8_Fatal, c"pattern_length >= kBMMinPatternLength");
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        // Badness is a count of how much work we have done.  When we have
        // done enough work we decide it's probably worth switching to a better
        // algorithm.
        let mut badness: i32 = (-10i32).wrapping_sub(pattern_length << 2);
        // We know our pattern is at least 2 characters, we cache the first so
        // the common case of the first character not matching is faster.
        let mut i = index;
        let n = subject.length().wrapping_sub(pattern_length);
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
                Self::internal_PopulateBoyerMooreHorspoolTable_d3547(search);
                (*search).strategy_ = Some(Self::BoyerMooreHorspoolSearch_StringSearch_u16_u16_ptr);
                return Self::BoyerMooreHorspoolSearch_StringSearch_u16_u16_ptr(search, subject, i);
            }
            i = i.wrapping_add(1);
        }
        -1
    }
}

impl<PatternChar: Copy, SubjectChar: Copy> StringSearch<PatternChar, SubjectChar> {
    #[inline]
    pub unsafe fn Search(this: *mut Self, subject: base_Vector_d161b<SubjectChar>, index: i32) -> i32 {
        rt::known((*this).strategy_)(this, subject, index)
    }

    #[inline]
    pub unsafe fn AlphabetSize() -> i32 {
        if size_of::<PatternChar>() == 1 {
            // Latin1 needle.
            StringSearchBase::kLatin1AlphabetSize
        } else {
            // UC16 needle.
            StringSearchBase::kUC16AlphabetSize
        }
    }

    #[inline]
    pub unsafe fn exceedsOneByte(c: u8) -> bool { false }

    #[inline]
    pub unsafe fn exceedsOneByte_u16(c: u16) -> bool { c as u32 > String_::kMaxOneByteCharCodeU }

    // Store for the BoyerMoore(Horspool) bad char shift table.
    // Return a table covering the last kBMMaxShift+1 positions of
    // pattern.
    #[inline]
    pub unsafe fn bad_char_table(this: *mut Self) -> *mut i32 { Isolate::bad_char_shift_table((*this).isolate_) }

    // Store for the BoyerMoore good suffix shift table.
    #[inline]
    pub unsafe fn good_suffix_shift_table(this: *mut Self) -> *mut i32 {
        // Return biased pointer that maps the range  [start_..pattern_.length()
        // to the kGoodSuffixShiftTable array.
        Isolate::good_suffix_shift_table((*this).isolate_).offset(((*this).start_ as isize).wrapping_neg())
    }

    // Table used temporarily while building the BoyerMoore good suffix
    // shift table.
    #[inline]
    pub unsafe fn suffix_table(this: *mut Self) -> *mut i32 {
        // Return biased pointer that maps the range  [start_..pattern_.length()
        // to the kSuffixTable array.
        Isolate::suffix_table((*this).isolate_).offset(((*this).start_ as isize).wrapping_neg())
    }
}

impl<PatternChar: Copy> StringSearch<PatternChar, u8> {
    #[inline]
    pub unsafe fn CharOccurrence(bad_char_occurrence: *mut i32, char_code: u8) -> i32 {
        if size_of::<u8>() == 1 {
            return *bad_char_occurrence.offset(char_code as isize);
        }
        if size_of::<PatternChar>() == 1 {
            if Self::exceedsOneByte(char_code) {
                return -1;
            }
            return *bad_char_occurrence.offset(char_code as isize);
        }
        // Both pattern and subject are UC16. Reduce character to equivalence
        // class.
        let equiv_class = char_code as i32 % StringSearchBase::kUC16AlphabetSize;
        *bad_char_occurrence.offset(equiv_class as isize)
    }
}

impl<PatternChar: Copy> StringSearch<PatternChar, u16> {
    #[inline]
    pub unsafe fn CharOccurrence_u16(bad_char_occurrence: *mut i32, char_code: u16) -> i32 {
        if size_of::<u16>() == 1 {
            return *bad_char_occurrence.offset(char_code as isize);
        }
        if size_of::<PatternChar>() == 1 {
            if Self::exceedsOneByte_u16(char_code) {
                return -1;
            }
            return *bad_char_occurrence.offset(char_code as isize);
        }
        // Both pattern and subject are UC16. Reduce character to equivalence
        // class.
        let equiv_class = char_code as i32 % StringSearchBase::kUC16AlphabetSize;
        *bad_char_occurrence.offset(equiv_class as isize)
    }
}

#[inline]
pub unsafe fn AlignDown<T: Copy>(value: *const T, alignment: usize) -> *const T {
    (value as usize & !alignment.wrapping_sub(1)) as *const T
}

#[inline]
pub unsafe fn GetHighestValueByte(character: u16) -> u8 {
    ((character & 0xFF) as u8).max((character as i32 >> 8) as u8)
}

#[inline]
pub unsafe fn FindFirstCharacter_u8_u8(
    pattern: base_Vector_d161b<u8>,
    subject: base_Vector_d161b<u8>,
    index: i32,
) -> i32 {
    let pattern_first_char = *pattern.op_index(0);
    let max_n = subject.length().wrapping_sub(pattern.length()).wrapping_add(1);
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
    let search_byte = pattern_first_char;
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
        char_pos = AlignDown::<u8>(char_pos, size_of::<u8>());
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
pub unsafe fn FindFirstCharacter_u8_u16(
    pattern: base_Vector_d161b<u8>,
    subject: base_Vector_d161b<u16>,
    index: i32,
) -> i32 {
    let pattern_first_char = *pattern.op_index(0);
    let max_n = subject.length().wrapping_sub(pattern.length()).wrapping_add(1);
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
    let search_byte = pattern_first_char;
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
        char_pos = AlignDown::<u16>(char_pos, size_of::<u16>());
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
pub unsafe fn FindFirstCharacter_u16_u8(
    pattern: base_Vector_d161b<u16>,
    subject: base_Vector_d161b<u8>,
    index: i32,
) -> i32 {
    let pattern_first_char = *pattern.op_index(0);
    let max_n = subject.length().wrapping_sub(pattern.length()).wrapping_add(1);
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
        char_pos = AlignDown::<u8>(char_pos, size_of::<u8>());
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
pub unsafe fn FindFirstCharacter_u16_u16(
    pattern: base_Vector_d161b<u16>,
    subject: base_Vector_d161b<u16>,
    index: i32,
) -> i32 {
    let pattern_first_char = *pattern.op_index(0);
    let max_n = subject.length().wrapping_sub(pattern.length()).wrapping_add(1);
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
        char_pos = AlignDown::<u16>(char_pos, size_of::<u16>());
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

impl<SubjectChar: Copy> StringSearch<u8, SubjectChar> {
    pub unsafe fn internal_PopulateBoyerMooreTable_6baab(this: *mut Self) {
        let pattern_length = (*this).pattern_.length();
        let pattern = (*this).pattern_.data();
        // Only look at the last kBMMaxShift characters of pattern (from start_
        // to pattern_length).
        let start = (*this).start_;
        let _cmp = CmpGEImpl_i32_i32(start, 0);
        rt::check!(_cmp, V8_Fatal, c"start >= 0");
        let length = pattern_length.wrapping_sub(start);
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
        let mut suffix = pattern_length.wrapping_add(1);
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

    pub unsafe fn internal_PopulateBoyerMooreHorspoolTable_300f3(this: *mut Self) {
        let pattern_length = (*this).pattern_.length();
        let pattern = (*this).pattern_.data();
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

impl<SubjectChar: Copy> StringSearch<u16, SubjectChar> {
    pub unsafe fn internal_PopulateBoyerMooreTable_6dd23(this: *mut Self) {
        let pattern_length = (*this).pattern_.length();
        let pattern = (*this).pattern_.data();
        // Only look at the last kBMMaxShift characters of pattern (from start_
        // to pattern_length).
        let start = (*this).start_;
        let _cmp = CmpGEImpl_i32_i32(start, 0);
        rt::check!(_cmp, V8_Fatal, c"start >= 0");
        let length = pattern_length.wrapping_sub(start);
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
        let mut suffix = pattern_length.wrapping_add(1);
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

    pub unsafe fn internal_PopulateBoyerMooreHorspoolTable_d3547(this: *mut Self) {
        let pattern_length = (*this).pattern_.length();
        let pattern = (*this).pattern_.data();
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

// Perform a a single stand-alone search.
// If searching multiple times for the same pattern, a search
// object should be constructed once and the Search function then called
// for each search.
pub unsafe fn SearchString_u8_u8(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u8>,
    pattern: base_Vector_d161b<u8>,
    start_index: i32,
) -> i32 {
    let mut search = StringSearch::<u8, u8>::internal_new_Isolate_ptr_Vector_const_u8_65b61(isolate, pattern);
    StringSearch::<u8, u8>::Search(&raw mut search, subject, start_index)
}

pub unsafe fn SearchString_u8_u16(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u8>,
    pattern: base_Vector_d161b<u16>,
    start_index: i32,
) -> i32 {
    let mut search = StringSearch::<u16, u8>::internal_new_Isolate_ptr_Vector_const_u16_12b32(isolate, pattern);
    StringSearch::<u16, u8>::Search(&raw mut search, subject, start_index)
}

pub unsafe fn SearchString_u16_u8(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u16>,
    pattern: base_Vector_d161b<u8>,
    start_index: i32,
) -> i32 {
    let mut search = StringSearch::<u8, u16>::internal_new_Isolate_ptr_Vector_const_u8_6f7ab(isolate, pattern);
    StringSearch::<u8, u16>::Search(&raw mut search, subject, start_index)
}

pub unsafe fn SearchString_u16_u16(
    isolate: *mut Isolate,
    subject: base_Vector_d161b<u16>,
    pattern: base_Vector_d161b<u16>,
    start_index: i32,
) -> i32 {
    let mut search = StringSearch::<u16, u16>::internal_new_Isolate_ptr_Vector_const_u16_054a8(isolate, pattern);
    StringSearch::<u16, u16>::Search(&raw mut search, subject, start_index)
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
    let subject = base_Vector_d161b::<u8>::new_T_usize(subject_ptr, subject_length as usize);
    let pattern = base_Vector_d161b::<u8>::new_T_usize(pattern_ptr, pattern_length as usize);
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
    let subject = base_Vector_d161b::<u8>::new_T_usize(subject_ptr, subject_length as usize);
    let pattern = base_Vector_d161b::<u16>::new_T_usize(pattern_ptr, pattern_length as usize);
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
    let subject = base_Vector_d161b::<u16>::new_T_usize(subject_ptr, subject_length as usize);
    let pattern = base_Vector_d161b::<u8>::new_T_usize(pattern_ptr, pattern_length as usize);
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
    let subject = base_Vector_d161b::<u16>::new_T_usize(subject_ptr, subject_length as usize);
    let pattern = base_Vector_d161b::<u16>::new_T_usize(pattern_ptr, pattern_length as usize);
    SearchString_u16_u16(isolate, subject, pattern, start_index) as isize
}
