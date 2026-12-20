// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/reglist-base.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::initializer_list::initializer_list;
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::register_base::{RegisterBase, op_shl_Register_const_i8_ptr, op_shl_XMMRegister_const_i8_ptr};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::copies::base::bits::{CountLeadingZeros_u16_16, CountPopulation_u16, CountTrailingZerosNonZero_u16_16};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegListBase<RegisterT> {
    pub regs_: u16,
    pub _of: std::marker::PhantomData<RegisterT>,
}

impl<RegisterT: Copy> RegListBase<RegisterT> {
    #[inline]
    pub unsafe fn new() -> Self { Self { regs_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.regs_ == 0 }

    #[inline]
    pub unsafe fn Count(self) -> u32 { CountPopulation_u16(self.regs_) }

    #[inline]
    pub unsafe fn op_and(self, other: Self) -> Self { Self::new_u16(self.regs_ & other.regs_) }

    #[inline]
    pub unsafe fn op_or(self, other: Self) -> Self { Self::new_u16(self.regs_ | other.regs_) }

    #[inline]
    pub unsafe fn op_xor(self, other: Self) -> Self { Self::new_u16(self.regs_ ^ other.regs_) }

    #[inline]
    pub unsafe fn op_sub(self, other: Self) -> Self { Self::new_u16(self.regs_ & !other.regs_) }

    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, other: Self) -> *mut Self {
        (*this).regs_ |= other.regs_;
        this
    }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.regs_ != other.regs_ }

    #[inline]
    pub unsafe fn bits(self) -> u16 { self.regs_ }

    /// Unchecked constructor. Only use for valid bits.
    #[inline]
    pub unsafe fn new_u16(bits: u16) -> Self { Self { regs_: bits, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn begin(self) -> RegListBase_Iterator_<RegisterT> { RegListBase_Iterator_::<RegisterT>::new(self) }

    #[inline]
    pub unsafe fn end(self) -> RegListBase_Iterator_<RegisterT> { RegListBase_Iterator_::<RegisterT>::new(Self::new()) }

    #[inline]
    pub unsafe fn rbegin(self) -> RegListBase_ReverseIterator<RegisterT> {
        RegListBase_ReverseIterator::<RegisterT>::new(self)
    }

    #[inline]
    pub unsafe fn rend(self) -> RegListBase_ReverseIterator<RegisterT> {
        RegListBase_ReverseIterator::<RegisterT>::new(Self::new())
    }
}

impl RegListBase<Register> {
    #[inline]
    pub unsafe fn new_initializer_list_Register(regs: initializer_list<Register>) -> Self {
        let mut this = Self { regs_: 0, _of: std::marker::PhantomData };
        for reg in rt::values(regs.begin(), regs.end()) {
            Self::set(&raw mut this, reg);
        }
        this
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, reg: Register) {
        if !reg.base.is_valid() {
            return;
        }
        (*this).regs_ |= 1i32.wrapping_shl(reg.base.code() as u32) as u16;
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self, reg: Register) {
        if !reg.base.is_valid() {
            return;
        }
        (*this).regs_ &= !1i32.wrapping_shl(reg.base.code() as u32) as u16;
    }

    #[inline]
    pub unsafe fn has(self, reg: Register) -> bool {
        if !reg.base.is_valid() {
            return false;
        }
        (self.regs_ as i32 & 1i32.wrapping_shl(reg.base.code() as u32)) != 0
    }

    #[inline]
    pub unsafe fn op_sub_Register(self, reg: Register) -> Self {
        self.op_sub(Self::new_initializer_list_Register(initializer_list::<Register> {
            __begin_: &[reg] as *const [Register; 1] as *const Register,
            __size_: 1,
        }))
    }

    #[inline]
    pub unsafe fn internal_first_const_65b23(self) -> Register {
        rt::check!(!self.is_empty(), V8_Fatal, c"!is_empty()");
        let first_code = CountTrailingZerosNonZero_u16_16(self.regs_) as i32;
        RegisterBase::<Register>::internal_from_code_i8_468cf(first_code as i8)
    }

    #[inline]
    pub unsafe fn internal_last_const_9c5b4(self) -> Register {
        rt::check!(!self.is_empty(), V8_Fatal, c"!is_empty()");
        let last_code = (8 * size_of::<u16>() - 1).wrapping_sub(CountLeadingZeros_u16_16(self.regs_) as usize) as i32;
        RegisterBase::<Register>::internal_from_code_i8_468cf(last_code as i8)
    }

    #[inline]
    pub unsafe fn internal_PopFirst_c2869(this: *mut Self) -> Register {
        let reg = (*this).internal_first_const_65b23();
        Self::clear(this, reg);
        reg
    }

    #[inline]
    pub unsafe fn FromBits(bits: u16) -> Self { Self::new_u16(bits) }
}

impl RegListBase<XMMRegister> {
    #[inline]
    pub unsafe fn new_initializer_list_XMMRegister(regs: initializer_list<XMMRegister>) -> Self {
        let mut this = Self { regs_: 0, _of: std::marker::PhantomData };
        for reg in rt::values(regs.begin(), regs.end()) {
            Self::set_XMMRegister(&raw mut this, reg);
        }
        this
    }

    #[inline]
    pub unsafe fn set_XMMRegister(this: *mut Self, reg: XMMRegister) {
        if !reg.base.is_valid() {
            return;
        }
        (*this).regs_ |= 1i32.wrapping_shl(reg.base.code() as u32) as u16;
    }

    #[inline]
    pub unsafe fn clear_XMMRegister(this: *mut Self, reg: XMMRegister) {
        if !reg.base.is_valid() {
            return;
        }
        (*this).regs_ &= !1i32.wrapping_shl(reg.base.code() as u32) as u16;
    }

    #[inline]
    pub unsafe fn has_XMMRegister(self, reg: XMMRegister) -> bool {
        if !reg.base.is_valid() {
            return false;
        }
        (self.regs_ as i32 & 1i32.wrapping_shl(reg.base.code() as u32)) != 0
    }

    #[inline]
    pub unsafe fn internal_first_const_72853(self) -> XMMRegister {
        rt::check!(!self.is_empty(), V8_Fatal, c"!is_empty()");
        let first_code = CountTrailingZerosNonZero_u16_16(self.regs_) as i32;
        RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(first_code as i8)
    }

    #[inline]
    pub unsafe fn internal_PopFirst_dc4eb(this: *mut Self) -> XMMRegister {
        let reg = (*this).internal_first_const_72853();
        Self::clear_XMMRegister(this, reg);
        reg
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegListBase_Iterator_<RegisterT> {
    pub remaining_: RegListBase<RegisterT>,
    pub _of: std::marker::PhantomData<RegisterT>,
}

impl RegListBase_Iterator_<Register> {
    #[inline]
    pub unsafe fn internal_op_deref_024c1(this: *mut Self) -> Register {
        (*this).remaining_.internal_first_const_65b23()
    }

    #[inline]
    pub unsafe fn internal_op_inc_39d95(this: *mut Self) -> *mut Self {
        RegListBase::<Register>::clear(&raw mut (*this).remaining_, (*this).remaining_.internal_first_const_65b23());
        this
    }
}

impl RegListBase_Iterator_<XMMRegister> {
    #[inline]
    pub unsafe fn internal_op_deref_8522d(this: *mut Self) -> XMMRegister {
        (*this).remaining_.internal_first_const_72853()
    }

    #[inline]
    pub unsafe fn internal_op_inc_31aaf(this: *mut Self) -> *mut Self {
        RegListBase::<XMMRegister>::clear_XMMRegister(
            &raw mut (*this).remaining_,
            (*this).remaining_.internal_first_const_72853(),
        );
        this
    }
}

impl<RegisterT: Copy> RegListBase_Iterator_<RegisterT> {
    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: Self) -> bool { (*this).remaining_.op_ne(other.remaining_) }

    #[inline]
    pub unsafe fn new(remaining: RegListBase<RegisterT>) -> Self {
        Self { remaining_: remaining, _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegListBase_ReverseIterator<RegisterT> {
    pub remaining_: RegListBase<RegisterT>,
    pub _of: std::marker::PhantomData<RegisterT>,
}

impl RegListBase_ReverseIterator<Register> {
    #[inline]
    pub unsafe fn internal_op_deref_fca94(this: *mut Self) -> Register {
        (*this).remaining_.internal_last_const_9c5b4()
    }

    #[inline]
    pub unsafe fn internal_op_inc_9768e(this: *mut Self) -> *mut Self {
        RegListBase::<Register>::clear(&raw mut (*this).remaining_, (*this).remaining_.internal_last_const_9c5b4());
        this
    }
}

impl<RegisterT: Copy> RegListBase_ReverseIterator<RegisterT> {
    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: Self) -> bool { (*this).remaining_.op_ne(other.remaining_) }

    #[inline]
    pub unsafe fn new(remaining: RegListBase<RegisterT>) -> Self {
        Self { remaining_: remaining, _of: std::marker::PhantomData }
    }
}

#[inline]
pub unsafe fn op_shl_Register(os: *mut ostream, mut reglist: RegListBase<Register>) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
    let mut first = true;
    while !reglist.is_empty() {
        let reg = reglist.internal_first_const_65b23();
        RegListBase::<Register>::clear(&raw mut reglist, reg);
        op_shl_Register_const_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, if first { rt::EMPTY.as_ptr() } else { c", ".as_ptr() }),
            reg,
        );
        first = false;
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr())
}

#[inline]
pub unsafe fn op_shl_XMMRegister(os: *mut ostream, mut reglist: RegListBase<XMMRegister>) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
    let mut first = true;
    while !reglist.is_empty() {
        let reg = reglist.internal_first_const_72853();
        RegListBase::<XMMRegister>::clear_XMMRegister(&raw mut reglist, reg);
        op_shl_XMMRegister_const_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, if first { rt::EMPTY.as_ptr() } else { c", ".as_ptr() }),
            reg,
        );
        first = false;
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr())
}
