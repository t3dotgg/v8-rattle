// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/reglist-base.h

use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::reglist_base::{RegListBase, RegListBase_ReverseIterator};
use crate::src::codegen::x64::register_x64::XMMRegister;
use crate::src::copies::base::bits::CountLeadingZeros_u16_16;

impl RegListBase<XMMRegister> {
    #[inline]
    pub unsafe fn internal_last_const_0057f(self) -> XMMRegister {
        rt::check!(!self.is_empty(), V8_Fatal, c"!is_empty()");
        let last_code = (8 * size_of::<u16>() - 1).wrapping_sub(CountLeadingZeros_u16_16(self.regs_) as usize) as i32;
        RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(last_code as i8)
    }
}

impl RegListBase_ReverseIterator<XMMRegister> {
    #[inline]
    pub unsafe fn internal_op_deref_7db8f(this: *mut Self) -> XMMRegister {
        (*this).remaining_.internal_last_const_0057f()
    }

    #[inline]
    pub unsafe fn internal_op_inc_36825(this: *mut Self) -> *mut Self {
        RegListBase::<XMMRegister>::clear_XMMRegister(
            &raw mut (*this).remaining_,
            (*this).remaining_.internal_last_const_0057f(),
        );
        this
    }
}
