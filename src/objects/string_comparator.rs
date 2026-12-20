// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-comparator.cc, src/objects/string-comparator.h

use crate::src::objects::string::{ConsStringIterator, SharedStringAccessGuardIfNeeded, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::utils::utils::{
    CompareCharsEqual_u16_u16, CompareCharsEqual_u16_u8, CompareCharsEqual_u8_u16, CompareCharsEqual_u8_u8,
};

impl StringComparator_State {
    pub unsafe fn Init(
        this: *mut Self,
        mut string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) {
        let cons_string = String_::VisitFlat_State(this, string, 0, access_guard);
        ConsStringIterator::Reset(&raw mut (*this).iter_, cons_string, 0);
        if !cons_string.base.is_null() {
            let mut offset: u32 = 0;
            string = ConsStringIterator::Next(&raw mut (*this).iter_, &raw mut offset);
            // We are resetting the iterator with zero offset, so we should never have
            // a per-segment offset.
            String_::VisitFlat_State(this, string, 0, access_guard);
        }
    }

    pub unsafe fn Advance(this: *mut Self, consumed: i32, access_guard: *const SharedStringAccessGuardIfNeeded) {
        // Still in buffer.
        if (*this).length_ != consumed {
            if (*this).is_one_byte_ {
                (*this).buffer8_ = (*this).buffer8_.offset(consumed as isize);
            } else {
                let p_1 = (*this).buffer16_();
                *p_1 = (*p_1).offset(consumed as isize);
            }
            (*this).length_ = (*this).length_.wrapping_sub(consumed);
            return;
        }
        // Advance state.
        let mut offset: u32 = 0;
        let next = ConsStringIterator::Next(&raw mut (*this).iter_, &raw mut offset);
        String_::VisitFlat_State(this, next, 0, access_guard);
    }
}

impl StringComparator {
    pub unsafe fn Equals(
        this: *mut Self,
        string_1: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        string_2: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        let mut length = String_::length(string_1.op_arrow()) as i32;
        StringComparator_State::Init(&raw mut (*this).state_1_, string_1, access_guard);
        StringComparator_State::Init(&raw mut (*this).state_2_, string_2, access_guard);
        loop {
            let to_check = (*this).state_1_.length_.min((*this).state_2_.length_);
            let is_equal: bool = if (*this).state_1_.is_one_byte_ {
                if (*this).state_2_.is_one_byte_ {
                    Self::Equals_u8_u8(&raw mut (*this).state_1_, &raw mut (*this).state_2_, to_check)
                } else {
                    Self::Equals_u8_u16(&raw mut (*this).state_1_, &raw mut (*this).state_2_, to_check)
                }
            } else if (*this).state_2_.is_one_byte_ {
                Self::Equals_u16_u8(&raw mut (*this).state_1_, &raw mut (*this).state_2_, to_check)
            } else {
                Self::Equals_u16_u16(&raw mut (*this).state_1_, &raw mut (*this).state_2_, to_check)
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
            StringComparator_State::Advance(&raw mut (*this).state_1_, to_check, access_guard);
            StringComparator_State::Advance(&raw mut (*this).state_2_, to_check, access_guard);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringComparator {
    pub state_1_: StringComparator_State,
    pub state_2_: StringComparator_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringComparator_State {
    pub iter_: ConsStringIterator,
    pub is_one_byte_: bool,
    pub length_: i32,
    pub buffer8_: *const u8,
}

impl StringComparator_State {
    #[inline(always)]
    pub unsafe fn buffer16_(&self) -> *mut *const u16 { (&raw const *self as *mut u8).add(288) as *mut *const u16 }
}

impl StringComparator_State {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ConsStringIterator::ctor(&raw mut (*this).iter_);
        (*this).is_one_byte_ = true;
        (*this).length_ = 0;
        (*this).buffer8_ = std::ptr::null::<u8>();
    }

    #[inline]
    pub unsafe fn VisitOneByteString(this: *mut Self, chars: *const u8, length: i32) {
        (*this).is_one_byte_ = true;
        (*this).buffer8_ = chars;
        (*this).length_ = length;
    }

    #[inline]
    pub unsafe fn VisitTwoByteString(this: *mut Self, chars: *const u16, length: i32) {
        (*this).is_one_byte_ = false;
        *(*this).buffer16_() = chars;
        (*this).length_ = length;
    }
}

impl StringComparator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StringComparator_State::ctor(&raw mut (*this).state_1_);
        StringComparator_State::ctor(&raw mut (*this).state_2_);
    }

    #[inline]
    pub unsafe fn Equals_u8_u8(
        state_1: *mut StringComparator_State,
        state_2: *mut StringComparator_State,
        to_check: i32,
    ) -> bool {
        let a = (*state_1).buffer8_;
        let b = (*state_2).buffer8_;
        CompareCharsEqual_u8_u8(a, b, to_check as usize)
    }

    #[inline]
    pub unsafe fn Equals_u8_u16(
        state_1: *mut StringComparator_State,
        state_2: *mut StringComparator_State,
        to_check: i32,
    ) -> bool {
        let a = (*state_1).buffer8_;
        let b = (*state_2).buffer8_ as *const u16;
        CompareCharsEqual_u8_u16(a, b, to_check as usize)
    }

    #[inline]
    pub unsafe fn Equals_u16_u8(
        state_1: *mut StringComparator_State,
        state_2: *mut StringComparator_State,
        to_check: i32,
    ) -> bool {
        let a = (*state_1).buffer8_ as *const u16;
        let b = (*state_2).buffer8_;
        CompareCharsEqual_u16_u8(a, b, to_check as usize)
    }

    #[inline]
    pub unsafe fn Equals_u16_u16(
        state_1: *mut StringComparator_State,
        state_2: *mut StringComparator_State,
        to_check: i32,
    ) -> bool {
        let a = (*state_1).buffer8_ as *const u16;
        let b = (*state_2).buffer8_ as *const u16;
        CompareCharsEqual_u16_u16(a, b, to_check as usize)
    }
}
