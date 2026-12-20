// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/liftoff-register.h

use crate::lib::array::array;
use crate::lib::ostream::{ostream, print_str};
use crate::src::base::flags::Eq;
use crate::src::base::logging::unreachable;
use crate::src::codegen::register_base::{RegisterBase, print_register, print_xmm_register};
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::x64::register_x64::{FP_ALIASING, Register, XMMRegister};
use crate::src::common::globals::{AliasingKind, SYSTEM_POINTER_SIZE};
use crate::src::compiler::operator::OpShl;
use crate::src::copies::base::bits::{count_leading_zeros_u32, count_population_u32, count_trailing_zeros_u32};
use crate::src::wasm::value_type::ValueKind;

pub const NEED_I64_REG_PAIR: bool = SYSTEM_POINTER_SIZE == 4;

pub const NEED_S128_REG_PAIR: bool = FP_ALIASING as i32 == AliasingKind::Combine as i32;

pub const HAS_INDEPENDENT_SIMD128_REGS: bool = FP_ALIASING as i32 == AliasingKind::Independent as i32;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegClass {
    GpReg,
    FpReg,
    NoReg,
}

impl RegClass {
    pub const SIMD128_REG: Self = Self::NoReg;

    pub const GP_REG_PAIR: Self = Self::NoReg;

    pub const FP_REG_PAIR: Self = Self::NoReg;
}

impl RegClass {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::NoReg as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

const _: () = assert!(
    !HAS_INDEPENDENT_SIMD128_REGS
        || (RegClass::GP_REG_PAIR as i32 == RegClass::NoReg as i32
            && RegClass::FP_REG_PAIR as i32 == RegClass::NoReg as i32),
    "If simd128 registers are independent, no reg pairs exist"
);

const _: () = assert!(
    NEED_I64_REG_PAIR as i32 == (RegClass::GP_REG_PAIR as i32 != RegClass::NoReg as i32) as i32,
    "kGpRegPair equals kNoReg if unused"
);

const _: () = assert!(
    NEED_S128_REG_PAIR as i32 == (RegClass::FP_REG_PAIR as i32 != RegClass::NoReg as i32) as i32,
    "kFpRegPair equals kNoReg if unused"
);

const _: () = assert!(
    HAS_INDEPENDENT_SIMD128_REGS as i32 == (RegClass::SIMD128_REG as i32 != RegClass::NoReg as i32) as i32,
    "kSimd128Reg equals kNoReg if unused"
);

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegPairHalf {
    LowWord = 0,
    HighWord = 1,
}

#[inline]
pub unsafe fn needs_gp_reg_pair(kind: ValueKind) -> bool { NEED_I64_REG_PAIR && matches!(kind, ValueKind::I64) }

#[inline]
pub unsafe fn needs_fp_reg_pair(kind: ValueKind) -> bool { NEED_S128_REG_PAIR && matches!(kind, ValueKind::S128) }

#[inline]
pub unsafe fn reg_class_for(kind: ValueKind) -> RegClass {
    // Statically generate an array that we use for lookup at runtime.
    let rc = *array::<RegClass, 11>::index(REG_CLASSES.p(), kind as usize);
    rc
}

pub static REG_CLASSES: rt::Const<array<RegClass, 11>> = rt::Const::new(array::<RegClass, 11> {
    __elems: [
        RegClass::NoReg,
        RegClass::GpReg,
        RegClass::GpReg,
        RegClass::FpReg,
        RegClass::FpReg,
        RegClass::FpReg,
        RegClass::GpReg,
        RegClass::GpReg,
        RegClass::FpReg,
        RegClass::GpReg,
        RegClass::GpReg,
    ],
});

// Description of LiftoffRegister code encoding.
// This example uses the ARM architecture, which as of writing has:
// - 9 GP registers, requiring 4 bits
// - 13 FP registers, requiring 5 bits
// - NEED_I64_REG_PAIR is true
// - NEED_S128_REG_PAIR is true
// - thus, kBitsPerRegPair is 2 + 2 * 4 = 10
// - storage_t is uint16_t
// The table below illustrates how each RegClass is encoded, with brackets
// surrounding the bits which encode the register number.
//
// +----------------+------------------+
// | RegClass       | Example          |
// +----------------+------------------+
// | GpReg (1)     | [00 0000   0000] |
// | FpReg (2)     | [00 0000   1001] |
// | GP_REG_PAIR (3) | 01 [0000] [0001] |
// | FP_REG_PAIR (4) | 10  000[0  0010] |
// +----------------+------------------+
//
// gp and fp registers are encoded in the same index space, which means that
// code has to check for GP_REG_PAIR and FP_REG_PAIR before it can treat the code
// as a register code.
// (1) [0 .. MAX_GP_REG_CODE] encodes gp registers
// (2) [MAX_GP_REG_CODE + 1 .. MAX_GP_REG_CODE + MAX_FP_REG_CODE] encodes fp
// registers, so in this example, 1001 is really fp register 0.
// (2b) On architectures with independent simd128 registers, those are also
// encoded here, after the fp registers.
// (3) The second top bit is set for GP_REG_PAIR, and the two gp registers are
// stuffed side by side in code. Note that this is not the second top bit of
// storage_t, since storage_t is larger than the number of meaningful bits we
// need for the encoding.
// (4) The top bit is set for FP_REG_PAIR, and the fp register is stuffed into
// the bottom part of the code. Unlike (2), this is the fp register code itself
// (not sharing index space with gp), so in this example, it is fp register 2.

/// Maximum code of a gp cache register.
pub const MAX_GP_REG_CODE: i32 = 15;

/// Maximum code of an fp cache register.
pub const MAX_FP_REG_CODE: i32 = 7;

pub const MAX_SIMD128_REG_CODE: i32 = -1;

pub const AFTER_MAX_LIFTOFF_GP_REG_CODE: i32 = MAX_GP_REG_CODE + 1;

pub const AFTER_MAX_LIFTOFF_FP_REG_CODE: i32 = AFTER_MAX_LIFTOFF_GP_REG_CODE + MAX_FP_REG_CODE + 1;

pub const AFTER_MAX_LIFTOFF_SIMD128_REG_CODE: i32 = AFTER_MAX_LIFTOFF_FP_REG_CODE + MAX_SIMD128_REG_CODE + 1;

pub const AFTER_MAX_LIFTOFF_REG_CODE: i32 = AFTER_MAX_LIFTOFF_SIMD128_REG_CODE;

pub const BITS_PER_GP_REG_CODE: i32 = 4;

pub const BITS_PER_FP_REG_CODE: i32 = 3;

const _: () = assert!(2 * BITS_PER_GP_REG_CODE >= BITS_PER_FP_REG_CODE, "encoding for gp pair and fp pair collides");

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffRegister {
    pub code: u8,
}

impl LiftoffRegister {
    #[inline]
    // DCHECK(kLiftoffAssemblerGpCacheRegs.has(reg));
    // DCHECK_EQ(reg, gp());
    pub unsafe fn new(reg: Register) -> Self { Self::from_u8(reg.base.code() as u8) }

    #[inline]
    // DCHECK(kLiftoffAssemblerFpCacheRegs.has(reg));
    // DCHECK_EQ(reg, fp());
    pub unsafe fn from_xmm_register(reg: XMMRegister) -> Self {
        Self::from_u8((AFTER_MAX_LIFTOFF_GP_REG_CODE + reg.base.code() as i32) as u8)
    }

    #[inline]
    pub unsafe fn from_liftoff_code(code: i32) -> Self {
        let reg = Self::from_u8(code as u8);
        // Check that the code is correct by round-tripping through the
        // reg-class-specific constructor.
        rt::dcheck!(
            (reg.is_gp() && code == Self::new(reg.gp()).liftoff_code())
                || (reg.is_fp() && code == Self::from_xmm_register(reg.fp()).liftoff_code())
                || (reg.is_simd128() && code == Self::from_xmm_register(reg.simd128()).liftoff_code())
                || (reg.is_gp_pair() && code == Self::for_pair(reg.low_gp(), reg.high_gp()).liftoff_code())
                || (reg.is_fp_pair() && code == Self::for_fp_pair(reg.low_fp()).liftoff_code())
        );
        reg
    }

    #[inline]
    pub unsafe fn from_code(rc: RegClass, code: i32) -> Self {
        match rc {
            RegClass::GpReg => Self::new(RegisterBase::from_code(code as i8)),
            RegClass::FpReg => Self::from_xmm_register(RegisterBase::from_code(code as i8)),
            RegClass::NoReg => Self::from_xmm_register(RegisterBase::from_code(code as i8)),
        }
    }

    /// Shifts the register code depending on the type before converting to a
    /// LiftoffRegister.
    #[inline]
    pub unsafe fn from_external_code(rc: RegClass, kind: ValueKind, code: i32) -> Self {
        if matches!(FP_ALIASING, AliasingKind::Combine) && matches!(kind, ValueKind::F32) {
            // Liftoff assumes a one-to-one mapping between float registers and
            // double registers, and so does not distinguish between f32 and f64
            // registers. The f32 register code must therefore be halved in order
            // to pass the f64 code to Liftoff.
            rt::dcheck!(0 == code % 2);
            return Self::from_code(rc, code >> 1);
        }
        if NEED_S128_REG_PAIR && matches!(kind, ValueKind::S128) {
            // Similarly for double registers and SIMD registers, the SIMD code
            // needs to be doubled to pass the f64 code to Liftoff.
            return Self::for_fp_pair(RegisterBase::from_code((code << 1) as i8));
        }
        Self::from_code(rc, code)
    }

    #[inline]
    pub unsafe fn for_pair(low: Register, high: Register) -> Self {
        rt::dcheck!(NEED_I64_REG_PAIR);
        // DCHECK_NE(low, high);
        let combined_code = (low.base.code() as i32
            | ((high.base.code() as i32) << BITS_PER_GP_REG_CODE)
            | (1 << (2 * BITS_PER_GP_REG_CODE))) as u8;
        Self::from_u8(combined_code)
    }

    #[inline]
    pub unsafe fn for_fp_pair(low: XMMRegister) -> Self {
        rt::dcheck!(NEED_S128_REG_PAIR);
        // DCHECK_EQ(0, low.code() % 2);
        let combined_code = (low.base.code() as i32 | (2 << (2 * BITS_PER_GP_REG_CODE))) as u8;
        Self::from_u8(combined_code)
    }

    #[inline]
    pub unsafe fn is_pair(self) -> bool {
        (NEED_I64_REG_PAIR || NEED_S128_REG_PAIR) && (self.code as i32 & (3 << (2 * BITS_PER_GP_REG_CODE))) != 0
    }

    #[inline]
    pub unsafe fn is_gp_pair(self) -> bool {
        NEED_I64_REG_PAIR && (self.code as i32 & (1 << (2 * BITS_PER_GP_REG_CODE))) != 0
    }

    #[inline]
    pub unsafe fn is_fp_pair(self) -> bool {
        NEED_S128_REG_PAIR && (self.code as i32 & (2 << (2 * BITS_PER_GP_REG_CODE))) != 0
    }

    #[inline]
    pub unsafe fn is_gp(self) -> bool { (self.code as i32) < AFTER_MAX_LIFTOFF_GP_REG_CODE }

    #[inline]
    pub unsafe fn is_fp(self) -> bool {
        self.code as i32 >= AFTER_MAX_LIFTOFF_GP_REG_CODE && (self.code as i32) < AFTER_MAX_LIFTOFF_FP_REG_CODE
    }

    #[inline]
    pub unsafe fn is_simd128(self) -> bool {
        HAS_INDEPENDENT_SIMD128_REGS
            && (self.code as i32 >= AFTER_MAX_LIFTOFF_FP_REG_CODE
                && (self.code as i32) < AFTER_MAX_LIFTOFF_SIMD128_REG_CODE)
    }

    #[inline]
    pub unsafe fn low(self) -> Self {
        // Common case for most archs where only gp pair supported.
        if !NEED_S128_REG_PAIR {
            return Self::new(self.low_gp());
        }
        if self.is_gp_pair() { Self::new(self.low_gp()) } else { Self::from_xmm_register(self.low_fp()) }
    }

    #[inline]
    pub unsafe fn high(self) -> Self {
        // Common case for most archs where only gp pair supported.
        if !NEED_S128_REG_PAIR {
            return Self::new(self.high_gp());
        }
        if self.is_gp_pair() { Self::new(self.high_gp()) } else { Self::from_xmm_register(self.high_fp()) }
    }

    #[inline]
    // DCHECK(is_gp_pair());
    pub unsafe fn low_gp(self) -> Register { RegisterBase::from_code((self.code & CODE_MASK) as i8) }
}

pub const CODE_MASK: u8 = ((1i32 << BITS_PER_GP_REG_CODE) - 1) as u8;

impl LiftoffRegister {
    #[inline]
    // DCHECK(is_gp_pair());
    pub unsafe fn high_gp(self) -> Register {
        RegisterBase::from_code(((self.code as i32 >> BITS_PER_GP_REG_CODE) & HIGH_GP_CODE_MASK as i32) as i8)
    }
}

pub const HIGH_GP_CODE_MASK: u8 = ((1i32 << BITS_PER_GP_REG_CODE) - 1) as u8;

impl LiftoffRegister {
    #[inline]
    // DCHECK(is_fp_pair());
    pub unsafe fn low_fp(self) -> XMMRegister { RegisterBase::from_code((self.code & LOW_FP_CODE_MASK) as i8) }
}

pub const LOW_FP_CODE_MASK: u8 = ((1i32 << BITS_PER_FP_REG_CODE) - 1) as u8;

impl LiftoffRegister {
    #[inline]
    // DCHECK(is_fp_pair());
    pub unsafe fn high_fp(self) -> XMMRegister {
        RegisterBase::from_code(((self.code & HIGH_FP_CODE_MASK) as i8).wrapping_add(1))
    }
}

pub const HIGH_FP_CODE_MASK: u8 = ((1i32 << BITS_PER_FP_REG_CODE) - 1) as u8;

impl LiftoffRegister {
    #[inline]
    // DCHECK(is_gp());
    pub unsafe fn gp(self) -> Register { RegisterBase::from_code(self.code as i8) }

    #[inline]
    // DCHECK(is_fp());
    pub unsafe fn fp(self) -> XMMRegister {
        RegisterBase::from_code((self.code as i32 - AFTER_MAX_LIFTOFF_GP_REG_CODE) as i8)
    }

    #[inline]
    // DCHECK(is_simd128());
    pub unsafe fn simd128(self) -> XMMRegister {
        RegisterBase::from_code((self.code as i32 - AFTER_MAX_LIFTOFF_FP_REG_CODE) as i8)
    }

    #[inline]
    pub unsafe fn liftoff_code(self) -> i32 { self.code as i32 }

    #[inline]
    pub unsafe fn reg_class(self) -> RegClass {
        if self.is_gp() {
            return RegClass::GpReg;
        }
        if self.is_fp() {
            return RegClass::FpReg;
        }
        if self.is_simd128() {
            return RegClass::SIMD128_REG;
        }
        if self.is_gp_pair() {
            return RegClass::GP_REG_PAIR;
        }
        if self.is_fp_pair() {
            return RegClass::FP_REG_PAIR;
        }
        rt::unreachable()
    }

    #[inline]
    // DCHECK_EQ(is_gp_pair(), other.is_gp_pair());
    // DCHECK_EQ(is_fp_pair(), other.is_fp_pair());
    pub unsafe fn eq(self, other: Self) -> bool { self.code == other.code }

    #[inline]
    pub unsafe fn overlaps(this: *const Self, other: Self) -> bool {
        if (*this).is_pair() {
            return Self::overlaps(&(*this).low(), other) || Self::overlaps(&(*this).high(), other);
        }
        if other.is_pair() {
            return (*this).eq(other.low()) || (*this).eq(other.high());
        }
        (*this).eq(other)
    }

    #[inline]
    pub unsafe fn from_u8(code: u8) -> Self { Self { code } }
}

#[inline]
pub unsafe fn print_liftoff_register(os: *mut ostream, reg: LiftoffRegister) -> *mut ostream {
    if reg.is_gp_pair() {
        print_str(
            print_register(
                print_str(print_register(print_str(os, c"<".as_ptr()), reg.low_gp()), c"+".as_ptr()),
                reg.high_gp(),
            ),
            c">".as_ptr(),
        )
    } else if reg.is_fp_pair() {
        print_str(
            print_xmm_register(
                print_str(print_xmm_register(print_str(os, c"<".as_ptr()), reg.low_fp()), c"+".as_ptr()),
                reg.high_fp(),
            ),
            c">".as_ptr(),
        )
    } else if reg.is_gp() {
        print_register(os, reg.gp())
    } else if reg.is_fp() {
        print_xmm_register(os, reg.fp())
    } else if reg.is_simd128() {
        print_xmm_register(os, reg.simd128())
    } else {
        unreachable!()
    }
}

#[inline]
pub unsafe fn count_population(bits: u32) -> u32 { count_population_u32(bits) }

#[inline]
pub unsafe fn count_trailing_zeros(bits: u32) -> u32 { count_trailing_zeros_u32(bits) }

#[inline]
pub unsafe fn count_leading_zeros(bits: u32) -> u32 { count_leading_zeros_u32(bits) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffRegList {
    pub regs: u32,
}

impl LiftoffRegList {
    pub const GP_MASK: u32 = 37839;

    pub const FP_MASK: u32 = 0xff0000;

    /// Sets all even numbered fp registers.
    pub const EVEN_FP_SET_MASK: usize = 0x5555555555555555 << AFTER_MAX_LIFTOFF_GP_REG_CODE;

    pub const ODD_FP_SET_MASK: usize = 0xAAAAAAAAAAAAAAAA << AFTER_MAX_LIFTOFF_GP_REG_CODE;

    #[inline]
    pub unsafe fn new() -> Self { SIMD128_CACHE_REG_LIST }

    /// Allow to construct LiftoffRegList from a number of
    /// {Register|DoubleRegister|LiftoffRegister}.
    #[inline]
    pub unsafe fn with_regs_3<Regs0: Copy>(regs: Regs0, regs_2: Regs0) -> Self
    where
        Self: Set<Regs0>,
    {
        let mut this = Self { regs: 0 };
        <Self as Set<Regs0>>::set(&raw mut this, regs);
        <Self as Set<Regs0>>::set(&raw mut this, regs_2);
        this
    }

    #[inline]
    pub unsafe fn with_regs_2<Regs0: Copy>(regs: Regs0, regs_2: LiftoffRegister, regs_3: Regs0) -> Self
    where
        Self: Set<Regs0>,
    {
        let mut this = Self { regs: 0 };
        <Self as Set<Regs0>>::set(&raw mut this, regs);
        Self::set_liftoff_register(&raw mut this, regs_2);
        <Self as Set<Regs0>>::set(&raw mut this, regs_3);
        this
    }

    #[inline]
    pub unsafe fn with_regs<Regs0: Copy>(regs: Regs0) -> Self
    where
        Self: Set<Regs0>,
    {
        let mut this = Self { regs: 0 };
        <Self as Set<Regs0>>::set(&raw mut this, regs);
        this
    }

    #[inline]
    pub unsafe fn with_regs_liftoff_register_liftoff_register(
        regs: LiftoffRegister,
        regs_2: LiftoffRegister,
        regs_3: LiftoffRegister,
        regs_4: LiftoffRegister,
        regs_5: LiftoffRegister,
    ) -> Self {
        let mut this = Self { regs: 0 };
        Self::set_liftoff_register(&raw mut this, regs);
        Self::set_liftoff_register(&raw mut this, regs_2);
        Self::set_liftoff_register(&raw mut this, regs_3);
        Self::set_liftoff_register(&raw mut this, regs_4);
        Self::set_liftoff_register(&raw mut this, regs_5);
        this
    }

    #[inline]
    pub unsafe fn with_regs_liftoff_register(
        regs: LiftoffRegister,
        regs_2: LiftoffRegister,
        regs_3: LiftoffRegister,
        regs_4: LiftoffRegister,
    ) -> Self {
        let mut this = Self { regs: 0 };
        Self::set_liftoff_register(&raw mut this, regs);
        Self::set_liftoff_register(&raw mut this, regs_2);
        Self::set_liftoff_register(&raw mut this, regs_3);
        Self::set_liftoff_register(&raw mut this, regs_4);
        this
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, reg: Register) -> Register {
        Self::set_liftoff_register(this, LiftoffRegister::new(reg)).gp()
    }

    #[inline]
    pub unsafe fn set_xmm_register(this: *mut Self, reg: XMMRegister) -> XMMRegister {
        Self::set_liftoff_register(this, LiftoffRegister::from_xmm_register(reg)).fp()
    }

    #[inline]
    pub unsafe fn set_liftoff_register(this: *mut Self, reg: LiftoffRegister) -> LiftoffRegister {
        if reg.is_pair() {
            (*this).regs |= 1u32.wrapping_shl(reg.low().liftoff_code() as u32);
            (*this).regs |= 1u32.wrapping_shl(reg.high().liftoff_code() as u32);
        } else {
            (*this).regs |= 1u32.wrapping_shl(reg.liftoff_code() as u32);
        }
        reg
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self, reg: LiftoffRegister) -> LiftoffRegister {
        if reg.is_pair() {
            (*this).regs &= !1u32.wrapping_shl(reg.low().liftoff_code() as u32);
            (*this).regs &= !1u32.wrapping_shl(reg.high().liftoff_code() as u32);
        } else {
            (*this).regs &= !1u32.wrapping_shl(reg.liftoff_code() as u32);
        }
        reg
    }

    #[inline]
    pub unsafe fn clear_register(this: *mut Self, reg: Register) -> Register {
        Self::clear(this, LiftoffRegister::new(reg)).gp()
    }

    #[inline]
    pub unsafe fn has(self, mut reg: LiftoffRegister) -> bool {
        if reg.is_pair() {
            rt::dcheck!(self.has(reg.low()) == self.has(reg.high()));
            reg = reg.low();
        }
        (self.regs & 1u32.wrapping_shl(reg.liftoff_code() as u32)) != 0
    }

    #[inline]
    pub unsafe fn has_register(self, reg: Register) -> bool { self.has(LiftoffRegister::new(reg)) }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.regs == 0 }

    #[inline]
    pub unsafe fn get_num_regs_set(self) -> u32 { count_population(self.regs) }

    #[inline]
    pub unsafe fn bitand(self, other: Self) -> Self { Self::with_bits(self.regs & other.regs) }

    #[inline]
    pub unsafe fn bitor(self, other: Self) -> Self { Self::with_bits(self.regs | other.regs) }

    #[inline]
    pub unsafe fn bitor_assign(this: *mut Self, other: Self) -> *mut Self {
        (*this).regs |= other.regs;
        this
    }

    #[inline]
    pub unsafe fn get_adjacent_fp_regs_set(self) -> Self {
        // And regs with a right shifted version of itself, so reg[i] is set only
        // if reg[i+1] is set. We only care about the even fp registers.
        let available = (self.regs >> 1) & self.regs & Self::EVEN_FP_SET_MASK as u32;
        Self::with_bits(available)
    }

    #[inline]
    pub unsafe fn has_adjacent_fp_regs_set(self) -> bool { !self.get_adjacent_fp_regs_set().is_empty() }

    /// Returns a list where if any part of an adjacent pair of FP regs was set,
    /// both are set in the result. For example, [1, 4] is turned into [0, 1, 4, 5]
    /// because (0, 1) and (4, 5) are adjacent pairs.
    #[inline]
    pub unsafe fn spread_set_bits_to_adjacent_fp_regs(self) -> Self {
        let odd_regs = self.regs & Self::ODD_FP_SET_MASK as u32;
        let even_regs = self.regs & Self::EVEN_FP_SET_MASK as u32;
        Self::from_bits(self.regs | ((odd_regs >> 1) & Self::FP_MASK) | ((even_regs << 1) & Self::FP_MASK))
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.regs == other.regs }

    #[inline]
    pub unsafe fn get_first_reg_set(self) -> LiftoffRegister {
        let first_code = count_trailing_zeros(self.regs) as i32;
        LiftoffRegister::from_liftoff_code(first_code)
    }

    #[inline]
    pub unsafe fn get_last_reg_set(self) -> LiftoffRegister {
        let last_code = (8 * size_of::<u32>() - 1).wrapping_sub(count_leading_zeros(self.regs) as usize) as i32;
        LiftoffRegister::from_liftoff_code(last_code)
    }

    #[inline]
    pub unsafe fn mask_out(self, mask: Self) -> Self {
        // Masking out is guaranteed to return a correct reg list, hence no checks
        // needed.
        Self::from_bits(self.regs & !mask.regs)
    }

    #[inline]
    pub unsafe fn get_gp_list(this: *mut Self) -> RegListBase<Register> {
        Self::get_reg_list((*this).regs as usize, Self::GP_MASK as usize, 0)
    }

    #[inline]
    // DCHECK_EQ(bits, bits & (GP_MASK | FP_MASK | kSimd128Mask));
    pub unsafe fn from_bits(bits: u32) -> Self { Self::with_bits(bits) }

    /// Unchecked constructor. Only use for valid bits.
    #[inline]
    pub unsafe fn with_bits(bits: u32) -> Self { Self { regs: bits } }

    #[inline]
    pub unsafe fn get_reg_list(bits: usize, mask: usize, shift: i32) -> RegListBase<Register> {
        let gp_bits = (bits & mask).wrapping_shr(shift as u32);
        RegListBase::<Register>::from_bits(gp_bits as u16)
    }
}

pub trait Set<T>: Sized {
    unsafe fn set(this: *mut LiftoffRegList, reg: T) -> T;
}

rt::forward!(LiftoffRegList as Set<Register>: set(this: *mut Self, reg: Register) -> Register = Self::set);
rt::forward!(LiftoffRegList as Set<LiftoffRegister>: set(this: *mut Self, reg: LiftoffRegister) -> LiftoffRegister = Self::set_liftoff_register);
rt::forward!(LiftoffRegList as Eq<LiftoffRegList>: eq(this: Self, other: Self) -> bool = Self::eq);

pub const GP_CACHE_REG_LIST: LiftoffRegList = LiftoffRegList { regs: 37839 };

pub const FP_CACHE_REG_LIST: LiftoffRegList = LiftoffRegList { regs: 0xff0000 };

pub const SIMD128_CACHE_REG_LIST: LiftoffRegList = LiftoffRegList { regs: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffRegListIterator {
    pub remaining: LiftoffRegList,
}

impl LiftoffRegListIterator {
    #[inline]
    pub unsafe fn deref(this: *mut Self) -> LiftoffRegister { (*this).remaining.get_first_reg_set() }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        LiftoffRegList::clear(&raw mut (*this).remaining, (*this).remaining.get_first_reg_set());
        this
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.remaining.eq(other.remaining) }

    #[inline]
    pub unsafe fn new(remaining: LiftoffRegList) -> Self { Self { remaining } }
}

impl LiftoffRegList {
    #[inline]
    pub unsafe fn begin(self) -> LiftoffRegListIterator { LiftoffRegListIterator::new(self) }

    #[inline]
    pub unsafe fn end(self) -> LiftoffRegListIterator { LiftoffRegListIterator::new(Self::new()) }
}

#[inline]
pub unsafe fn get_cache_reg_list(rc: RegClass) -> LiftoffRegList {
    if HAS_INDEPENDENT_SIMD128_REGS && matches!(rc, RegClass::SIMD128_REG) {
        return SIMD128_CACHE_REG_LIST;
    }
    const { assert!(RegClass::GpReg as i32 == 0 && RegClass::FpReg as i32 == 1) };
    *(REG_LISTS.p() as *const LiftoffRegList).offset(rc as isize)
}

pub static REG_LISTS: rt::Const<[LiftoffRegList; 2]> = rt::Const::new([GP_CACHE_REG_LIST, FP_CACHE_REG_LIST]);

#[inline]
pub unsafe fn print_liftoff_reg_list(os: *mut ostream, mut reglist: LiftoffRegList) -> *mut ostream {
    print_str(os, c"{".as_ptr());
    let mut first = true;
    while !reglist.is_empty() {
        let reg = reglist.get_first_reg_set();
        LiftoffRegList::clear(&raw mut reglist, reg);
        print_liftoff_register(print_str(os, if first { rt::EMPTY.as_ptr() } else { c", ".as_ptr() }), reg);
        first = false;
    }
    print_str(os, c"}".as_ptr())
}

rt::forward!(*mut ostream as OpShl<LiftoffRegList>: op_shl(os: Self, reglist: LiftoffRegList) -> Self = print_liftoff_reg_list);
