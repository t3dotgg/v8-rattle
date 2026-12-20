// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/reglist-base.h

use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::register_base::RegisterBase_XMMRegister_16;
use crate::src::codegen::reglist_base::RegListBase_XMMRegister;
use crate::src::codegen::x64::register_x64::XMMRegister;
use crate::src::copies::base::bits::CountLeadingZeros_u16_16;

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn last(self) -> XMMRegister {
        rt::check!(!self.is_empty(), V8_Fatal, c"!is_empty()");
        let last_code = (8 * size_of::<u16>() - 1).wrapping_sub(CountLeadingZeros_u16_16(self.regs_) as usize) as i32;
        RegisterBase_XMMRegister_16::from_code(last_code as i8)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegListBase_XMMRegister_ReverseIterator {
    pub remaining_: RegListBase_XMMRegister,
}

impl RegListBase_XMMRegister_ReverseIterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> XMMRegister { (*this).remaining_.last() }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        RegListBase_XMMRegister::clear(&raw mut (*this).remaining_, (*this).remaining_.last());
        this
    }

    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: Self) -> bool { (*this).remaining_.op_ne(other.remaining_) }

    #[inline]
    pub unsafe fn new(remaining: RegListBase_XMMRegister) -> Self { Self { remaining_: remaining } }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn rbegin(self) -> RegListBase_XMMRegister_ReverseIterator {
        RegListBase_XMMRegister_ReverseIterator::new(self)
    }

    #[inline]
    pub unsafe fn rend(self) -> RegListBase_XMMRegister_ReverseIterator {
        RegListBase_XMMRegister_ReverseIterator::new(Self::new())
    }
}
