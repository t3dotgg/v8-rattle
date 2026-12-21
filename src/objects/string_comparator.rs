// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-comparator.cc, src/objects/string-comparator.h

use crate::src::objects::string::{ConsStringIterator, SharedStringAccessGuardIfNeeded, String};
use crate::src::objects::tagged::Tagged;
use crate::src::utils::utils::compare_chars_equal;
use rt::{Place as _, Ptr, Text as _};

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
    pub buffer8: Ptr<u8>,
}

impl StringComparatorState {
    #[inline(always)]
    pub unsafe fn buffer16(&self) -> Ptr<Ptr<u16>> { Ptr::new(&raw const self.buffer8 as *mut Ptr<u16>) }
}

impl StringComparatorState {
    #[inline]
    pub unsafe fn construct(&self) {
        self.iter.construct();
        self.m().is_one_byte = true;
        self.m().length = 0;
        self.m().buffer8 = Ptr::null();
    }

    #[inline]
    pub unsafe fn visit_one_byte_string(&self, chars: Ptr<u8>, length: i32) {
        self.m().is_one_byte = true;
        self.m().buffer8 = chars;
        self.m().length = length;
    }

    #[inline]
    pub unsafe fn visit_two_byte_string(&self, chars: Ptr<u16>, length: i32) {
        self.m().is_one_byte = false;
        *self.buffer16().m() = chars;
        self.m().length = length;
    }
}

impl StringComparator {
    #[inline]
    pub unsafe fn construct(&self) {
        self.state_1.construct();
        self.state_2.construct();
    }

    #[inline]
    pub unsafe fn equals_u8_u8(
        state_1: Ptr<StringComparatorState>,
        state_2: Ptr<StringComparatorState>,
        to_check: i32,
    ) -> bool {
        let a = state_1.buffer8;
        let b = state_2.buffer8;
        compare_chars_equal(a, b, to_check as usize)
    }

    #[inline]
    pub unsafe fn equals_u8_u16(
        state_1: Ptr<StringComparatorState>,
        state_2: Ptr<StringComparatorState>,
        to_check: i32,
    ) -> bool {
        let a = state_1.buffer8;
        let b = state_2.buffer8.cast::<u16>();
        compare_chars_equal(a, b, to_check as usize)
    }

    #[inline]
    pub unsafe fn equals_u16_u8(
        state_1: Ptr<StringComparatorState>,
        state_2: Ptr<StringComparatorState>,
        to_check: i32,
    ) -> bool {
        let a = state_1.buffer8.cast::<u16>();
        let b = state_2.buffer8;
        compare_chars_equal(a, b, to_check as usize)
    }

    #[inline]
    pub unsafe fn equals_u16_u16(
        state_1: Ptr<StringComparatorState>,
        state_2: Ptr<StringComparatorState>,
        to_check: i32,
    ) -> bool {
        let a = state_1.buffer8.cast::<u16>();
        let b = state_2.buffer8.cast::<u16>();
        compare_chars_equal(a, b, to_check as usize)
    }
}

impl StringComparatorState {
    pub unsafe fn init(&self, mut string: Tagged<String>, access_guard: Ptr<SharedStringAccessGuardIfNeeded>) {
        let cons_string = String::visit_flat_visitor(self.p(), string, 0, access_guard);
        self.iter.reset(cons_string, 0);
        if !cons_string.base.is_null() {
            let mut offset: u32 = 0;
            string = self.iter.next(offset.p());
            // We are resetting the iterator with zero offset, so we should never have
            // a per-segment offset.
            rt::dcheck!(offset == 0);
            String::visit_flat_visitor(self.p(), string, 0, access_guard);
        }
    }

    pub unsafe fn advance(&self, consumed: i32, access_guard: Ptr<SharedStringAccessGuardIfNeeded>) {
        rt::dcheck!(consumed <= self.length);
        // Still in buffer.
        if self.length != consumed {
            if self.is_one_byte {
                self.m().buffer8 = self.buffer8.offset(consumed as isize);
            } else {
                let p = self.buffer16();
                *p.m() = (*p).offset(consumed as isize);
            }
            self.m().length = self.length.wrapping_sub(consumed);
            return;
        }
        // Advance state.
        let mut offset: u32 = 0;
        let next = self.iter.next(offset.p());
        rt::dcheck!(0 == offset);
        rt::dcheck!(!next.base.is_null());
        String::visit_flat_visitor(self.p(), next, 0, access_guard);
    }
}

impl StringComparator {
    pub unsafe fn equals_string(
        &self,
        string_1: Tagged<String>,
        string_2: Tagged<String>,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) -> bool {
        let mut length = string_1.length() as i32;
        self.state_1.init(string_1, access_guard);
        self.state_2.init(string_2, access_guard);
        loop {
            let to_check = self.state_1.length.min(self.state_2.length);
            rt::dcheck!(to_check > 0 && to_check <= length);
            let is_equal: bool = if self.state_1.is_one_byte {
                if self.state_2.is_one_byte {
                    Self::equals_u8_u8(self.state_1.p(), self.state_2.p(), to_check)
                } else {
                    Self::equals_u8_u16(self.state_1.p(), self.state_2.p(), to_check)
                }
            } else if self.state_2.is_one_byte {
                Self::equals_u16_u8(self.state_1.p(), self.state_2.p(), to_check)
            } else {
                Self::equals_u16_u16(self.state_1.p(), self.state_2.p(), to_check)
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
            self.state_1.advance(to_check, access_guard);
            self.state_2.advance(to_check, access_guard);
        }
    }
}
