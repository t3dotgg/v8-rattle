// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-comparator.cc, src/objects/string-comparator.h

use crate::src::objects::string::{ConsStringIterator, SharedStringAccessGuardIfNeeded, String};
use crate::src::objects::tagged::Tagged;
use crate::src::utils::utils::compare_chars_equal;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringComparator {
    pub state_1: StringComparatorState,
    pub state_2: StringComparatorState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringComparatorState {
    pub iter: ConsStringIterator,
    pub is_one_byte: bool,
    pub length: i32,
    pub buffer8: *const u8,
}

impl StringComparatorState {
    #[inline(always)]
    pub unsafe fn buffer16(&self) -> *mut *const u16 { &raw const self.buffer8 as *mut *const u16 }
}

impl StringComparatorState {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConsStringIterator::construct(&raw mut (*this).iter);
        (*this).is_one_byte = true;
        (*this).length = 0;
        (*this).buffer8 = std::ptr::null::<u8>();
    }

    #[inline]
    pub unsafe fn visit_one_byte_string(this: *mut Self, chars: *const u8, length: i32) {
        (*this).is_one_byte = true;
        (*this).buffer8 = chars;
        (*this).length = length;
    }

    #[inline]
    pub unsafe fn visit_two_byte_string(this: *mut Self, chars: *const u16, length: i32) {
        (*this).is_one_byte = false;
        *(*this).buffer16() = chars;
        (*this).length = length;
    }
}

impl StringComparator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StringComparatorState::construct(&raw mut (*this).state_1);
        StringComparatorState::construct(&raw mut (*this).state_2);
    }

    #[inline]
    pub unsafe fn equals_u8_u8(
        state_1: *mut StringComparatorState,
        state_2: *mut StringComparatorState,
        to_check: i32,
    ) -> bool {
        let a = (*state_1).buffer8;
        let b = (*state_2).buffer8;
        compare_chars_equal::<u8, u8>(a, b, to_check as usize)
    }

    #[inline]
    pub unsafe fn equals_u8_u16(
        state_1: *mut StringComparatorState,
        state_2: *mut StringComparatorState,
        to_check: i32,
    ) -> bool {
        let a = (*state_1).buffer8;
        let b = (*state_2).buffer8 as *const u16;
        compare_chars_equal::<u8, u16>(a, b, to_check as usize)
    }

    #[inline]
    pub unsafe fn equals_u16_u8(
        state_1: *mut StringComparatorState,
        state_2: *mut StringComparatorState,
        to_check: i32,
    ) -> bool {
        let a = (*state_1).buffer8 as *const u16;
        let b = (*state_2).buffer8;
        compare_chars_equal::<u16, u8>(a, b, to_check as usize)
    }

    #[inline]
    pub unsafe fn equals_u16_u16(
        state_1: *mut StringComparatorState,
        state_2: *mut StringComparatorState,
        to_check: i32,
    ) -> bool {
        let a = (*state_1).buffer8 as *const u16;
        let b = (*state_2).buffer8 as *const u16;
        compare_chars_equal::<u16, u16>(a, b, to_check as usize)
    }
}

pub trait VisitOneByteString: Sized {
    unsafe fn visit_one_byte_string(this: *mut Self, chars: *const u8, length: i32);
}

impl VisitOneByteString for StringComparatorState {
    #[inline(always)]
    unsafe fn visit_one_byte_string(this: *mut Self, chars: *const u8, length: i32) {
        StringComparatorState::visit_one_byte_string(this, chars, length)
    }
}

pub trait VisitTwoByteString: Sized {
    unsafe fn visit_two_byte_string(this: *mut Self, chars: *const u16, length: i32);
}

impl VisitTwoByteString for StringComparatorState {
    #[inline(always)]
    unsafe fn visit_two_byte_string(this: *mut Self, chars: *const u16, length: i32) {
        StringComparatorState::visit_two_byte_string(this, chars, length)
    }
}

impl StringComparatorState {
    pub unsafe fn init(
        this: *mut Self,
        mut string: Tagged<String>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) {
        let cons_string = String::visit_flat_visitor::<Self>(this, string, 0, access_guard);
        ConsStringIterator::reset(&raw mut (*this).iter, cons_string, 0);
        if !cons_string.base.is_null() {
            let mut offset: u32 = 0;
            string = ConsStringIterator::next(&raw mut (*this).iter, &raw mut offset);
            // We are resetting the iterator with zero offset, so we should never have
            // a per-segment offset.
            String::visit_flat_visitor::<Self>(this, string, 0, access_guard);
        }
    }

    pub unsafe fn advance(this: *mut Self, consumed: i32, access_guard: *const SharedStringAccessGuardIfNeeded) {
        // Still in buffer.
        if (*this).length != consumed {
            if (*this).is_one_byte {
                (*this).buffer8 = (*this).buffer8.offset(consumed as isize);
            } else {
                let p = (*this).buffer16();
                *p = (*p).offset(consumed as isize);
            }
            (*this).length = (*this).length.wrapping_sub(consumed);
            return;
        }
        // Advance state.
        let mut offset: u32 = 0;
        let next = ConsStringIterator::next(&raw mut (*this).iter, &raw mut offset);
        String::visit_flat_visitor::<Self>(this, next, 0, access_guard);
    }
}

impl StringComparator {
    pub unsafe fn equals_string(
        this: *mut Self,
        string_1: Tagged<String>,
        string_2: Tagged<String>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        let mut length = String::length(string_1.arrow()) as i32;
        StringComparatorState::init(&raw mut (*this).state_1, string_1, access_guard);
        StringComparatorState::init(&raw mut (*this).state_2, string_2, access_guard);
        loop {
            let to_check = (*this).state_1.length.min((*this).state_2.length);
            let is_equal: bool = if (*this).state_1.is_one_byte {
                if (*this).state_2.is_one_byte {
                    Self::equals_u8_u8(&raw mut (*this).state_1, &raw mut (*this).state_2, to_check)
                } else {
                    Self::equals_u8_u16(&raw mut (*this).state_1, &raw mut (*this).state_2, to_check)
                }
            } else if (*this).state_2.is_one_byte {
                Self::equals_u16_u8(&raw mut (*this).state_1, &raw mut (*this).state_2, to_check)
            } else {
                Self::equals_u16_u16(&raw mut (*this).state_1, &raw mut (*this).state_2, to_check)
            };
            // Looping done.
            if !is_equal {
                return false;
            }
            length = length.wrapping_sub(to_check);
            // Exit condition. Strings are equal.
            if length == 0 {
                return true;
            }
            StringComparatorState::advance(&raw mut (*this).state_1, to_check, access_guard);
            StringComparatorState::advance(&raw mut (*this).state_2, to_check, access_guard);
        }
    }
}
