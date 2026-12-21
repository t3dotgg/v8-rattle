// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/string-search.h

use crate::src::base::logging::{check_7, check_ge};
use crate::src::base::vector::Vector;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::string::String;
use crate::src::regexp::regexp::{FindFirstCharacter, New};
use rt::{Place as _, Ptr, Text as _};

// ---------------------------------------------------------------------
// String Search object.
// ---------------------------------------------------------------------

/// Class holding constants and methods that apply to all string search variants,
/// independently of subject and pattern char size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSearchBase {
    pub _empty: u8,
}

impl StringSearchBase {
    /// Cap on the maximal shift in the Boyer-Moore implementation. By setting a
    /// limit, we can fix the size of tables. For a needle longer than this limit,
    /// search will not be optimal, since we only build tables for a suffix
    /// of the string, but it is a safe approximation.
    pub const BM_MAX_SHIFT: i32 = Isolate::BM_MAX_SHIFT;

    /// Reduce alphabet to this size.
    /// One of the tables used by Boyer-Moore and Boyer-Moore-Horspool has size
    /// proportional to the input alphabet. We reduce the alphabet size by
    /// equating input characters modulo a smaller alphabet size. This gives
    /// a potentially less efficient searching, but is a safe approximation.
    /// For needles using only characters in the same Unicode 256-code point page,
    /// there is no search speed degradation.
    pub const LATIN1_ALPHABET_SIZE: i32 = 256;

    pub const UC16_ALPHABET_SIZE: i32 = Isolate::UC16_ALPHABET_SIZE;

    /// Bad-char shift table stored in the state. It's length is the alphabet size.
    /// For patterns below this length, the skip length of Boyer-Moore is too short
    /// to compensate for the algorithmic overhead compared to simple brute force.
    pub const BM_MIN_PATTERN_LENGTH: i32 = 7;

    #[inline]
    pub unsafe fn is_one_byte_string(string: Vector<u8>) -> bool { true }

    #[inline]
    pub unsafe fn is_one_byte_string_u16(string: Vector<u16>) -> bool {
        String::is_one_byte(string.begin(), string.length() as u32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSearch<PatternChar, SubjectChar> {
    pub isolate: Ptr<Isolate>,
    /// The pattern to search for.
    pub pattern: Vector<PatternChar>,
    /// Pointer to implementation of the search.
    pub strategy: Option<unsafe fn(*mut StringSearch<PatternChar, SubjectChar>, Vector<SubjectChar>, i32) -> i32>,
    /// Cache value of max(0, pattern_length() - BM_MAX_SHIFT)
    pub start: i32,
}

impl StringSearch<u8, u8> {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, pattern: Vector<u8>) -> Self {
        let mut this = Self {
            isolate,
            pattern,
            strategy: None,
            start: pattern.length().wrapping_sub(StringSearchBase::BM_MAX_SHIFT).max(0),
        };
        if size_of::<u8>() > size_of::<u8>() {
            if !StringSearchBase::is_one_byte_string(this.pattern) {
                this.strategy = Some(Self::fail_search_plain);
                return this;
            }
        }
        let pattern_length = this.pattern.length();
        if pattern_length < StringSearchBase::BM_MIN_PATTERN_LENGTH {
            if pattern_length == 1 {
                this.strategy = Some(Self::single_char_search_plain);
                return this;
            }
            this.strategy = Some(Self::linear_search);
            return this;
        }
        this.strategy = Some(Self::initial_search);
        this
    }

    pub unsafe fn fail_search_plain(p0: *mut Self, p1: Vector<u8>, p2: i32) -> i32 {
        Self::fail_search(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn single_char_search_plain(p0: *mut Self, p1: Vector<u8>, p2: i32) -> i32 {
        Self::single_char_search(Ptr::new(p0), p1, p2)
    }

    // Simple linear search for short patterns. Never bails out.
    pub unsafe fn linear_search(search: *mut Self, subject: Vector<u8>, index: i32) -> i32 {
        let pattern = Vector::<u8>::begin_raw((*search).pattern);
        let length = Vector::<u8>::size_raw((*search).pattern) as i32;
        let places = (Vector::<u8>::size_raw(subject) as i32).wrapping_sub(length).wrapping_add(1).wrapping_sub(index);
        if places <= 0 {
            return -1;
        }
        let text = Vector::<u8>::begin_raw(subject).add(index as usize);
        let (first, last) = (*pattern as u8, *pattern.add(length.wrapping_sub(1) as usize) as u8);
        match find_pattern(text, places as usize, pattern, length as usize, first, last, Endless) {
            Ok(found) if found != NOWHERE => index.wrapping_add(found as i32),
            _ => -1,
        }
    }

    pub unsafe fn boyer_moore_search_plain(p0: *mut Self, p1: Vector<u8>, p2: i32) -> i32 {
        Self::boyer_moore_search(Ptr::new(p0), p1, p2)
    }

    // ---------------------------------------------------------------------
    // Boyer-Moore string search
    // ---------------------------------------------------------------------

    pub unsafe fn boyer_moore_search(search: Ptr<Self>, subject: Vector<u8>, start_index: i32) -> i32 {
        let pattern = search.pattern;
        let subject_length = subject.length();
        let pattern_length = pattern.length();
        check_ge!(start_index, 0, c"start_index >= 0");
        check_ge!(pattern_length);
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        // Only preprocess at most BM_MAX_SHIFT last characters of pattern.
        let start = search.start;
        let bad_char_occurence = search.bad_char_table();
        let good_suffix_shift = search.good_suffix_shift_table();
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
                let mut shift = j.wrapping_sub(Self::char_occurrence(bad_char_occurence, c as u8));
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
                j -= 1;
            }
            if j < 0 {
                return index;
            } else if j < start {
                // we have matched more than our tables allow us to be smart about.
                // Fall back on BMH shift.
                index = index.wrapping_add(
                    pattern_length.wrapping_sub(1).wrapping_sub(Self::char_occurrence(bad_char_occurence, last_char)),
                );
            } else {
                let gs_shift = *good_suffix_shift.offset(j.wrapping_add(1) as isize);
                let bc_occ = Self::char_occurrence(bad_char_occurence, c as u8);
                let mut shift = j.wrapping_sub(bc_occ);
                if gs_shift > shift {
                    shift = gs_shift;
                }
                index = index.wrapping_add(shift);
            }
        }
        -1
    }

    pub unsafe fn boyer_moore_horspool_search_raw(p0: *mut Self, p1: Vector<u8>, p2: i32) -> i32 {
        Self::boyer_moore_horspool_search(Ptr::new(p0), p1, p2)
    }

    // ---------------------------------------------------------------------
    // Boyer-Moore-Horspool string search.
    // ---------------------------------------------------------------------

    pub unsafe fn boyer_moore_horspool_search(search: Ptr<Self>, subject: Vector<u8>, start_index: i32) -> i32 {
        let pattern = search.pattern;
        let subject_length = subject.length();
        let pattern_length = pattern.length();
        check_ge!(start_index, 0, c"start_index >= 0");
        check_ge!(pattern_length);
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        let char_occurrences = search.bad_char_table();
        let mut badness = pattern_length.wrapping_neg();
        // How bad we are doing without a good-suffix table.
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let last_char_shift =
            pattern_length.wrapping_sub(1).wrapping_sub(Self::char_occurrence(char_occurrences, last_char));
        // Perform search
        let mut index = start_index; // No matches found prior to this index.
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j = pattern_length.wrapping_sub(1);
            let mut subject_char: i32 = 0;
            while last_char as i32 != {
                subject_char = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                subject_char
            } {
                let bc_occ = Self::char_occurrence(char_occurrences, subject_char as u8);
                let shift = j.wrapping_sub(bc_occ);
                index = index.wrapping_add(shift);
                badness = badness.wrapping_add(1i32.wrapping_sub(shift)); // at most zero, so badness cannot increase.
                if index > subject_length.wrapping_sub(pattern_length) {
                    return -1;
                }
            }
            j = j.wrapping_sub(1);
            while j >= 0 && *pattern_data.offset(j as isize) == *subject_data.offset(index.wrapping_add(j) as isize) {
                j -= 1;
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
                    search.populate_boyer_moore_table();
                    search.m().strategy = Some(Self::boyer_moore_search_plain);
                    return Self::boyer_moore_search(search, subject, index);
                }
            }
        }
        -1
    }

    // Linear search, which bails out if there are many places where the pattern
    // could be and isn't. Upgrades to BoyerMooreHorspool.
    pub unsafe fn initial_search(search: *mut Self, subject: Vector<u8>, index: i32) -> i32 {
        let pattern = Vector::<u8>::begin_raw((*search).pattern);
        let length = Vector::<u8>::size_raw((*search).pattern) as i32;
        check_7!(index >= 0, c"index >= 0");
        check_7!(length >= StringSearchBase::BM_MIN_PATTERN_LENGTH, c"pattern_length >= kBMMinPatternLength");
        let places = (Vector::<u8>::size_raw(subject) as i32).wrapping_sub(length).wrapping_add(1).wrapping_sub(index);
        if places <= 0 {
            return -1;
        }
        let text = Vector::<u8>::begin_raw(subject).add(index as usize);
        let (first, last) = (*pattern as u8, *pattern.add(length.wrapping_sub(1) as usize) as u8);
        match find_pattern(text, places as usize, pattern, length as usize, first, last, Limited { cost: 0 }) {
            Ok(found) => {
                if found == NOWHERE {
                    -1
                } else {
                    index.wrapping_add(found as i32)
                }
            }
            Err(at) => {
                Self::populate_boyer_moore_horspool_table_raw(search);
                (*search).strategy = Some(Self::boyer_moore_horspool_search_raw);
                Self::boyer_moore_horspool_search_raw(search, subject, index.wrapping_add(at as i32))
            }
        }
    }
}

impl StringSearch<u8, u16> {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, pattern: Vector<u8>) -> Self {
        let mut this = Self {
            isolate,
            pattern,
            strategy: None,
            start: pattern.length().wrapping_sub(StringSearchBase::BM_MAX_SHIFT).max(0),
        };
        if size_of::<u8>() > size_of::<u16>() {
            if !StringSearchBase::is_one_byte_string(this.pattern) {
                this.strategy = Some(Self::fail_search_plain);
                return this;
            }
        }
        let pattern_length = this.pattern.length();
        if pattern_length < StringSearchBase::BM_MIN_PATTERN_LENGTH {
            if pattern_length == 1 {
                this.strategy = Some(Self::single_char_search_plain);
                return this;
            }
            this.strategy = Some(Self::linear_search);
            return this;
        }
        this.strategy = Some(Self::initial_search);
        this
    }

    pub unsafe fn fail_search_plain(p0: *mut Self, p1: Vector<u16>, p2: i32) -> i32 {
        Self::fail_search(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn single_char_search_plain(p0: *mut Self, p1: Vector<u16>, p2: i32) -> i32 {
        Self::single_char_search(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn linear_search(search: *mut Self, subject: Vector<u16>, index: i32) -> i32 {
        let pattern = Vector::<u8>::begin_raw((*search).pattern);
        let length = Vector::<u8>::size_raw((*search).pattern) as i32;
        let places = (Vector::<u16>::size_raw(subject) as i32).wrapping_sub(length).wrapping_add(1).wrapping_sub(index);
        if places <= 0 {
            return -1;
        }
        let text = Vector::<u16>::begin_raw(subject).add(index as usize);
        let (first, last) = (*pattern as u16, *pattern.add(length.wrapping_sub(1) as usize) as u16);
        match find_pattern(text, places as usize, pattern, length as usize, first, last, Endless) {
            Ok(found) if found != NOWHERE => index.wrapping_add(found as i32),
            _ => -1,
        }
    }

    pub unsafe fn boyer_moore_search_plain(p0: *mut Self, p1: Vector<u16>, p2: i32) -> i32 {
        Self::boyer_moore_search(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn boyer_moore_search(search: Ptr<Self>, subject: Vector<u16>, start_index: i32) -> i32 {
        let pattern = search.pattern;
        let subject_length = subject.length();
        let pattern_length = pattern.length();
        check_ge!(start_index, 0, c"start_index >= 0");
        check_ge!(pattern_length);
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        // Only preprocess at most BM_MAX_SHIFT last characters of pattern.
        let start = search.start;
        let bad_char_occurence = search.bad_char_table();
        let good_suffix_shift = search.good_suffix_shift_table();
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
                let mut shift = j.wrapping_sub(Self::char_occurrence(bad_char_occurence, c as u16));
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
                j -= 1;
            }
            if j < 0 {
                return index;
            } else if j < start {
                // we have matched more than our tables allow us to be smart about.
                // Fall back on BMH shift.
                index = index.wrapping_add(
                    pattern_length
                        .wrapping_sub(1)
                        .wrapping_sub(Self::char_occurrence(bad_char_occurence, last_char as u16)),
                );
            } else {
                let gs_shift = *good_suffix_shift.offset(j.wrapping_add(1) as isize);
                let bc_occ = Self::char_occurrence(bad_char_occurence, c as u16);
                let mut shift = j.wrapping_sub(bc_occ);
                if gs_shift > shift {
                    shift = gs_shift;
                }
                index = index.wrapping_add(shift);
            }
        }
        -1
    }

    pub unsafe fn boyer_moore_horspool_search_raw(p0: *mut Self, p1: Vector<u16>, p2: i32) -> i32 {
        Self::boyer_moore_horspool_search(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn boyer_moore_horspool_search(search: Ptr<Self>, subject: Vector<u16>, start_index: i32) -> i32 {
        let pattern = search.pattern;
        let subject_length = subject.length();
        let pattern_length = pattern.length();
        check_ge!(start_index, 0, c"start_index >= 0");
        check_ge!(pattern_length);
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        let char_occurrences = search.bad_char_table();
        let mut badness = pattern_length.wrapping_neg();
        // How bad we are doing without a good-suffix table.
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let last_char_shift =
            pattern_length.wrapping_sub(1).wrapping_sub(Self::char_occurrence(char_occurrences, last_char as u16));
        // Perform search
        let mut index = start_index; // No matches found prior to this index.
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j = pattern_length.wrapping_sub(1);
            let mut subject_char: i32 = 0;
            while last_char as i32 != {
                subject_char = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                subject_char
            } {
                let bc_occ = Self::char_occurrence(char_occurrences, subject_char as u16);
                let shift = j.wrapping_sub(bc_occ);
                index = index.wrapping_add(shift);
                badness = badness.wrapping_add(1i32.wrapping_sub(shift)); // at most zero, so badness cannot increase.
                if index > subject_length.wrapping_sub(pattern_length) {
                    return -1;
                }
            }
            j = j.wrapping_sub(1);
            while j >= 0
                && *pattern_data.offset(j as isize) as i32
                    == *subject_data.offset(index.wrapping_add(j) as isize) as i32
            {
                j -= 1;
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
                    search.populate_boyer_moore_table();
                    search.m().strategy = Some(Self::boyer_moore_search_plain);
                    return Self::boyer_moore_search(search, subject, index);
                }
            }
        }
        -1
    }

    pub unsafe fn initial_search(search: *mut Self, subject: Vector<u16>, index: i32) -> i32 {
        let pattern = Vector::<u8>::begin_raw((*search).pattern);
        let length = Vector::<u8>::size_raw((*search).pattern) as i32;
        check_7!(index >= 0, c"index >= 0");
        check_7!(length >= StringSearchBase::BM_MIN_PATTERN_LENGTH, c"pattern_length >= kBMMinPatternLength");
        let places = (Vector::<u16>::size_raw(subject) as i32).wrapping_sub(length).wrapping_add(1).wrapping_sub(index);
        if places <= 0 {
            return -1;
        }
        let text = Vector::<u16>::begin_raw(subject).add(index as usize);
        let (first, last) = (*pattern as u16, *pattern.add(length.wrapping_sub(1) as usize) as u16);
        match find_pattern(text, places as usize, pattern, length as usize, first, last, Limited { cost: 0 }) {
            Ok(found) => {
                if found == NOWHERE {
                    -1
                } else {
                    index.wrapping_add(found as i32)
                }
            }
            Err(at) => {
                Self::populate_boyer_moore_horspool_table_raw(search);
                (*search).strategy = Some(Self::boyer_moore_horspool_search_raw);
                Self::boyer_moore_horspool_search_raw(search, subject, index.wrapping_add(at as i32))
            }
        }
    }
}

impl StringSearch<u16, u8> {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, pattern: Vector<u16>) -> Self {
        let mut this = Self {
            isolate,
            pattern,
            strategy: None,
            start: pattern.length().wrapping_sub(StringSearchBase::BM_MAX_SHIFT).max(0),
        };
        if size_of::<u16>() > size_of::<u8>() {
            if !StringSearchBase::is_one_byte_string_u16(this.pattern) {
                this.strategy = Some(Self::fail_search_plain);
                return this;
            }
        }
        let pattern_length = this.pattern.length();
        if pattern_length < StringSearchBase::BM_MIN_PATTERN_LENGTH {
            if pattern_length == 1 {
                this.strategy = Some(Self::single_char_search_plain);
                return this;
            }
            this.strategy = Some(Self::linear_search);
            return this;
        }
        this.strategy = Some(Self::initial_search);
        this
    }

    pub unsafe fn fail_search_plain(p0: *mut Self, p1: Vector<u8>, p2: i32) -> i32 {
        Self::fail_search(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn single_char_search_plain(p0: *mut Self, p1: Vector<u8>, p2: i32) -> i32 {
        Self::single_char_search(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn linear_search(search: *mut Self, subject: Vector<u8>, index: i32) -> i32 {
        let pattern = Vector::<u16>::begin_raw((*search).pattern);
        let length = Vector::<u16>::size_raw((*search).pattern) as i32;
        let places = (Vector::<u8>::size_raw(subject) as i32).wrapping_sub(length).wrapping_add(1).wrapping_sub(index);
        if places <= 0 {
            return -1;
        }
        let text = Vector::<u8>::begin_raw(subject).add(index as usize);
        let (first, last) = (*pattern as u8, *pattern.add(length.wrapping_sub(1) as usize) as u8);
        match find_pattern(text, places as usize, pattern, length as usize, first, last, Endless) {
            Ok(found) if found != NOWHERE => index.wrapping_add(found as i32),
            _ => -1,
        }
    }

    pub unsafe fn boyer_moore_search_plain(p0: *mut Self, p1: Vector<u8>, p2: i32) -> i32 {
        Self::boyer_moore_search(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn boyer_moore_search(search: Ptr<Self>, subject: Vector<u8>, start_index: i32) -> i32 {
        let pattern = search.pattern;
        let subject_length = subject.length();
        let pattern_length = pattern.length();
        check_ge!(start_index, 0, c"start_index >= 0");
        check_ge!(pattern_length);
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        // Only preprocess at most BM_MAX_SHIFT last characters of pattern.
        let start = search.start;
        let bad_char_occurence = search.bad_char_table();
        let good_suffix_shift = search.good_suffix_shift_table();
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
                let mut shift = j.wrapping_sub(Self::char_occurrence(bad_char_occurence, c as u8));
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
                j -= 1;
            }
            if j < 0 {
                return index;
            } else if j < start {
                // we have matched more than our tables allow us to be smart about.
                // Fall back on BMH shift.
                index = index.wrapping_add(
                    pattern_length
                        .wrapping_sub(1)
                        .wrapping_sub(Self::char_occurrence(bad_char_occurence, last_char as u8)),
                );
            } else {
                let gs_shift = *good_suffix_shift.offset(j.wrapping_add(1) as isize);
                let bc_occ = Self::char_occurrence(bad_char_occurence, c as u8);
                let mut shift = j.wrapping_sub(bc_occ);
                if gs_shift > shift {
                    shift = gs_shift;
                }
                index = index.wrapping_add(shift);
            }
        }
        -1
    }

    pub unsafe fn boyer_moore_horspool_search_raw(p0: *mut Self, p1: Vector<u8>, p2: i32) -> i32 {
        Self::boyer_moore_horspool_search(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn boyer_moore_horspool_search(search: Ptr<Self>, subject: Vector<u8>, start_index: i32) -> i32 {
        let pattern = search.pattern;
        let subject_length = subject.length();
        let pattern_length = pattern.length();
        check_ge!(start_index, 0, c"start_index >= 0");
        check_ge!(pattern_length);
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        let char_occurrences = search.bad_char_table();
        let mut badness = pattern_length.wrapping_neg();
        // How bad we are doing without a good-suffix table.
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let last_char_shift =
            pattern_length.wrapping_sub(1).wrapping_sub(Self::char_occurrence(char_occurrences, last_char as u8));
        // Perform search
        let mut index = start_index; // No matches found prior to this index.
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j = pattern_length.wrapping_sub(1);
            let mut subject_char: i32 = 0;
            while last_char as i32 != {
                subject_char = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                subject_char
            } {
                let bc_occ = Self::char_occurrence(char_occurrences, subject_char as u8);
                let shift = j.wrapping_sub(bc_occ);
                index = index.wrapping_add(shift);
                badness = badness.wrapping_add(1i32.wrapping_sub(shift)); // at most zero, so badness cannot increase.
                if index > subject_length.wrapping_sub(pattern_length) {
                    return -1;
                }
            }
            j = j.wrapping_sub(1);
            while j >= 0
                && *pattern_data.offset(j as isize) as i32
                    == *subject_data.offset(index.wrapping_add(j) as isize) as i32
            {
                j -= 1;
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
                    search.populate_boyer_moore_table();
                    search.m().strategy = Some(Self::boyer_moore_search_plain);
                    return Self::boyer_moore_search(search, subject, index);
                }
            }
        }
        -1
    }

    pub unsafe fn initial_search(search: *mut Self, subject: Vector<u8>, index: i32) -> i32 {
        let pattern = Vector::<u16>::begin_raw((*search).pattern);
        let length = Vector::<u16>::size_raw((*search).pattern) as i32;
        check_7!(index >= 0, c"index >= 0");
        check_7!(length >= StringSearchBase::BM_MIN_PATTERN_LENGTH, c"pattern_length >= kBMMinPatternLength");
        let places = (Vector::<u8>::size_raw(subject) as i32).wrapping_sub(length).wrapping_add(1).wrapping_sub(index);
        if places <= 0 {
            return -1;
        }
        let text = Vector::<u8>::begin_raw(subject).add(index as usize);
        let (first, last) = (*pattern as u8, *pattern.add(length.wrapping_sub(1) as usize) as u8);
        match find_pattern(text, places as usize, pattern, length as usize, first, last, Limited { cost: 0 }) {
            Ok(found) => {
                if found == NOWHERE {
                    -1
                } else {
                    index.wrapping_add(found as i32)
                }
            }
            Err(at) => {
                Self::populate_boyer_moore_horspool_table_raw(search);
                (*search).strategy = Some(Self::boyer_moore_horspool_search_raw);
                Self::boyer_moore_horspool_search_raw(search, subject, index.wrapping_add(at as i32))
            }
        }
    }
}

impl StringSearch<u16, u16> {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, pattern: Vector<u16>) -> Self {
        let mut this = Self {
            isolate,
            pattern,
            strategy: None,
            start: pattern.length().wrapping_sub(StringSearchBase::BM_MAX_SHIFT).max(0),
        };
        if size_of::<u16>() > size_of::<u16>() {
            if !StringSearchBase::is_one_byte_string_u16(this.pattern) {
                this.strategy = Some(Self::fail_search_plain);
                return this;
            }
        }
        let pattern_length = this.pattern.length();
        if pattern_length < StringSearchBase::BM_MIN_PATTERN_LENGTH {
            if pattern_length == 1 {
                this.strategy = Some(Self::single_char_search_plain);
                return this;
            }
            this.strategy = Some(Self::linear_search);
            return this;
        }
        this.strategy = Some(Self::initial_search);
        this
    }

    pub unsafe fn fail_search_plain(p0: *mut Self, p1: Vector<u16>, p2: i32) -> i32 {
        Self::fail_search(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn single_char_search_plain(p0: *mut Self, p1: Vector<u16>, p2: i32) -> i32 {
        Self::single_char_search(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn linear_search(search: *mut Self, subject: Vector<u16>, index: i32) -> i32 {
        let pattern = Vector::<u16>::begin_raw((*search).pattern);
        let length = Vector::<u16>::size_raw((*search).pattern) as i32;
        let places = (Vector::<u16>::size_raw(subject) as i32).wrapping_sub(length).wrapping_add(1).wrapping_sub(index);
        if places <= 0 {
            return -1;
        }
        let text = Vector::<u16>::begin_raw(subject).add(index as usize);
        let (first, last) = (*pattern as u16, *pattern.add(length.wrapping_sub(1) as usize) as u16);
        match find_pattern(text, places as usize, pattern, length as usize, first, last, Endless) {
            Ok(found) if found != NOWHERE => index.wrapping_add(found as i32),
            _ => -1,
        }
    }

    pub unsafe fn boyer_moore_search_plain(p0: *mut Self, p1: Vector<u16>, p2: i32) -> i32 {
        Self::boyer_moore_search(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn boyer_moore_search(search: Ptr<Self>, subject: Vector<u16>, start_index: i32) -> i32 {
        let pattern = search.pattern;
        let subject_length = subject.length();
        let pattern_length = pattern.length();
        check_ge!(start_index, 0, c"start_index >= 0");
        check_ge!(pattern_length);
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        // Only preprocess at most BM_MAX_SHIFT last characters of pattern.
        let start = search.start;
        let bad_char_occurence = search.bad_char_table();
        let good_suffix_shift = search.good_suffix_shift_table();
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
                let mut shift = j.wrapping_sub(Self::char_occurrence(bad_char_occurence, c as u16));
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
                j -= 1;
            }
            if j < 0 {
                return index;
            } else if j < start {
                // we have matched more than our tables allow us to be smart about.
                // Fall back on BMH shift.
                index = index.wrapping_add(
                    pattern_length.wrapping_sub(1).wrapping_sub(Self::char_occurrence(bad_char_occurence, last_char)),
                );
            } else {
                let gs_shift = *good_suffix_shift.offset(j.wrapping_add(1) as isize);
                let bc_occ = Self::char_occurrence(bad_char_occurence, c as u16);
                let mut shift = j.wrapping_sub(bc_occ);
                if gs_shift > shift {
                    shift = gs_shift;
                }
                index = index.wrapping_add(shift);
            }
        }
        -1
    }

    pub unsafe fn boyer_moore_horspool_search_raw(p0: *mut Self, p1: Vector<u16>, p2: i32) -> i32 {
        Self::boyer_moore_horspool_search(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn boyer_moore_horspool_search(search: Ptr<Self>, subject: Vector<u16>, start_index: i32) -> i32 {
        let pattern = search.pattern;
        let subject_length = subject.length();
        let pattern_length = pattern.length();
        check_ge!(start_index, 0, c"start_index >= 0");
        check_ge!(pattern_length);
        let pattern_data = pattern.data();
        let subject_data = subject.data();
        let char_occurrences = search.bad_char_table();
        let mut badness = pattern_length.wrapping_neg();
        // How bad we are doing without a good-suffix table.
        let last_char = *pattern_data.offset(pattern_length.wrapping_sub(1) as isize);
        let last_char_shift =
            pattern_length.wrapping_sub(1).wrapping_sub(Self::char_occurrence(char_occurrences, last_char));
        // Perform search
        let mut index = start_index; // No matches found prior to this index.
        while index <= subject_length.wrapping_sub(pattern_length) {
            let mut j = pattern_length.wrapping_sub(1);
            let mut subject_char: i32 = 0;
            while last_char as i32 != {
                subject_char = *subject_data.offset(index.wrapping_add(j) as isize) as i32;
                subject_char
            } {
                let bc_occ = Self::char_occurrence(char_occurrences, subject_char as u16);
                let shift = j.wrapping_sub(bc_occ);
                index = index.wrapping_add(shift);
                badness = badness.wrapping_add(1i32.wrapping_sub(shift)); // at most zero, so badness cannot increase.
                if index > subject_length.wrapping_sub(pattern_length) {
                    return -1;
                }
            }
            j = j.wrapping_sub(1);
            while j >= 0 && *pattern_data.offset(j as isize) == *subject_data.offset(index.wrapping_add(j) as isize) {
                j -= 1;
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
                    search.populate_boyer_moore_table();
                    search.m().strategy = Some(Self::boyer_moore_search_plain);
                    return Self::boyer_moore_search(search, subject, index);
                }
            }
        }
        -1
    }

    pub unsafe fn initial_search(search: *mut Self, subject: Vector<u16>, index: i32) -> i32 {
        let pattern = Vector::<u16>::begin_raw((*search).pattern);
        let length = Vector::<u16>::size_raw((*search).pattern) as i32;
        check_7!(index >= 0, c"index >= 0");
        check_7!(length >= StringSearchBase::BM_MIN_PATTERN_LENGTH, c"pattern_length >= kBMMinPatternLength");
        let places = (Vector::<u16>::size_raw(subject) as i32).wrapping_sub(length).wrapping_add(1).wrapping_sub(index);
        if places <= 0 {
            return -1;
        }
        let text = Vector::<u16>::begin_raw(subject).add(index as usize);
        let (first, last) = (*pattern as u16, *pattern.add(length.wrapping_sub(1) as usize) as u16);
        match find_pattern(text, places as usize, pattern, length as usize, first, last, Limited { cost: 0 }) {
            Ok(found) => {
                if found == NOWHERE {
                    -1
                } else {
                    index.wrapping_add(found as i32)
                }
            }
            Err(at) => {
                Self::populate_boyer_moore_horspool_table_raw(search);
                (*search).strategy = Some(Self::boyer_moore_horspool_search_raw);
                Self::boyer_moore_horspool_search_raw(search, subject, index.wrapping_add(at as i32))
            }
        }
    }
}

impl<PatternChar: Copy, SubjectChar: Copy> StringSearch<PatternChar, SubjectChar> {
    #[inline]
    pub unsafe fn search(&self, subject: Vector<SubjectChar>, index: i32) -> i32 {
        rt::known(self.strategy)(self.p().raw(), subject, index)
    }

    #[inline]
    pub unsafe fn alphabet_size() -> i32 {
        if size_of::<PatternChar>() == 1 {
            // Latin1 needle.
            StringSearchBase::LATIN1_ALPHABET_SIZE
        } else {
            // DCHECK_EQ(sizeof(PatternChar), 2);
            // UC16 needle.
            StringSearchBase::UC16_ALPHABET_SIZE
        }
    }

    #[inline]
    pub unsafe fn fail_search(p1: Ptr<Self>, p2: Vector<SubjectChar>, p3: i32) -> i32 { -1 }

    #[inline]
    pub unsafe fn exceeds_one_byte(c: u8) -> bool { false }

    #[inline]
    pub unsafe fn exceeds_one_byte_u16(c: u16) -> bool { c as u32 > String::MAX_ONE_BYTE_CHAR_CODE_U }

    // The following tables are shared by all searches.
    // TODO(lrn): Introduce a way for a pattern to keep its tables
    // between searches (e.g., for an Atom RegExp).

    /// Store for the BoyerMoore(Horspool) bad char shift table.
    /// Return a table covering the last BM_MAX_SHIFT+1 positions of
    /// pattern.
    #[inline]
    pub unsafe fn bad_char_table(&self) -> Ptr<i32> { self.isolate.bad_char_shift_table() }

    /// Store for the BoyerMoore good suffix shift table.
    #[inline]
    pub unsafe fn good_suffix_shift_table(&self) -> Ptr<i32> {
        // Return biased pointer that maps the range  [start..pattern.length()
        // to the kGoodSuffixShiftTable array.
        self.isolate.good_suffix_shift_table().offset((self.start as isize).wrapping_neg())
    }

    /// Table used temporarily while building the BoyerMoore good suffix
    /// shift table.
    #[inline]
    pub unsafe fn suffix_table(&self) -> Ptr<i32> {
        // Return biased pointer that maps the range  [start..pattern.length()
        // to the kSuffixTable array.
        self.isolate.suffix_table().offset((self.start as isize).wrapping_neg())
    }

    // ---------------------------------------------------------------------
    // Single Character Pattern Search Strategy
    // ---------------------------------------------------------------------

    pub unsafe fn single_char_search(search: Ptr<Self>, subject: Vector<SubjectChar>, index: i32) -> i32
    where
        Self: ExceedsOneByte<PatternChar>,
        Vector<PatternChar>: FindFirstCharacter<SubjectChar>,
    {
        // DCHECK_EQ(1, search->pattern.length());
        let pattern_first_char = *search.pattern.index(0);
        if size_of::<PatternChar>() > size_of::<SubjectChar>() {
            if <Self as ExceedsOneByte<PatternChar>>::exceeds_one_byte(pattern_first_char) {
                return -1;
            }
        }
        <Vector<PatternChar> as FindFirstCharacter<SubjectChar>>::find_first_character(search.pattern, subject, index)
    }

    pub unsafe fn populate_boyer_moore_horspool_table_raw(p0: *mut Self)
    where
        Self: PopulateBoyerMooreHorspoolTable,
    {
        <Self as PopulateBoyerMooreHorspoolTable>::populate_boyer_moore_horspool_table(&(*p0))
    }
}

impl<PatternChar: Copy> StringSearch<PatternChar, u8> {
    #[inline]
    pub unsafe fn char_occurrence(bad_char_occurrence: Ptr<i32>, char_code: u8) -> i32 {
        if size_of::<u8>() == 1 {
            return *bad_char_occurrence.offset(char_code as isize);
        }
        if size_of::<PatternChar>() == 1 {
            if Self::exceeds_one_byte(char_code) {
                return -1;
            }
            return *bad_char_occurrence.offset(char_code as isize);
        }
        // Both pattern and subject are UC16. Reduce character to equivalence
        // class.
        let equiv_class = char_code as i32 % StringSearchBase::UC16_ALPHABET_SIZE;
        *bad_char_occurrence.offset(equiv_class as isize)
    }
}

impl<PatternChar: Copy> StringSearch<PatternChar, u16> {
    #[inline]
    pub unsafe fn char_occurrence(bad_char_occurrence: Ptr<i32>, char_code: u16) -> i32 {
        if size_of::<u16>() == 1 {
            return *bad_char_occurrence.offset(char_code as isize);
        }
        if size_of::<PatternChar>() == 1 {
            if Self::exceeds_one_byte_u16(char_code) {
                return -1;
            }
            return *bad_char_occurrence.offset(char_code as isize);
        }
        // Both pattern and subject are UC16. Reduce character to equivalence
        // class.
        let equiv_class = char_code as i32 % StringSearchBase::UC16_ALPHABET_SIZE;
        *bad_char_occurrence.offset(equiv_class as isize)
    }
}

rt::forward!(StringSearch<u8, u8> as New<u8>: new(isolate: Ptr<Isolate>, pattern: Vector<u8>) -> Self = Self::new);
rt::forward!(StringSearch<u8, u16> as New<u8>: new(isolate: Ptr<Isolate>, pattern: Vector<u8>) -> Self = Self::new);
rt::forward!(StringSearch<u16, u8> as New<u16>: new(isolate: Ptr<Isolate>, pattern: Vector<u16>) -> Self = Self::new);
rt::forward!(StringSearch<u16, u16> as New<u16>: new(isolate: Ptr<Isolate>, pattern: Vector<u16>) -> Self = Self::new);

impl<PatternChar: Copy, SubjectChar: Copy> ExceedsOneByte<u8> for StringSearch<PatternChar, SubjectChar> {
    #[inline(always)]
    unsafe fn exceeds_one_byte(c: u8) -> bool { StringSearch::<PatternChar, SubjectChar>::exceeds_one_byte(c) }
}

impl<PatternChar: Copy, SubjectChar: Copy> ExceedsOneByte<u16> for StringSearch<PatternChar, SubjectChar> {
    #[inline(always)]
    unsafe fn exceeds_one_byte(c: u16) -> bool { StringSearch::<PatternChar, SubjectChar>::exceeds_one_byte_u16(c) }
}

#[inline]
pub unsafe fn find_first_character_u8_u8(pattern: Vector<u8>, subject: Vector<u8>, index: i32) -> i32 {
    let first = *Vector::<u8>::begin_raw(pattern) as u8;
    let length = Vector::<u8>::size_raw(pattern) as i32;
    let places = (Vector::<u8>::size_raw(subject) as i32).wrapping_sub(length).wrapping_add(1).wrapping_sub(index);
    if places <= 0 {
        return -1;
    }
    let text = Vector::<u8>::begin_raw(subject).add(index as usize);
    let found = find_character::<u8>(text, places as usize, first);
    if found == NOWHERE { -1 } else { index.wrapping_add(found as i32) }
}

#[inline]
pub unsafe fn find_first_character_u8_u16(pattern: Vector<u8>, subject: Vector<u16>, index: i32) -> i32 {
    let first = *Vector::<u8>::begin_raw(pattern) as u16;
    let length = Vector::<u8>::size_raw(pattern) as i32;
    let places = (Vector::<u16>::size_raw(subject) as i32).wrapping_sub(length).wrapping_add(1).wrapping_sub(index);
    if places <= 0 {
        return -1;
    }
    let text = Vector::<u16>::begin_raw(subject).add(index as usize);
    let found = find_character::<u16>(text, places as usize, first);
    if found == NOWHERE { -1 } else { index.wrapping_add(found as i32) }
}

#[inline]
pub unsafe fn find_first_character_u16_u8(pattern: Vector<u16>, subject: Vector<u8>, index: i32) -> i32 {
    let first = *Vector::<u16>::begin_raw(pattern) as u8;
    let length = Vector::<u16>::size_raw(pattern) as i32;
    let places = (Vector::<u8>::size_raw(subject) as i32).wrapping_sub(length).wrapping_add(1).wrapping_sub(index);
    if places <= 0 {
        return -1;
    }
    let text = Vector::<u8>::begin_raw(subject).add(index as usize);
    let found = find_character::<u8>(text, places as usize, first);
    if found == NOWHERE { -1 } else { index.wrapping_add(found as i32) }
}

#[inline]
pub unsafe fn find_first_character_u16_u16(pattern: Vector<u16>, subject: Vector<u16>, index: i32) -> i32 {
    let first = *Vector::<u16>::begin_raw(pattern) as u16;
    let length = Vector::<u16>::size_raw(pattern) as i32;
    let places = (Vector::<u16>::size_raw(subject) as i32).wrapping_sub(length).wrapping_add(1).wrapping_sub(index);
    if places <= 0 {
        return -1;
    }
    let text = Vector::<u16>::begin_raw(subject).add(index as usize);
    let found = find_character::<u16>(text, places as usize, first);
    if found == NOWHERE { -1 } else { index.wrapping_add(found as i32) }
}

rt::forward!(Vector<u8> as FindFirstCharacter<u8>: find_first_character(pattern: Self, subject: Self, index: i32) -> i32 = find_first_character_u8_u8);
rt::forward!(Vector<u8> as FindFirstCharacter<u16>: find_first_character(pattern: Self, subject: Vector<u16>, index: i32) -> i32 = find_first_character_u8_u16);
rt::forward!(Vector<u16> as FindFirstCharacter<u8>: find_first_character(pattern: Self, subject: Vector<u8>, index: i32) -> i32 = find_first_character_u16_u8);
rt::forward!(Vector<u16> as FindFirstCharacter<u16>: find_first_character(pattern: Self, subject: Self, index: i32) -> i32 = find_first_character_u16_u16);

pub trait ExceedsOneByte<T>: Sized {
    unsafe fn exceeds_one_byte(c: T) -> bool;
}

impl<SubjectChar: Copy> StringSearch<u8, SubjectChar> {
    pub unsafe fn populate_boyer_moore_table(&self) {
        let pattern_length = self.pattern.length();
        let pattern = self.pattern.data();
        // Only look at the last BM_MAX_SHIFT characters of pattern (from start
        // to pattern_length).
        let start = self.start;
        check_ge!(start, 0, c"start >= 0");
        let length = pattern_length.wrapping_sub(start);
        // Biased tables so that we can use pattern indices as table indices,
        // even if we only cover the part of the pattern from offset start.
        let shift_table = self.good_suffix_shift_table();
        let suffix_table = self.suffix_table();
        // Initialize table.
        for i in start..pattern_length {
            *shift_table.offset(i as isize).m() = length;
        }
        *shift_table.offset(pattern_length as isize).m() = 1;
        *suffix_table.offset(pattern_length as isize).m() = pattern_length.wrapping_add(1);
        if pattern_length <= start {
            return;
        }
        // Find suffixes.
        let last_char = *pattern.offset((pattern_length - 1) as isize);
        let mut suffix = pattern_length.wrapping_add(1);
        let mut i = pattern_length;
        while i > start {
            let c = *pattern.offset((i - 1) as isize);
            while suffix <= pattern_length && c != *pattern.offset(suffix.wrapping_sub(1) as isize) {
                if *shift_table.offset(suffix as isize) == length {
                    *shift_table.offset(suffix as isize).m() = suffix.wrapping_sub(i);
                }
                suffix = *suffix_table.offset(suffix as isize);
            }
            suffix = suffix.wrapping_sub(1);
            *suffix_table
                .offset({
                    i -= 1;
                    i
                } as isize)
                .m() = suffix;
            if suffix == pattern_length {
                // No suffix to extend, so we check against last_char only.
                while i > start && *pattern.offset((i - 1) as isize) != last_char {
                    if *shift_table.offset(pattern_length as isize) == length {
                        *shift_table.offset(pattern_length as isize).m() = pattern_length.wrapping_sub(i);
                    }
                    i -= 1;
                    *suffix_table.offset(i as isize).m() = pattern_length;
                }
                if i > start {
                    suffix -= 1;
                    *suffix_table
                        .offset({
                            i -= 1;
                            i
                        } as isize)
                        .m() = suffix;
                }
            }
        }
        // Build shift table using suffixes.
        if suffix < pattern_length {
            let mut i = start;
            while i <= pattern_length {
                if *shift_table.offset(i as isize) == length {
                    *shift_table.offset(i as isize).m() = suffix.wrapping_sub(start);
                }
                if i == suffix {
                    suffix = *suffix_table.offset(suffix as isize);
                }
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn populate_boyer_moore_horspool_table(&self) {
        let pattern_length = self.pattern.length();
        let pattern = self.pattern.data();
        let bad_char_occurrence = self.bad_char_table();
        // Only preprocess at most BM_MAX_SHIFT last characters of pattern.
        let start = self.start;
        check_ge!(start, 0, c"start >= 0");
        // Run forwards to populate bad_char_table, so that *last* instance
        // of character equivalence class is the one registered.
        // Notice: Doesn't include the last character.
        let table_size = Self::alphabet_size();
        if start == 0 {
            // All patterns less than BM_MAX_SHIFT in length.
            rt::memset(
                bad_char_occurrence.cast::<rt::c_void>(),
                -1i32,
                (table_size as usize).wrapping_mul(size_of::<i32>()),
            );
        } else {
            for i in 0..table_size {
                *bad_char_occurrence.offset(i as isize).m() = start.wrapping_sub(1);
            }
        }
        for i in start..pattern_length.wrapping_sub(1) {
            let c = *pattern.offset(i as isize);
            let bucket: i32 = if size_of::<u8>() == 1 { c as i32 } else { rt::rem(c as i32, Self::alphabet_size()) };
            *bad_char_occurrence.offset(bucket as isize).m() = i;
        }
    }
}

impl<SubjectChar: Copy> StringSearch<u16, SubjectChar> {
    pub unsafe fn populate_boyer_moore_table(&self) {
        let pattern_length = self.pattern.length();
        let pattern = self.pattern.data();
        // Only look at the last BM_MAX_SHIFT characters of pattern (from start
        // to pattern_length).
        let start = self.start;
        check_ge!(start, 0, c"start >= 0");
        let length = pattern_length.wrapping_sub(start);
        // Biased tables so that we can use pattern indices as table indices,
        // even if we only cover the part of the pattern from offset start.
        let shift_table = self.good_suffix_shift_table();
        let suffix_table = self.suffix_table();
        // Initialize table.
        for i in start..pattern_length {
            *shift_table.offset(i as isize).m() = length;
        }
        *shift_table.offset(pattern_length as isize).m() = 1;
        *suffix_table.offset(pattern_length as isize).m() = pattern_length.wrapping_add(1);
        if pattern_length <= start {
            return;
        }
        // Find suffixes.
        let last_char = *pattern.offset((pattern_length - 1) as isize);
        let mut suffix = pattern_length.wrapping_add(1);
        let mut i = pattern_length;
        while i > start {
            let c = *pattern.offset((i - 1) as isize);
            while suffix <= pattern_length && c != *pattern.offset(suffix.wrapping_sub(1) as isize) {
                if *shift_table.offset(suffix as isize) == length {
                    *shift_table.offset(suffix as isize).m() = suffix.wrapping_sub(i);
                }
                suffix = *suffix_table.offset(suffix as isize);
            }
            suffix = suffix.wrapping_sub(1);
            *suffix_table
                .offset({
                    i -= 1;
                    i
                } as isize)
                .m() = suffix;
            if suffix == pattern_length {
                // No suffix to extend, so we check against last_char only.
                while i > start && *pattern.offset((i - 1) as isize) != last_char {
                    if *shift_table.offset(pattern_length as isize) == length {
                        *shift_table.offset(pattern_length as isize).m() = pattern_length.wrapping_sub(i);
                    }
                    i -= 1;
                    *suffix_table.offset(i as isize).m() = pattern_length;
                }
                if i > start {
                    suffix -= 1;
                    *suffix_table
                        .offset({
                            i -= 1;
                            i
                        } as isize)
                        .m() = suffix;
                }
            }
        }
        // Build shift table using suffixes.
        if suffix < pattern_length {
            let mut i = start;
            while i <= pattern_length {
                if *shift_table.offset(i as isize) == length {
                    *shift_table.offset(i as isize).m() = suffix.wrapping_sub(start);
                }
                if i == suffix {
                    suffix = *suffix_table.offset(suffix as isize);
                }
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn populate_boyer_moore_horspool_table(&self) {
        let pattern_length = self.pattern.length();
        let pattern = self.pattern.data();
        let bad_char_occurrence = self.bad_char_table();
        // Only preprocess at most BM_MAX_SHIFT last characters of pattern.
        let start = self.start;
        check_ge!(start, 0, c"start >= 0");
        // Run forwards to populate bad_char_table, so that *last* instance
        // of character equivalence class is the one registered.
        // Notice: Doesn't include the last character.
        let table_size = Self::alphabet_size();
        if start == 0 {
            // All patterns less than BM_MAX_SHIFT in length.
            rt::memset(
                bad_char_occurrence.cast::<rt::c_void>(),
                -1i32,
                (table_size as usize).wrapping_mul(size_of::<i32>()),
            );
        } else {
            for i in 0..table_size {
                *bad_char_occurrence.offset(i as isize).m() = start.wrapping_sub(1);
            }
        }
        for i in start..pattern_length.wrapping_sub(1) {
            let c = *pattern.offset(i as isize);
            let bucket: i32 = if size_of::<u16>() == 1 { c as i32 } else { rt::rem(c as i32, Self::alphabet_size()) };
            *bad_char_occurrence.offset(bucket as isize).m() = i;
        }
    }
}

pub trait PopulateBoyerMooreHorspoolTable: Sized {
    unsafe fn populate_boyer_moore_horspool_table(&self);
}

impl<SubjectChar: Copy> PopulateBoyerMooreHorspoolTable for StringSearch<u8, SubjectChar> {
    #[inline(always)]
    unsafe fn populate_boyer_moore_horspool_table(&self) {
        StringSearch::<u8, SubjectChar>::populate_boyer_moore_horspool_table(self)
    }
}

impl<SubjectChar: Copy> PopulateBoyerMooreHorspoolTable for StringSearch<u16, SubjectChar> {
    #[inline(always)]
    unsafe fn populate_boyer_moore_horspool_table(&self) {
        StringSearch::<u16, SubjectChar>::populate_boyer_moore_horspool_table(self)
    }
}

/// Perform a a single stand-alone search.
/// If searching multiple times for the same pattern, a search
/// object should be constructed once and the Search function then called
/// for each search.
pub unsafe fn search_string<SubjectChar: Copy, PatternChar: Copy>(
    isolate: Ptr<Isolate>,
    subject: Vector<SubjectChar>,
    pattern: Vector<PatternChar>,
    start_index: i32,
) -> i32
where
    StringSearch<PatternChar, SubjectChar>: New<PatternChar>,
{
    let search = <StringSearch<PatternChar, SubjectChar> as New<PatternChar>>::new(isolate, pattern);
    search.search(subject, start_index)
}

/// A wrapper function around search_string that wraps raw pointers to the subject
/// and pattern as vectors before calling search_string. Used from the
/// StringIndexOf builtin.
pub unsafe fn search_string_raw<SubjectChar: Copy, PatternChar: Copy>(
    isolate: Ptr<Isolate>,
    subject_ptr: Ptr<SubjectChar>,
    subject_length: i32,
    pattern_ptr: Ptr<PatternChar>,
    pattern_length: i32,
    start_index: i32,
) -> isize
where
    StringSearch<PatternChar, SubjectChar>: New<PatternChar>,
{
    let subject = Vector::with_data(subject_ptr, subject_length as usize);
    let pattern = Vector::with_data(pattern_ptr, pattern_length as usize);
    search_string(isolate, subject, pattern, start_index) as isize
}

pub unsafe fn search_string_raw_plain_u8_u8(
    p0: *mut Isolate,
    p1: *const u8,
    p2: i32,
    p3: *const u8,
    p4: i32,
    p5: i32,
) -> isize {
    search_string_raw::<u8, u8>(Ptr::new(p0), Ptr::new(p1), p2, Ptr::new(p3), p4, p5)
}

pub unsafe fn search_string_raw_plain_u8_u16(
    p0: *mut Isolate,
    p1: *const u8,
    p2: i32,
    p3: *const u16,
    p4: i32,
    p5: i32,
) -> isize {
    search_string_raw::<u8, u16>(Ptr::new(p0), Ptr::new(p1), p2, Ptr::new(p3), p4, p5)
}

pub unsafe fn search_string_raw_plain_u16_u8(
    p0: *mut Isolate,
    p1: *const u16,
    p2: i32,
    p3: *const u8,
    p4: i32,
    p5: i32,
) -> isize {
    search_string_raw::<u16, u8>(Ptr::new(p0), Ptr::new(p1), p2, Ptr::new(p3), p4, p5)
}

pub unsafe fn search_string_raw_plain_u16_u16(
    p0: *mut Isolate,
    p1: *const u16,
    p2: i32,
    p3: *const u16,
    p4: i32,
    p5: i32,
) -> isize {
    search_string_raw::<u16, u16>(Ptr::new(p0), Ptr::new(p1), p2, Ptr::new(p3), p4, p5)
}

/// Behind all places.
const NOWHERE: usize = usize::MAX;

/// A character of a subject.
trait Character: Copy + PartialEq {
    fn everywhere(self) -> rt::x86::__m256i;
    /// All ones where a character of `text` is equal to that of `wanted`.
    unsafe fn equal(text: *const Self, wanted: rt::x86::__m256i) -> rt::x86::__m256i;
    fn code(self) -> u32;
}

impl Character for u8 {
    #[inline(always)]
    fn everywhere(self) -> rt::x86::__m256i { unsafe { rt::x86::_mm256_set1_epi8(self as i8) } }

    #[inline(always)]
    unsafe fn equal(text: *const u8, wanted: rt::x86::__m256i) -> rt::x86::__m256i {
        rt::x86::_mm256_cmpeq_epi8(rt::x86::_mm256_loadu_si256(text.cast()), wanted)
    }

    #[inline(always)]
    fn code(self) -> u32 { self as u32 }
}

impl Character for u16 {
    #[inline(always)]
    fn everywhere(self) -> rt::x86::__m256i { unsafe { rt::x86::_mm256_set1_epi16(self as i16) } }

    #[inline(always)]
    unsafe fn equal(text: *const u16, wanted: rt::x86::__m256i) -> rt::x86::__m256i {
        rt::x86::_mm256_cmpeq_epi16(rt::x86::_mm256_loadu_si256(text.cast()), wanted)
    }

    #[inline(always)]
    fn code(self) -> u32 { self as u32 }
}

/// Whether the 32 bytes from here on are on one page. A sanitizer would tell that some of them aren't the text's.
#[inline(always)]
fn is_on_one_page<T>(text: *const T) -> bool { !cfg!(sanitizer) && text as usize & 4095 <= 4096 - 32 }

/// Where the first `wanted` of the `count` characters from `text` on is.
#[inline(always)]
unsafe fn find_character<T: Character>(text: *const T, count: usize, wanted: T) -> usize {
    let lanes = 32 / size_of::<T>();
    let everywhere = wanted.everywhere();
    if count < lanes {
        if count == 0 {
            return NOWHERE;
        }
        if is_on_one_page(text) {
            let equal = rt::x86::_mm256_movemask_epi8(T::equal(text, everywhere)) as u32;
            // Without any bit this is the number of lanes.
            let found = equal.trailing_zeros() as usize / size_of::<T>();
            return if found < count { found } else { NOWHERE };
        }
        for at in 0..count {
            if *text.add(at) == wanted {
                return at;
            }
        }
        return NOWHERE;
    }
    let mut at = 0;
    // 128 bytes at once, until it is in there.
    while count.wrapping_sub(at) >= 4 * lanes {
        let place = text.add(at);
        let first = rt::x86::_mm256_or_si256(T::equal(place, everywhere), T::equal(place.add(lanes), everywhere));
        let second = rt::x86::_mm256_or_si256(
            T::equal(place.add(2 * lanes), everywhere),
            T::equal(place.add(3 * lanes), everywhere),
        );
        if rt::x86::_mm256_movemask_epi8(rt::x86::_mm256_or_si256(first, second)) != 0 {
            break;
        }
        at = at.wrapping_add(4 * lanes);
    }
    loop {
        if count.wrapping_sub(at) < lanes {
            if at == count {
                return NOWHERE;
            }
            // Some of these have been asked before.
            at = count.wrapping_sub(lanes);
        }
        let equal = rt::x86::_mm256_movemask_epi8(T::equal(text.add(at), everywhere)) as u32;
        if equal != 0 {
            return at.wrapping_add(equal.trailing_zeros() as usize / size_of::<T>());
        }
        at = at.wrapping_add(lanes);
    }
}

/// All ones for the places from `text` on, a vector full, with `first` there and `last` `distance` characters behind it.
#[inline(always)]
unsafe fn pairs<T: Character>(
    text: *const T,
    distance: usize,
    first: rt::x86::__m256i,
    last: rt::x86::__m256i,
) -> rt::x86::__m256i {
    rt::x86::_mm256_and_si256(T::equal(text, first), T::equal(text.add(distance), last))
}

/// How long a search with two characters may take. It is the best one unless many places have both and no pattern.
trait Patience {
    /// `cost` is what a candidate took that wasn't one.
    fn was_wrong(&mut self, cost: usize);
    /// Whether to go on behind the first `places` places.
    fn goes_on(&self, places: usize) -> bool;
}

/// For patterns of a few characters.
struct Endless;

impl Patience for Endless {
    #[inline(always)]
    fn was_wrong(&mut self, unused_: usize) {}

    #[inline(always)]
    fn goes_on(&self, unused_: usize) -> bool { true }
}

/// As much work as places, and some more at the start.
struct Limited {
    cost: usize,
}

impl Patience for Limited {
    #[inline(always)]
    fn was_wrong(&mut self, cost: usize) { self.cost = self.cost.wrapping_add(cost); }

    #[inline(always)]
    fn goes_on(&self, places: usize) -> bool { self.cost <= places.wrapping_add(256) }
}

/// The pattern's `count` characters, at least two, against those at `text`, of which the first and the last are known to fit. 0 if they are the same, else about how long that took.
#[inline(always)]
unsafe fn compare<P: Character, S: Character>(pattern: *const P, text: *const S, count: usize) -> usize {
    if size_of::<P>() == size_of::<S>() {
        let (pattern, text) = (pattern.cast::<u8>(), text.cast::<u8>());
        let bytes = count.wrapping_mul(size_of::<S>());
        // The last piece may lie over the one before it.
        if bytes >= 8 {
            let last = bytes.wrapping_sub(8);
            let mut at = 0;
            while at < last {
                if pattern.add(at).cast::<u64>().read_unaligned() != text.add(at).cast::<u64>().read_unaligned() {
                    return at / 8 + 4;
                }
                at = at.wrapping_add(8);
            }
            return if pattern.add(last).cast::<u64>().read_unaligned() == text.add(last).cast::<u64>().read_unaligned()
            {
                0
            } else {
                at / 8 + 4
            };
        }
        let differences = if bytes >= 4 {
            let last = bytes.wrapping_sub(4);
            pattern.cast::<u32>().read_unaligned() ^ text.cast::<u32>().read_unaligned()
                | pattern.add(last).cast::<u32>().read_unaligned() ^ text.add(last).cast::<u32>().read_unaligned()
        } else {
            let last = bytes.wrapping_sub(2);
            (pattern.cast::<u16>().read_unaligned() ^ text.cast::<u16>().read_unaligned()
                | pattern.add(last).cast::<u16>().read_unaligned() ^ text.add(last).cast::<u16>().read_unaligned())
                as u32
        };
        return if differences == 0 { 0 } else { 4 };
    }
    for at in 1..count.wrapping_sub(1) {
        if (*pattern.add(at)).code() != (*text.add(at)).code() {
            return at.wrapping_add(4);
        }
    }
    0
}

/// The first of the `places` places from `text` on where the pattern of `length` characters stands, all of which are in the text at each place. `Err` is a place before which there is none: from
/// there on another search may be better.
#[inline(always)]
unsafe fn find_pattern<P: Character, S: Character>(
    text: *const S,
    places: usize,
    pattern: *const P,
    length: usize,
    first: S,
    last: S,
    mut patience: impl Patience,
) -> Result<usize, usize> {
    let lanes = 32 / size_of::<S>();
    let distance = length.wrapping_sub(1);
    let (first_everywhere, last_everywhere) = (first.everywhere(), last.everywhere());
    let is_short = places < lanes;
    if is_short && !is_on_one_page(text.add(distance)) {
        for at in 0..places {
            let place = text.add(at);
            if *place == first && *place.add(distance) == last && compare(pattern, place, length) == 0 {
                return Ok(at);
            }
        }
        return Ok(NOWHERE);
    }
    let mut at = 0;
    loop {
        // Four vectors at once, until there is a candidate in them.
        while places.wrapping_sub(at) >= 4 * lanes {
            let place = text.add(at);
            let near = rt::x86::_mm256_or_si256(
                pairs(place, distance, first_everywhere, last_everywhere),
                pairs(place.add(lanes), distance, first_everywhere, last_everywhere),
            );
            let far = rt::x86::_mm256_or_si256(
                pairs(place.add(2 * lanes), distance, first_everywhere, last_everywhere),
                pairs(place.add(3 * lanes), distance, first_everywhere, last_everywhere),
            );
            if rt::x86::_mm256_movemask_epi8(rt::x86::_mm256_or_si256(near, far)) != 0 {
                break;
            }
            at = at.wrapping_add(4 * lanes);
        }
        let end = at.wrapping_add(4 * lanes).min(places);
        while at < end {
            if places.wrapping_sub(at) < lanes && !is_short {
                // Some of these have been asked before.
                at = places.wrapping_sub(lanes);
            }
            // The lowest bit of a character stands for its place.
            let mut mask =
                rt::x86::_mm256_movemask_epi8(pairs(text.add(at), distance, first_everywhere, last_everywhere)) as u32
                    & if size_of::<S>() == 1 { 0xffff_ffff } else { 0x5555_5555 };
            while mask != 0 {
                let found = at.wrapping_add(mask.trailing_zeros() as usize / size_of::<S>());
                // Only behind a short text.
                if found >= places {
                    break;
                }
                let cost = compare(pattern, text.add(found), length);
                if cost == 0 {
                    return Ok(found);
                }
                patience.was_wrong(cost);
                mask &= mask.wrapping_sub(1);
            }
            at = at.wrapping_add(lanes);
        }
        if at >= places {
            return Ok(NOWHERE);
        }
        if !patience.goes_on(at) {
            return Err(at);
        }
    }
}
