// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/unicode.h

use crate::lib::__format::extended_grapheme_cluster_table::{__get_property, __property, __property_};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_sub_T_T_218_d2053, __wrap_iter};
use crate::lib::__utility::unreachable::__libcpp_unreachable;
use crate::test_::shared::copies::lib::__bit::countl::countl_one_u8;

/// Helper struct for the result of a consume operation.
///
/// The status value for a correct code point is 0. This allows a valid value to
/// be used without masking.
/// When the decoding fails it know the number of code units affected. For the
/// current use-cases that value is not needed, therefore it is not stored.
/// The escape routine needs the number of code units for both a valid and
/// invalid character and keeps track of it itself. Doing it in this result
/// unconditionally would give some overhead when the value is unneeded.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __consume_result {
    pub bits: u32,
}

impl __consume_result {
    /// When __status == __ok it contains the decoded code point.
    /// Else it contains the replacement character U+FFFD
    #[inline(always)]
    pub unsafe fn __code_point(&self) -> u32 { rt::bits_get(&raw const self.bits, 0, 31) as u32 }

    #[inline(always)]
    pub unsafe fn set___code_point(&mut self, value: u32) { rt::bits_set(&raw mut self.bits, 0, 31, value as u32) }

    #[inline(always)]
    pub unsafe fn __status(&self) -> __consume_result_Enum {
        rt::bits_get(&raw const self.bits, 31, 1) as __consume_result_Enum
    }

    #[inline(always)]
    pub unsafe fn set___status(&mut self, value: __consume_result_Enum) {
        rt::bits_set(&raw mut self.bits, 31, 1, value as u32)
    }
}

pub type __consume_result_Enum = u32;
impl __consume_result {
    /// Consumed a well-formed code point.
    pub const __ok: __consume_result_Enum = 0;
    /// Encountered invalid UTF-8
    pub const __error: __consume_result_Enum = 1;
}

/// The error of a consume operation.
///
/// This sets the code point to the replacement character. This code point does
/// not participate in the grapheme clustering, so grapheme clustering code can
/// ignore the error status and always use the code point.
pub const __consume_result_error: __consume_result = __consume_result { bits: 2147549181 };

#[inline]
pub unsafe fn __is_surrogate(__value: u32) -> bool { __value >= 0xd800 && __value <= 0xdfff }

#[inline]
pub unsafe fn __is_code_point(__value: u32) -> bool { __value <= 0x10ffff }

#[inline]
pub unsafe fn __is_continuation___wrap_iter_const_i8_ptr(mut __char: __wrap_iter<*const i8>, mut __count: i32) -> bool {
    loop {
        if (*__char.op_deref() as i32 & 0b1100_0000) != 0b1000_0000 {
            return false;
        }
        __count = __count.wrapping_sub(1);
        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __char);
        if __count == 0 {
            break;
        }
    }
    true
}

/// UTF-8 specialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __code_point_view_i8 {
    pub __first_: __wrap_iter<*const i8>,
    pub __last_: __wrap_iter<*const i8>,
}

impl __code_point_view_i8 {
    #[inline]
    pub unsafe fn new(__first: __wrap_iter<*const i8>, __last: __wrap_iter<*const i8>) -> Self {
        Self { __first_: __first, __last_: __last }
    }

    #[inline]
    pub unsafe fn __at_end(this: *const Self) -> bool { __Cr_op_eq_T_T_1f82b::<i8>((*this).__first_, (*this).__last_) }

    #[inline]
    pub unsafe fn __position(self) -> __wrap_iter<*const i8> { self.__first_ }

    /// https://www.unicode.org/versions/latest/ch03.pdf#G7404
    /// Based on Table 3-7, Well-Formed UTF-8 Byte Sequences
    ///
    /// Code Points        First Byte Second Byte Third Byte Fourth Byte  Remarks
    /// U+0000..U+007F     00..7F                                         U+0000..U+007F 1 code unit range
    ///                    C0..C1     80..BF                              invalid overlong encoding
    /// U+0080..U+07FF     C2..DF     80..BF                              U+0080..U+07FF 2 code unit range
    ///                    E0         80..9F      80..BF                  invalid overlong encoding
    /// U+0800..U+0FFF     E0         A0..BF      80..BF                  U+0800..U+FFFF 3 code unit range
    /// U+1000..U+CFFF     E1..EC     80..BF      80..BF
    /// U+D000..U+D7FF     ED         80..9F      80..BF
    /// U+D800..U+DFFF     ED         A0..BF      80..BF                  invalid encoding of surrogate code point
    /// U+E000..U+FFFF     EE..EF     80..BF      80..BF
    ///                    F0         80..8F      80..BF     80..BF       invalid overlong encoding
    /// U+10000..U+3FFFF   F0         90..BF      80..BF     80..BF       U+10000..U+10FFFF 4 code unit range
    /// U+40000..U+FFFFF   F1..F3     80..BF      80..BF     80..BF
    /// U+100000..U+10FFFF F4         80..8F      80..BF     80..BF
    ///                    F4         90..BF      80..BF     80..BF       U+110000.. invalid code point range
    ///
    /// Unlike other parsers, these invalid entries are tested after decoding.
    /// - The parser always needs to consume these code units
    /// - The code is optimized for well-formed UTF-8
    #[inline]
    pub unsafe fn __consume(this: *mut Self) -> __consume_result {
        // Based on the number of leading 1 bits the number of code units in the
        // code point can be determined. See
        // https://en.wikipedia.org/wiki/UTF-8#Encoding
        match countl_one_u8(*(*this).__first_.op_deref() as u8) {
            0 => {
                return {
                    let mut v_1 = rt::room!(__consume_result);
                    v_1.bits = 0;
                    v_1.set___code_point(
                        *__wrap_iter::<*const i8>::__Cr_op_post_inc_i32_051b7(&raw mut (*this).__first_, 0).op_deref()
                            as u8 as u32,
                    );
                    v_1.set___status(__consume_result::__ok);
                    v_1
                };
            }
            2 => 'switch: {
                if __Cr_op_sub_T_T_218_d2053::<i8>((*this).__last_, (*this).__first_) < 2
                    || !__is_continuation___wrap_iter_const_i8_ptr((*this).__first_.__Cr_op_add_isize_const_3e81d(1), 1)
                {
                    break 'switch;
                }
                let mut value = (*__wrap_iter::<*const i8>::__Cr_op_post_inc_i32_051b7(&raw mut (*this).__first_, 0)
                    .op_deref() as u8
                    & 0x1f) as u32;
                value <<= 6;
                value |= (*__wrap_iter::<*const i8>::__Cr_op_post_inc_i32_051b7(&raw mut (*this).__first_, 0).op_deref()
                    as u8
                    & 0x3f) as u32;
                // These values should be encoded in 1 UTF-8 code unit.
                if value < 0x0080 {
                    return __consume_result_error;
                }
                return {
                    let mut v_2 = rt::room!(__consume_result);
                    v_2.bits = 0;
                    v_2.set___code_point(value);
                    v_2
                };
            }
            3 => 'switch: {
                if __Cr_op_sub_T_T_218_d2053::<i8>((*this).__last_, (*this).__first_) < 3
                    || !__is_continuation___wrap_iter_const_i8_ptr((*this).__first_.__Cr_op_add_isize_const_3e81d(1), 2)
                {
                    break 'switch;
                }
                let mut value_2 = (*__wrap_iter::<*const i8>::__Cr_op_post_inc_i32_051b7(&raw mut (*this).__first_, 0)
                    .op_deref() as u8
                    & 0x0f) as u32;
                value_2 <<= 6;
                value_2 |= (*__wrap_iter::<*const i8>::__Cr_op_post_inc_i32_051b7(&raw mut (*this).__first_, 0)
                    .op_deref() as u8
                    & 0x3f) as u32;
                value_2 <<= 6;
                value_2 |= (*__wrap_iter::<*const i8>::__Cr_op_post_inc_i32_051b7(&raw mut (*this).__first_, 0)
                    .op_deref() as u8
                    & 0x3f) as u32;
                // These values should be encoded in 1 or 2 UTF-8 code units.
                if value_2 < 0x0800 {
                    return __consume_result_error;
                }
                // A surrogate value is always encoded in 3 UTF-8 code units.
                if __is_surrogate(value_2) {
                    return __consume_result_error;
                }
                return {
                    let mut v_3 = rt::room!(__consume_result);
                    v_3.bits = 0;
                    v_3.set___code_point(value_2);
                    v_3
                };
            }
            4 => 'switch: {
                if __Cr_op_sub_T_T_218_d2053::<i8>((*this).__last_, (*this).__first_) < 4
                    || !__is_continuation___wrap_iter_const_i8_ptr((*this).__first_.__Cr_op_add_isize_const_3e81d(1), 3)
                {
                    break 'switch;
                }
                let mut value_3 = (*__wrap_iter::<*const i8>::__Cr_op_post_inc_i32_051b7(&raw mut (*this).__first_, 0)
                    .op_deref() as u8
                    & 7) as u32;
                value_3 <<= 6;
                value_3 |= (*__wrap_iter::<*const i8>::__Cr_op_post_inc_i32_051b7(&raw mut (*this).__first_, 0)
                    .op_deref() as u8
                    & 0x3f) as u32;
                value_3 <<= 6;
                value_3 |= (*__wrap_iter::<*const i8>::__Cr_op_post_inc_i32_051b7(&raw mut (*this).__first_, 0)
                    .op_deref() as u8
                    & 0x3f) as u32;
                value_3 <<= 6;
                value_3 |= (*__wrap_iter::<*const i8>::__Cr_op_post_inc_i32_051b7(&raw mut (*this).__first_, 0)
                    .op_deref() as u8
                    & 0x3f) as u32;
                // These values should be encoded in 1, 2, or 3 UTF-8 code units.
                if value_3 < 0x10000 {
                    return __consume_result_error;
                }
                // A value too large is always encoded in 4 UTF-8 code units.
                if !__is_code_point(value_3) {
                    return __consume_result_error;
                }
                return {
                    let mut v_4 = rt::room!(__consume_result);
                    v_4.bits = 0;
                    v_4.set___code_point(value_3);
                    v_4
                };
            }
            _ => {}
        }
        // An invalid number of leading ones can be garbage or a code unit in the
        // middle of a code point. By consuming one code unit the parser may get
        // "in sync" after a few code units.
        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut (*this).__first_);
        __consume_result_error
    }
}

/// State machine to implement the Extended Grapheme Cluster Boundary
///
/// The exact rules may change between Unicode versions.
/// This implements the extended rules see
/// https://www.unicode.org/reports/tr29/#Grapheme_Cluster_Boundaries
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __extended_grapheme_cluster_break {
    pub __prev_code_point_: u32,
    pub __prev_property_: __property,
    pub __active_rule_: __extended_grapheme_cluster_break___rule,
    pub __GB11_emoji_state_: __extended_grapheme_cluster_break___GB11_emoji_state,
    pub __GB9c_indic_conjunct_break_state_: __extended_grapheme_cluster_break___GB9c_indic_conjunct_break_state,
}

impl __extended_grapheme_cluster_break {
    #[inline]
    pub unsafe fn new(__first_code_point: u32) -> Self {
        let mut this = Self {
            __prev_code_point_: __first_code_point,
            __prev_property_: __get_property(__first_code_point),
            __active_rule_: __extended_grapheme_cluster_break___rule_::__none,
            __GB11_emoji_state_: __extended_grapheme_cluster_break___gb11_emoji_state::__Extended_Pictographic,
            __GB9c_indic_conjunct_break_state_:
                __extended_grapheme_cluster_break___gb9c_indic_conjunct_break_state::__Consonant,
        };
        // Initializes the active rule.
        if this.__prev_property_ == __property_::__Extended_Pictographic {
            this.__active_rule_ = __extended_grapheme_cluster_break___rule_::__GB11_emoji;
        } else if this.__prev_property_ == __property_::__Regional_Indicator {
            this.__active_rule_ = __extended_grapheme_cluster_break___rule_::__GB12_GB13_regional_indicator;
        } else if crate::lib::__format::indic_conjunct_break_table::__get_property(__first_code_point)
            == crate::lib::__format::indic_conjunct_break_table::__property_::__Consonant
        {
            this.__active_rule_ = __extended_grapheme_cluster_break___rule_::__GB9c_indic_conjunct_break;
        }
        this
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, __next_code_point: u32) -> bool {
        let next_property = __get_property(__next_code_point);
        let result = Self::__evaluate(this, __next_code_point, next_property);
        (*this).__prev_code_point_ = __next_code_point;
        (*this).__prev_property_ = next_property;
        result
    }

    /// The code point whose break propery are considered during the next
    /// evaluation cyle.
    #[inline]
    pub unsafe fn __current_code_point(this: *const Self) -> u32 { (*this).__prev_code_point_ }

    // The naming of the identifiers matches the Unicode standard.
    // NOLINTBEGIN(readability-identifier-naming)

    #[inline]
    pub unsafe fn __evaluate(this: *mut Self, __next_code_point: u32, __next_property: __property) -> bool {
        match (*this).__active_rule_ {
            __extended_grapheme_cluster_break___rule_::__none => {
                return Self::__evaluate_none(this, __next_code_point, __next_property);
            }
            __extended_grapheme_cluster_break___rule_::__GB9c_indic_conjunct_break => {
                return Self::__evaluate_GB9c_indic_conjunct_break(this, __next_code_point, __next_property);
            }
            __extended_grapheme_cluster_break___rule_::__GB11_emoji => {
                return Self::__evaluate_GB11_emoji(this, __next_code_point, __next_property);
            }
            __extended_grapheme_cluster_break___rule_::__GB12_GB13_regional_indicator => {
                return Self::__evaluate_GB12_GB13_regional_indicator(this, __next_code_point, __next_property);
            }
            _ => {}
        }
        __libcpp_unreachable()
    }

    #[inline]
    pub unsafe fn __evaluate_none(this: *mut Self, __next_code_point: u32, __next_property: __property) -> bool {
        // *** Break at the start and end of text, unless the text is empty. ***

        // *** Do not break between a CR and LF. Otherwise, break before and after controls. ***
        // GB3
        if (*this).__prev_property_ == __property_::__CR && __next_property == __property_::__LF {
            return false;
        }
        // GB4
        if (*this).__prev_property_ == __property_::__Control
            || (*this).__prev_property_ == __property_::__CR
            || (*this).__prev_property_ == __property_::__LF
        {
            return true;
        }
        // GB5
        if __next_property == __property_::__Control
            || __next_property == __property_::__CR
            || __next_property == __property_::__LF
        {
            return true;
        }
        // *** Do not break Hangul syllable sequences. ***
        // GB6
        if (*this).__prev_property_ == __property_::__L
            && (__next_property == __property_::__L
                || __next_property == __property_::__V
                || __next_property == __property_::__LV
                || __next_property == __property_::__LVT)
        {
            return false;
        }
        // GB7
        if ((*this).__prev_property_ == __property_::__LV || (*this).__prev_property_ == __property_::__V)
            && (__next_property == __property_::__V || __next_property == __property_::__T)
        {
            return false;
        }
        // GB8
        if ((*this).__prev_property_ == __property_::__LVT || (*this).__prev_property_ == __property_::__T)
            && __next_property == __property_::__T
        {
            return false;
        }
        // *** Do not break before extending characters or ZWJ. ***
        if __next_property == __property_::__Extend || __next_property == __property_::__ZWJ {
            // GB9
            return false;
        }
        // *** Do not break before SpacingMarks, or after Prepend characters. ***
        // GB9a
        if __next_property == __property_::__SpacingMark {
            return false;
        }
        // GB9b
        if (*this).__prev_property_ == __property_::__Prepend {
            return false;
        }
        // *** Do not break within certain combinations with Indic_Conjunct_Break (InCB)=Linker. ***
        if crate::lib::__format::indic_conjunct_break_table::__get_property(__next_code_point)
            == crate::lib::__format::indic_conjunct_break_table::__property_::__Consonant
        {
            (*this).__active_rule_ = __extended_grapheme_cluster_break___rule_::__GB9c_indic_conjunct_break;
            (*this).__GB9c_indic_conjunct_break_state_ =
                __extended_grapheme_cluster_break___gb9c_indic_conjunct_break_state::__Consonant;
            return true;
        }
        // *** Do not break within emoji modifier sequences or emoji zwj sequences. ***
        if __next_property == __property_::__Extended_Pictographic {
            (*this).__active_rule_ = __extended_grapheme_cluster_break___rule_::__GB11_emoji;
            (*this).__GB11_emoji_state_ = __extended_grapheme_cluster_break___gb11_emoji_state::__Extended_Pictographic;
            return true;
        }
        // *** Do not break within emoji flag sequences ***

        // That is, do not break between regional indicator (RI) symbols if there
        // is an odd number of RI characters before the break point.
        if __next_property == __property_::__Regional_Indicator {
            // GB12 + GB13
            (*this).__active_rule_ = __extended_grapheme_cluster_break___rule_::__GB12_GB13_regional_indicator;
            return true;
        }
        // *** Otherwise, break everywhere. ***
        // GB999
        true
    }

    #[inline]
    pub unsafe fn __evaluate_GB9c_indic_conjunct_break(
        this: *mut Self,
        __next_code_point: u32,
        __next_property: __property,
    ) -> bool {
        let break_ = crate::lib::__format::indic_conjunct_break_table::__get_property(__next_code_point);
        if break_ == crate::lib::__format::indic_conjunct_break_table::__property_::__none {
            (*this).__active_rule_ = __extended_grapheme_cluster_break___rule_::__none;
            return Self::__evaluate_none(this, __next_code_point, __next_property);
        }
        match (*this).__GB9c_indic_conjunct_break_state_ {
            __extended_grapheme_cluster_break___gb9c_indic_conjunct_break_state::__Consonant => {
                if break_ == crate::lib::__format::indic_conjunct_break_table::__property_::__Extend {
                    return false;
                }
                if break_ == crate::lib::__format::indic_conjunct_break_table::__property_::__Linker {
                    (*this).__GB9c_indic_conjunct_break_state_ =
                        __extended_grapheme_cluster_break___gb9c_indic_conjunct_break_state::__Linker;
                    return false;
                }
                (*this).__active_rule_ = __extended_grapheme_cluster_break___rule_::__none;
                return Self::__evaluate_none(this, __next_code_point, __next_property);
            }
            __extended_grapheme_cluster_break___gb9c_indic_conjunct_break_state::__Linker => {
                if break_ == crate::lib::__format::indic_conjunct_break_table::__property_::__Extend {
                    return false;
                }
                if break_ == crate::lib::__format::indic_conjunct_break_table::__property_::__Linker {
                    return false;
                }
                if break_ == crate::lib::__format::indic_conjunct_break_table::__property_::__Consonant {
                    (*this).__GB9c_indic_conjunct_break_state_ =
                        __extended_grapheme_cluster_break___gb9c_indic_conjunct_break_state::__Consonant;
                    return false;
                }
                (*this).__active_rule_ = __extended_grapheme_cluster_break___rule_::__none;
                return Self::__evaluate_none(this, __next_code_point, __next_property);
            }
            _ => {}
        }
        __libcpp_unreachable()
    }

    #[inline]
    pub unsafe fn __evaluate_GB11_emoji(this: *mut Self, __next_code_point: u32, __next_property: __property) -> bool {
        let on_1 = (*this).__GB11_emoji_state_;
        match on_1 {
            __extended_grapheme_cluster_break___gb11_emoji_state::__Extended_Pictographic
            | __extended_grapheme_cluster_break___gb11_emoji_state::__Extend => {
                if on_1 == __extended_grapheme_cluster_break___gb11_emoji_state::__Extended_Pictographic {
                    if __next_property == __property_::__Extend {
                        (*this).__GB11_emoji_state_ = __extended_grapheme_cluster_break___gb11_emoji_state::__Extend;
                        return false;
                    }
                }
                if __next_property == __property_::__ZWJ {
                    (*this).__GB11_emoji_state_ = __extended_grapheme_cluster_break___gb11_emoji_state::__ZWJ;
                    return false;
                }
                if __next_property == __property_::__Extend {
                    return false;
                }
                (*this).__active_rule_ = __extended_grapheme_cluster_break___rule_::__none;
                return Self::__evaluate_none(this, __next_code_point, __next_property);
            }
            __extended_grapheme_cluster_break___gb11_emoji_state::__ZWJ => {
                if __next_property == __property_::__Extended_Pictographic {
                    (*this).__GB11_emoji_state_ =
                        __extended_grapheme_cluster_break___gb11_emoji_state::__Extended_Pictographic;
                    return false;
                }
                (*this).__active_rule_ = __extended_grapheme_cluster_break___rule_::__none;
                return Self::__evaluate_none(this, __next_code_point, __next_property);
            }
            _ => {}
        }
        __libcpp_unreachable()
    }

    #[inline]
    pub unsafe fn __evaluate_GB12_GB13_regional_indicator(
        this: *mut Self,
        __next_code_point: u32,
        __next_property: __property,
    ) -> bool {
        (*this).__active_rule_ = __extended_grapheme_cluster_break___rule_::__none;
        if __next_property == __property_::__Regional_Indicator {
            return false;
        }
        Self::__evaluate_none(this, __next_code_point, __next_property)
    }
}

pub type __extended_grapheme_cluster_break___rule = i32;
pub mod __extended_grapheme_cluster_break___rule_ {
    pub const __none: i32 = 0;
    pub const __GB9c_indic_conjunct_break: i32 = 1;
    pub const __GB11_emoji: i32 = 2;
    pub const __GB12_GB13_regional_indicator: i32 = 3;
}

pub type __extended_grapheme_cluster_break___GB11_emoji_state = i32;
pub mod __extended_grapheme_cluster_break___gb11_emoji_state {
    pub const __Extended_Pictographic: i32 = 0;
    pub const __Extend: i32 = 1;
    pub const __ZWJ: i32 = 2;
}

pub type __extended_grapheme_cluster_break___GB9c_indic_conjunct_break_state = i32;
pub mod __extended_grapheme_cluster_break___gb9c_indic_conjunct_break_state {
    pub const __Consonant: i32 = 0;
    pub const __Linker: i32 = 1;
}

/// Helper class to extract an extended grapheme cluster from a Unicode character range.
///
/// This function is used to determine the column width of an extended grapheme
/// cluster. In order to do that only the first code point is evaluated.
/// Therefore only this code point is extracted.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __extended_grapheme_cluster_view_i8 {
    pub __code_point_view_: __code_point_view_i8,
    pub __at_break_: __extended_grapheme_cluster_break,
}

impl __extended_grapheme_cluster_view_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __first: __wrap_iter<*const i8>, __last: __wrap_iter<*const i8>) {
        (*this).__code_point_view_ = __code_point_view_i8::new(__first, __last);
        let t_2 = __code_point_view_i8::__consume(&raw mut (*this).__code_point_view_);
        (*this).__at_break_ = __extended_grapheme_cluster_break::new(t_2.__code_point());
    }

    #[inline]
    pub unsafe fn __consume(this: *mut Self) -> __extended_grapheme_cluster_view_i8___cluster {
        let code_point = __extended_grapheme_cluster_break::__current_code_point(&raw const (*this).__at_break_);
        let mut position = (*this).__code_point_view_.__position();
        while !__code_point_view_i8::__at_end(&raw const (*this).__code_point_view_) {
            let t_2 = __code_point_view_i8::__consume(&raw mut (*this).__code_point_view_);
            if __extended_grapheme_cluster_break::call(&raw mut (*this).__at_break_, t_2.__code_point()) {
                break;
            }
            position = (*this).__code_point_view_.__position();
        }
        __extended_grapheme_cluster_view_i8___cluster { __code_point_: code_point, __last_: position }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __extended_grapheme_cluster_view_i8___cluster {
    /// The first code point of the extended grapheme cluster.
    ///
    /// The first code point is used to estimate the width of the extended
    /// grapheme cluster.
    pub __code_point_: u32,
    /// Points one beyond the last code unit in the extended grapheme cluster.
    ///
    /// It's expected the caller has the start position and thus can determine
    /// the code unit range of the extended grapheme cluster.
    pub __last_: __wrap_iter<*const i8>,
}
