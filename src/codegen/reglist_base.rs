// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/reglist-base.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::register_base::{
    RegisterBase_Register_16, RegisterBase_XMMRegister_16, op_shl_Register_const_i8_ptr,
    op_shl_XMMRegister_const_i8_ptr,
};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::copies::base::bits::{CountLeadingZeros_u16_16, CountPopulation_u16, CountTrailingZerosNonZero_u16_16};
use crate::src::copies::lib::initializer_list::{initializer_list_Register, initializer_list_XMMRegister};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegListBase_Register {
    pub regs_: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegListBase_XMMRegister {
    pub regs_: u16,
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn new() -> Self { Self { regs_: 0 } }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn new() -> Self { Self { regs_: 0 } }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn new_initializer_list_Register(regs: initializer_list_Register) -> Self {
        let mut this = Self { regs_: 0 };
        for reg in rt::values(regs.begin(), regs.end()) {
            Self::set(&raw mut this, reg);
        }
        this
    }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn new_initializer_list_XMMRegister(regs: initializer_list_XMMRegister) -> Self {
        let mut this = Self { regs_: 0 };
        for reg in rt::values(regs.begin(), regs.end()) {
            Self::set(&raw mut this, reg);
        }
        this
    }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn set(this: *mut Self, reg: Register) {
        if !reg.base.is_valid() {
            return;
        }
        (*this).regs_ |= 1i32.wrapping_shl(reg.base.code() as u32) as u16;
    }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn set(this: *mut Self, reg: XMMRegister) {
        if !reg.base.is_valid() {
            return;
        }
        (*this).regs_ |= 1i32.wrapping_shl(reg.base.code() as u32) as u16;
    }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn clear(this: *mut Self, reg: Register) {
        if !reg.base.is_valid() {
            return;
        }
        (*this).regs_ &= !1i32.wrapping_shl(reg.base.code() as u32) as u16;
    }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn clear(this: *mut Self, reg: XMMRegister) {
        if !reg.base.is_valid() {
            return;
        }
        (*this).regs_ &= !1i32.wrapping_shl(reg.base.code() as u32) as u16;
    }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn has(self, reg: Register) -> bool {
        if !reg.base.is_valid() {
            return false;
        }
        (self.regs_ as i32 & 1i32.wrapping_shl(reg.base.code() as u32)) != 0
    }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn has(self, reg: XMMRegister) -> bool {
        if !reg.base.is_valid() {
            return false;
        }
        (self.regs_ as i32 & 1i32.wrapping_shl(reg.base.code() as u32)) != 0
    }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.regs_ == 0 }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.regs_ == 0 }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn Count(self) -> u32 { CountPopulation_u16(self.regs_) }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn Count(self) -> u32 { CountPopulation_u16(self.regs_) }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn op_and(self, other: Self) -> Self { Self::new_u16(self.regs_ & other.regs_) }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn op_and(self, other: Self) -> Self { Self::new_u16(self.regs_ & other.regs_) }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn op_or(self, other: Self) -> Self { Self::new_u16(self.regs_ | other.regs_) }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn op_or(self, other: Self) -> Self { Self::new_u16(self.regs_ | other.regs_) }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn op_xor(self, other: Self) -> Self { Self::new_u16(self.regs_ ^ other.regs_) }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn op_xor(self, other: Self) -> Self { Self::new_u16(self.regs_ ^ other.regs_) }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn op_sub_RegListBase_Register(self, other: Self) -> Self { Self::new_u16(self.regs_ & !other.regs_) }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn op_sub(self, other: Self) -> Self { Self::new_u16(self.regs_ & !other.regs_) }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn op_sub(self, reg: Register) -> Self {
        self.op_sub_RegListBase_Register(Self::new_initializer_list_Register(initializer_list_Register {
            __begin_: &[reg] as *const [Register; 1] as *const Register,
            __size_: 1,
        }))
    }

    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, other: Self) -> *mut Self {
        (*this).regs_ |= other.regs_;
        this
    }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, other: Self) -> *mut Self {
        (*this).regs_ |= other.regs_;
        this
    }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.regs_ != other.regs_ }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.regs_ != other.regs_ }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn first(self) -> Register {
        rt::check!(!self.is_empty(), V8_Fatal, c"!is_empty()");
        let first_code = CountTrailingZerosNonZero_u16_16(self.regs_) as i32;
        RegisterBase_Register_16::from_code(first_code as i8)
    }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn first(self) -> XMMRegister {
        rt::check!(!self.is_empty(), V8_Fatal, c"!is_empty()");
        let first_code = CountTrailingZerosNonZero_u16_16(self.regs_) as i32;
        RegisterBase_XMMRegister_16::from_code(first_code as i8)
    }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn last(self) -> Register {
        rt::check!(!self.is_empty(), V8_Fatal, c"!is_empty()");
        let last_code = (8 * size_of::<u16>() - 1).wrapping_sub(CountLeadingZeros_u16_16(self.regs_) as usize) as i32;
        RegisterBase_Register_16::from_code(last_code as i8)
    }

    #[inline]
    pub unsafe fn PopFirst(this: *mut Self) -> Register {
        let reg: Register = (*this).first();
        Self::clear(this, reg);
        reg
    }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn PopFirst(this: *mut Self) -> XMMRegister {
        let reg: XMMRegister = (*this).first();
        Self::clear(this, reg);
        reg
    }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn bits(self) -> u16 { self.regs_ }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn bits(self) -> u16 { self.regs_ }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn FromBits(bits: u16) -> Self { Self::new_u16(bits) }

    // Unchecked constructor. Only use for valid bits.
    #[inline]
    pub unsafe fn new_u16(bits: u16) -> Self { Self { regs_: bits } }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn new_u16(bits: u16) -> Self { Self { regs_: bits } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegListBase_Register_Iterator_ {
    pub remaining_: RegListBase_Register,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegListBase_XMMRegister_Iterator_ {
    pub remaining_: RegListBase_XMMRegister,
}

impl RegListBase_Register_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Register { (*this).remaining_.first() }
}

impl RegListBase_XMMRegister_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> XMMRegister { (*this).remaining_.first() }
}

impl RegListBase_Register_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        RegListBase_Register::clear(&raw mut (*this).remaining_, (*this).remaining_.first());
        this
    }
}

impl RegListBase_XMMRegister_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        RegListBase_XMMRegister::clear(&raw mut (*this).remaining_, (*this).remaining_.first());
        this
    }
}

impl RegListBase_Register_Iterator_ {
    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: Self) -> bool { (*this).remaining_.op_ne(other.remaining_) }
}

impl RegListBase_XMMRegister_Iterator_ {
    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: Self) -> bool { (*this).remaining_.op_ne(other.remaining_) }
}

impl RegListBase_Register_Iterator_ {
    #[inline]
    pub unsafe fn new(remaining: RegListBase_Register) -> Self { Self { remaining_: remaining } }
}

impl RegListBase_XMMRegister_Iterator_ {
    #[inline]
    pub unsafe fn new(remaining: RegListBase_XMMRegister) -> Self { Self { remaining_: remaining } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegListBase_Register_ReverseIterator {
    pub remaining_: RegListBase_Register,
}

impl RegListBase_Register_ReverseIterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Register { (*this).remaining_.last() }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        RegListBase_Register::clear(&raw mut (*this).remaining_, (*this).remaining_.last());
        this
    }

    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: Self) -> bool { (*this).remaining_.op_ne(other.remaining_) }

    #[inline]
    pub unsafe fn new(remaining: RegListBase_Register) -> Self { Self { remaining_: remaining } }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn begin(self) -> RegListBase_Register_Iterator_ { RegListBase_Register_Iterator_::new(self) }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn begin(self) -> RegListBase_XMMRegister_Iterator_ { RegListBase_XMMRegister_Iterator_::new(self) }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn end(self) -> RegListBase_Register_Iterator_ { RegListBase_Register_Iterator_::new(Self::new()) }
}

impl RegListBase_XMMRegister {
    #[inline]
    pub unsafe fn end(self) -> RegListBase_XMMRegister_Iterator_ { RegListBase_XMMRegister_Iterator_::new(Self::new()) }
}

impl RegListBase_Register {
    #[inline]
    pub unsafe fn rbegin(self) -> RegListBase_Register_ReverseIterator {
        RegListBase_Register_ReverseIterator::new(self)
    }

    #[inline]
    pub unsafe fn rend(self) -> RegListBase_Register_ReverseIterator {
        RegListBase_Register_ReverseIterator::new(Self::new())
    }
}

#[inline]
pub unsafe fn op_shl_Register(os: *mut ostream, mut reglist: RegListBase_Register) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
    let mut first: bool = true;
    while !reglist.is_empty() {
        let reg: Register = reglist.first();
        RegListBase_Register::clear(&raw mut reglist, reg);
        op_shl_Register_const_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, if first { rt::EMPTY.as_ptr() } else { c", ".as_ptr() }),
            reg,
        );
        first = false;
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr())
}

#[inline]
pub unsafe fn op_shl_XMMRegister(os: *mut ostream, mut reglist: RegListBase_XMMRegister) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
    let mut first: bool = true;
    while !reglist.is_empty() {
        let reg: XMMRegister = reglist.first();
        RegListBase_XMMRegister::clear(&raw mut reglist, reg);
        op_shl_XMMRegister_const_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, if first { rt::EMPTY.as_ptr() } else { c", ".as_ptr() }),
            reg,
        );
        first = false;
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr())
}
