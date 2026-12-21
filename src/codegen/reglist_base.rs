// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/reglist-base.h

use std::marker::PhantomData;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ostream::{ostream, print_str};
use crate::src::base::logging::check;
use crate::src::codegen::register_base;
use crate::src::codegen::register_base::{New, RegisterBase};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::copies::base::bits::{count_leading_zeros_u16, count_population_u16, count_trailing_zeros_non_zero_u16};
use crate::src::maglev::maglev_regalloc::Has;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegListBase<RegisterT> {
    pub regs: u16,
    pub _of: PhantomData<RegisterT>,
}

impl<RegisterT: Copy> RegListBase<RegisterT> {
    #[inline]
    pub unsafe fn new() -> Self { Self { regs: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_initializer_list(regs: initializer_list<RegisterT>) -> Self
    where
        Self: Set<RegisterT>,
    {
        let this = Self { regs: 0, _of: PhantomData };
        for reg in rt::values(regs.begin(), regs.end()) {
            <Self as Set<RegisterT>>::set(&this, reg);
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
    pub unsafe fn bitor_assign(&self, other: Self) -> Ptr<Self> {
        self.m().regs |= other.regs;
        self.p()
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
    pub unsafe fn pop_first(&self) -> RegisterT
    where
        RegisterT: New,
        Self: Clear<RegisterT>,
    {
        let reg = self.first();
        <Self as Clear<RegisterT>>::clear(self, reg);
        reg
    }

    #[inline]
    pub unsafe fn bits(self) -> u16 { self.regs }

    /// Unchecked constructor. Only use for valid bits.
    #[inline]
    pub unsafe fn with_bits(bits: u16) -> Self { Self { regs: bits, _of: PhantomData } }

    #[inline]
    pub unsafe fn begin(self) -> RegListBaseIterator<RegisterT> { RegListBaseIterator::new(self) }

    #[inline]
    pub unsafe fn end(self) -> RegListBaseIterator<RegisterT> { RegListBaseIterator::new(Self::new()) }

    #[inline]
    pub unsafe fn rbegin(self) -> RegListBaseReverseIterator<RegisterT> { RegListBaseReverseIterator::new(self) }

    #[inline]
    pub unsafe fn rend(self) -> RegListBaseReverseIterator<RegisterT> { RegListBaseReverseIterator::new(Self::new()) }
}

impl RegListBase<Register> {
    #[inline]
    pub unsafe fn set(&self, reg: Register) {
        if !reg.is_valid() {
            return;
        }
        self.m().regs |= 1i32.wrapping_shl(reg.code() as u32) as u16;
    }

    #[inline]
    pub unsafe fn clear(&self, reg: Register) {
        if !reg.is_valid() {
            return;
        }
        self.m().regs &= !1i32.wrapping_shl(reg.code() as u32) as u16;
    }

    #[inline]
    pub unsafe fn has(self, reg: Register) -> bool {
        if !reg.is_valid() {
            return false;
        }
        (self.regs as i32 & 1i32.wrapping_shl(reg.code() as u32)) != 0
    }

    #[inline]
    pub unsafe fn sub_register(self, reg: Register) -> Self {
        self.sub(Self::from_initializer_list(initializer_list::of(&[reg])))
    }

    #[inline]
    pub unsafe fn from_bits(bits: u16) -> Self { Self::with_bits(bits) }
}

impl RegListBase<XMMRegister> {
    #[inline]
    pub unsafe fn set(&self, reg: XMMRegister) {
        if !reg.is_valid() {
            return;
        }
        self.m().regs |= 1i32.wrapping_shl(reg.code() as u32) as u16;
    }

    #[inline]
    pub unsafe fn clear(&self, reg: XMMRegister) {
        if !reg.is_valid() {
            return;
        }
        self.m().regs &= !1i32.wrapping_shl(reg.code() as u32) as u16;
    }

    #[inline]
    pub unsafe fn has(self, reg: XMMRegister) -> bool {
        if !reg.is_valid() {
            return false;
        }
        (self.regs as i32 & 1i32.wrapping_shl(reg.code() as u32)) != 0
    }
}

pub trait Set<RegisterT>: Sized {
    unsafe fn set(&self, reg: RegisterT);
}

rt::forward!(RegListBase<Register> as Set<Register>: set(&self, reg: Register) = Self::set);
rt::forward!(RegListBase<XMMRegister> as Set<XMMRegister>: set(&self, reg: XMMRegister) = Self::set);
rt::forward!(RegListBase<Register> as Clear<Register>: clear(&self, reg: Register) = Self::clear);
rt::forward!(RegListBase<XMMRegister> as Clear<XMMRegister>: clear(&self, reg: XMMRegister) = Self::clear);
rt::forward!(RegListBase<Register> as Has<Register>: has(self, reg: Register) -> bool = Self::has);
rt::forward!(RegListBase<XMMRegister> as Has<XMMRegister>: has(self, reg: XMMRegister) -> bool = Self::has);

pub trait Clear<RegisterT>: Sized {
    unsafe fn clear(&self, reg: RegisterT);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegListBaseIterator<RegisterT> {
    pub remaining: RegListBase<RegisterT>,
    pub _of: PhantomData<RegisterT>,
}

impl<RegisterT: Copy> RegListBaseIterator<RegisterT> {
    #[inline]
    pub unsafe fn deref(&self) -> RegisterT
    where
        RegisterT: New,
    {
        self.remaining.first()
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self>
    where
        RegListBase<RegisterT>: Clear<RegisterT>,
        RegisterT: New,
    {
        <RegListBase<RegisterT> as Clear<RegisterT>>::clear(&self.remaining, self.remaining.first());
        self.p()
    }

    #[inline]
    pub unsafe fn ne(&self, other: Self) -> bool { self.remaining.ne(other.remaining) }

    #[inline]
    pub unsafe fn new(remaining: RegListBase<RegisterT>) -> Self { Self { remaining, _of: PhantomData } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegListBaseReverseIterator<RegisterT> {
    pub remaining: RegListBase<RegisterT>,
    pub _of: PhantomData<RegisterT>,
}

impl<RegisterT: Copy> RegListBaseReverseIterator<RegisterT> {
    #[inline]
    pub unsafe fn deref(&self) -> RegisterT
    where
        RegisterT: New,
    {
        self.remaining.last()
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self>
    where
        RegListBase<RegisterT>: Clear<RegisterT>,
        RegisterT: New,
    {
        <RegListBase<RegisterT> as Clear<RegisterT>>::clear(&self.remaining, self.remaining.last());
        self.p()
    }

    #[inline]
    pub unsafe fn ne(&self, other: Self) -> bool { self.remaining.ne(other.remaining) }

    #[inline]
    pub unsafe fn new(remaining: RegListBase<RegisterT>) -> Self { Self { remaining, _of: PhantomData } }
}

#[inline]
pub unsafe fn print_register(os: Ptr<ostream>, reglist: RegListBase<Register>) -> Ptr<ostream> {
    print_str(os, c"{".p());
    let mut first = true;
    while !reglist.is_empty() {
        let reg = reglist.first();
        reglist.clear(reg);
        register_base::print_register(print_str(os, if first { Ptr::new(rt::EMPTY.as_ptr()) } else { c", ".p() }), reg);
        first = false;
    }
    print_str(os, c"}".p())
}

#[inline]
pub unsafe fn print_xmm_register(os: Ptr<ostream>, reglist: RegListBase<XMMRegister>) -> Ptr<ostream> {
    print_str(os, c"{".p());
    let mut first = true;
    while !reglist.is_empty() {
        let reg = reglist.first();
        reglist.clear(reg);
        register_base::print_xmm_register(
            print_str(os, if first { Ptr::new(rt::EMPTY.as_ptr()) } else { c", ".p() }),
            reg,
        );
        first = false;
    }
    print_str(os, c"}".p())
}
