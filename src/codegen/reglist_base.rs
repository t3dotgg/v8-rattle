// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/reglist-base.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::src::base::logging::check;
use crate::src::codegen::register_base;
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::x64::register_x64::{New, Register, RegisterName, XMMRegister};
use crate::src::copies::base::bits::{count_leading_zeros_u16, count_population_u16, count_trailing_zeros_non_zero_u16};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegListBase<RegisterT> {
    pub regs: u16,
    pub _of: std::marker::PhantomData<RegisterT>,
}

impl<RegisterT: Copy> RegListBase<RegisterT> {
    #[inline]
    pub unsafe fn new() -> Self { Self { regs: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_initializer_list(regs: initializer_list<RegisterT>) -> Self
    where
        Self: Set<RegisterT>,
    {
        let mut this = Self { regs: 0, _of: std::marker::PhantomData };
        for reg in rt::values(regs.begin(), regs.end()) {
            <Self as Set<RegisterT>>::set(&raw mut this, reg);
        }
        this
    }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.regs == 0 }

    #[inline]
    pub unsafe fn count(self) -> u32 { count_population_u16(self.regs) }

    #[inline]
    pub unsafe fn bitand(self, other: Self) -> Self { Self::with_bits(self.regs & other.regs) }

    #[inline]
    pub unsafe fn bitor(self, other: Self) -> Self { Self::with_bits(self.regs | other.regs) }

    #[inline]
    pub unsafe fn bitxor(self, other: Self) -> Self { Self::with_bits(self.regs ^ other.regs) }

    #[inline]
    pub unsafe fn sub(self, other: Self) -> Self { Self::with_bits(self.regs & !other.regs) }

    #[inline]
    pub unsafe fn bitor_assign(this: *mut Self, other: Self) -> *mut Self {
        (*this).regs |= other.regs;
        this
    }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.regs != other.regs }

    #[inline]
    pub unsafe fn first(self) -> RegisterT
    where
        RegisterT: New,
    {
        check!(!self.is_empty(), c"!is_empty()");
        let first_code = count_trailing_zeros_non_zero_u16(self.regs) as i32;
        RegisterBase::<RegisterT>::from_code(first_code as i8)
    }

    #[inline]
    pub unsafe fn last(self) -> RegisterT
    where
        RegisterT: New,
    {
        check!(!self.is_empty(), c"!is_empty()");
        let last_code = (8 * size_of::<u16>() - 1).wrapping_sub(count_leading_zeros_u16(self.regs) as usize) as i32;
        RegisterBase::<RegisterT>::from_code(last_code as i8)
    }

    #[inline]
    pub unsafe fn pop_first(this: *mut Self) -> RegisterT
    where
        RegisterT: New,
        Self: Clear<RegisterT>,
    {
        let reg = (*this).first();
        <Self as Clear<RegisterT>>::clear(this, reg);
        reg
    }

    #[inline]
    pub unsafe fn bits(self) -> u16 { self.regs }

    /// Unchecked constructor. Only use for valid bits.
    #[inline]
    pub unsafe fn with_bits(bits: u16) -> Self { Self { regs: bits, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn begin(self) -> RegListBaseIterator<RegisterT> { RegListBaseIterator::<RegisterT>::new(self) }

    #[inline]
    pub unsafe fn end(self) -> RegListBaseIterator<RegisterT> { RegListBaseIterator::<RegisterT>::new(Self::new()) }

    #[inline]
    pub unsafe fn rbegin(self) -> RegListBaseReverseIterator<RegisterT> {
        RegListBaseReverseIterator::<RegisterT>::new(self)
    }

    #[inline]
    pub unsafe fn rend(self) -> RegListBaseReverseIterator<RegisterT> {
        RegListBaseReverseIterator::<RegisterT>::new(Self::new())
    }
}

impl RegListBase<Register> {
    #[inline]
    pub unsafe fn set(this: *mut Self, reg: Register) {
        if !reg.base.is_valid() {
            return;
        }
        (*this).regs |= 1i32.wrapping_shl(reg.base.code() as u32) as u16;
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self, reg: Register) {
        if !reg.base.is_valid() {
            return;
        }
        (*this).regs &= !1i32.wrapping_shl(reg.base.code() as u32) as u16;
    }

    #[inline]
    pub unsafe fn has(self, reg: Register) -> bool {
        if !reg.base.is_valid() {
            return false;
        }
        (self.regs as i32 & 1i32.wrapping_shl(reg.base.code() as u32)) != 0
    }

    #[inline]
    pub unsafe fn sub_register(self, reg: Register) -> Self {
        self.sub(Self::from_initializer_list(initializer_list::<Register> {
            __begin: &[reg] as *const [Register; 1] as *const Register,
            __size: 1,
        }))
    }

    #[inline]
    pub unsafe fn from_bits(bits: u16) -> Self { Self::with_bits(bits) }
}

impl RegListBase<XMMRegister> {
    #[inline]
    pub unsafe fn set(this: *mut Self, reg: XMMRegister) {
        if !reg.base.is_valid() {
            return;
        }
        (*this).regs |= 1i32.wrapping_shl(reg.base.code() as u32) as u16;
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self, reg: XMMRegister) {
        if !reg.base.is_valid() {
            return;
        }
        (*this).regs &= !1i32.wrapping_shl(reg.base.code() as u32) as u16;
    }

    #[inline]
    pub unsafe fn has(self, reg: XMMRegister) -> bool {
        if !reg.base.is_valid() {
            return false;
        }
        (self.regs as i32 & 1i32.wrapping_shl(reg.base.code() as u32)) != 0
    }
}

pub trait Set<RegisterT>: Sized {
    unsafe fn set(this: *mut Self, reg: RegisterT);
}

impl Set<Register> for RegListBase<Register> {
    #[inline(always)]
    unsafe fn set(this: *mut Self, reg: Register) { RegListBase::<Register>::set(this, reg) }
}

impl Set<XMMRegister> for RegListBase<XMMRegister> {
    #[inline(always)]
    unsafe fn set(this: *mut Self, reg: XMMRegister) { RegListBase::<XMMRegister>::set(this, reg) }
}

pub trait Clear<RegisterT>: Sized {
    unsafe fn clear(this: *mut Self, reg: RegisterT);
}

impl Clear<Register> for RegListBase<Register> {
    #[inline(always)]
    unsafe fn clear(this: *mut Self, reg: Register) { RegListBase::<Register>::clear(this, reg) }
}

impl Clear<XMMRegister> for RegListBase<XMMRegister> {
    #[inline(always)]
    unsafe fn clear(this: *mut Self, reg: XMMRegister) { RegListBase::<XMMRegister>::clear(this, reg) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegListBaseIterator<RegisterT> {
    pub remaining: RegListBase<RegisterT>,
    pub _of: std::marker::PhantomData<RegisterT>,
}

impl<RegisterT: Copy> RegListBaseIterator<RegisterT> {
    #[inline]
    pub unsafe fn deref(this: *mut Self) -> RegisterT
    where
        RegisterT: New,
    {
        (*this).remaining.first()
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self
    where
        RegListBase<RegisterT>: Clear<RegisterT>,
        RegisterT: New,
    {
        <RegListBase<RegisterT> as Clear<RegisterT>>::clear(&raw mut (*this).remaining, (*this).remaining.first());
        this
    }

    #[inline]
    pub unsafe fn ne(this: *mut Self, other: Self) -> bool { (*this).remaining.ne(other.remaining) }

    #[inline]
    pub unsafe fn new(remaining: RegListBase<RegisterT>) -> Self { Self { remaining, _of: std::marker::PhantomData } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegListBaseReverseIterator<RegisterT> {
    pub remaining: RegListBase<RegisterT>,
    pub _of: std::marker::PhantomData<RegisterT>,
}

impl<RegisterT: Copy> RegListBaseReverseIterator<RegisterT> {
    #[inline]
    pub unsafe fn deref(this: *mut Self) -> RegisterT
    where
        RegisterT: New,
    {
        (*this).remaining.last()
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self
    where
        RegListBase<RegisterT>: Clear<RegisterT>,
        RegisterT: New,
    {
        <RegListBase<RegisterT> as Clear<RegisterT>>::clear(&raw mut (*this).remaining, (*this).remaining.last());
        this
    }

    #[inline]
    pub unsafe fn ne(this: *mut Self, other: Self) -> bool { (*this).remaining.ne(other.remaining) }

    #[inline]
    pub unsafe fn new(remaining: RegListBase<RegisterT>) -> Self { Self { remaining, _of: std::marker::PhantomData } }
}

#[inline]
pub unsafe fn print_register<RegisterT: Copy>(
    os: *mut basic_ostream,
    mut reglist: RegListBase<RegisterT>,
) -> *mut basic_ostream
where
    RegisterT: New + RegisterName,
    RegListBase<RegisterT>: Clear<RegisterT>,
{
    print_str(os, c"{".as_ptr());
    let mut first = true;
    while !reglist.is_empty() {
        let reg = reglist.first();
        <RegListBase<RegisterT> as Clear<RegisterT>>::clear(&raw mut reglist, reg);
        register_base::print_register::<RegisterT>(
            print_str(os, if first { rt::EMPTY.as_ptr() } else { c", ".as_ptr() }),
            reg,
        );
        first = false;
    }
    print_str(os, c"}".as_ptr())
}
