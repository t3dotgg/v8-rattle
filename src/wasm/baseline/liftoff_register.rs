// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/liftoff-register.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::array::__Cr_array_b7f31;
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::register_base::{RegisterBase, op_shl_Register_const_i8_ptr, op_shl_XMMRegister_const_i8_ptr};
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister, kFPAliasing};
use crate::src::common::globals::{aliasing_kind, kSystemPointerSize};
use crate::src::copies::base::bits::{CountLeadingZeros_u32_32, CountTrailingZeros_u32_32};
use crate::src::wasm::value_type::{ValueKind, kF32, kI64, kS128};

pub const kNeedI64RegPair: bool = kSystemPointerSize == 4;

pub const kNeedS128RegPair: bool = kFPAliasing == aliasing_kind::kCombine;

pub const kHasIndependentSimd128Regs: bool = kFPAliasing == aliasing_kind::kIndependent;

pub type RegClass = u8;
pub const kGpReg: RegClass = 0;
pub const kFpReg: RegClass = 1;
pub const kNoReg: RegClass = kFpReg
    .wrapping_add(1)
    .wrapping_add(kNeedI64RegPair as u8)
    .wrapping_add(kNeedS128RegPair as u8)
    .wrapping_add(kHasIndependentSimd128Regs as u8);
pub const kSimd128Reg: RegClass = if kHasIndependentSimd128Regs { kFpReg.wrapping_add(1) } else { kNoReg };
pub const kGpRegPair: RegClass = if kNeedI64RegPair { kFpReg.wrapping_add(1) } else { kNoReg };
pub const kFpRegPair: RegClass =
    if kNeedS128RegPair { kFpReg.wrapping_add(1).wrapping_add(kNeedI64RegPair as u8) } else { kNoReg };

const _: () = assert!(
    !kHasIndependentSimd128Regs || (kGpRegPair as i32 == kNoReg as i32 && kFpRegPair as i32 == kNoReg as i32),
    "If simd128 registers are independent, no reg pairs exist"
);

const _: () = assert!(
    kNeedI64RegPair as i32 == (kGpRegPair as i32 != kNoReg as i32) as i32,
    "kGpRegPair equals kNoReg if unused"
);

const _: () = assert!(
    kNeedS128RegPair as i32 == (kFpRegPair as i32 != kNoReg as i32) as i32,
    "kFpRegPair equals kNoReg if unused"
);

const _: () = assert!(
    kHasIndependentSimd128Regs as i32 == (kSimd128Reg as i32 != kNoReg as i32) as i32,
    "kSimd128Reg equals kNoReg if unused"
);

pub type RegPairHalf = u8;
pub const kLowWord: RegPairHalf = 0;
pub const kHighWord: RegPairHalf = 1;

#[inline]
pub unsafe fn needs_gp_reg_pair(kind: ValueKind) -> bool { kNeedI64RegPair && kind == kI64 }

#[inline]
pub unsafe fn needs_fp_reg_pair(kind: ValueKind) -> bool { kNeedS128RegPair && kind == kS128 }

#[inline]
pub unsafe fn reg_class_for(kind: ValueKind) -> RegClass {
    // Statically generate an array that we use for lookup at runtime.
    let rc = *__Cr_array_b7f31::<RegClass, 11>::op_index_const(reg_class_for_kRegClasses.p(), kind as usize);
    rc
}

pub static reg_class_for_kRegClasses: rt::Const<__Cr_array_b7f31<RegClass, 11>> =
    rt::Const::new(__Cr_array_b7f31::<RegClass, 11> {
        __elems_: [2, kGpReg, kGpReg, kFpReg, kFpReg, kFpReg, kGpReg, kGpReg, kFpReg, kGpReg, kGpReg],
    });

// Description of LiftoffRegister code encoding.
// This example uses the ARM architecture, which as of writing has:
// - 9 GP registers, requiring 4 bits
// - 13 FP registers, requiring 5 bits
// - kNeedI64RegPair is true
// - kNeedS128RegPair is true
// - thus, kBitsPerRegPair is 2 + 2 * 4 = 10
// - storage_t is uint16_t
// The table below illustrates how each RegClass is encoded, with brackets
// surrounding the bits which encode the register number.
//
// +----------------+------------------+
// | RegClass       | Example          |
// +----------------+------------------+
// | kGpReg (1)     | [00 0000   0000] |
// | kFpReg (2)     | [00 0000   1001] |
// | kGpRegPair (3) | 01 [0000] [0001] |
// | kFpRegPair (4) | 10  000[0  0010] |
// +----------------+------------------+
//
// gp and fp registers are encoded in the same index space, which means that
// code has to check for kGpRegPair and kFpRegPair before it can treat the code
// as a register code.
// (1) [0 .. kMaxGpRegCode] encodes gp registers
// (2) [kMaxGpRegCode + 1 .. kMaxGpRegCode + kMaxFpRegCode] encodes fp
// registers, so in this example, 1001 is really fp register 0.
// (2b) On architectures with independent simd128 registers, those are also
// encoded here, after the fp registers.
// (3) The second top bit is set for kGpRegPair, and the two gp registers are
// stuffed side by side in code. Note that this is not the second top bit of
// storage_t, since storage_t is larger than the number of meaningful bits we
// need for the encoding.
// (4) The top bit is set for kFpRegPair, and the fp register is stuffed into
// the bottom part of the code. Unlike (2), this is the fp register code itself
// (not sharing index space with gp), so in this example, it is fp register 2.

/// Maximum code of a gp cache register.
pub const kMaxGpRegCode: i32 = 15;

/// Maximum code of an fp cache register.
pub const kMaxFpRegCode: i32 = 7;

pub const kMaxSimd128RegCode: i32 = -1;

pub const kAfterMaxLiftoffGpRegCode: i32 = kMaxGpRegCode + 1;

pub const kAfterMaxLiftoffFpRegCode: i32 = kAfterMaxLiftoffGpRegCode + kMaxFpRegCode + 1;

pub const kAfterMaxLiftoffSimd128RegCode: i32 = kAfterMaxLiftoffFpRegCode + kMaxSimd128RegCode + 1;

pub const kAfterMaxLiftoffRegCode: i32 = kAfterMaxLiftoffSimd128RegCode;

pub const kBitsPerGpRegCode: i32 = 4;

pub const kBitsPerFpRegCode: i32 = 3;

const _: () = assert!(2 * kBitsPerGpRegCode >= kBitsPerFpRegCode, "encoding for gp pair and fp pair collides");

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffRegister {
    pub code_: u8,
}

impl LiftoffRegister {
    #[inline]
    pub unsafe fn new_Register(reg: Register) -> Self { Self::new(reg.base.code() as u8) }

    #[inline]
    pub unsafe fn new_XMMRegister(reg: XMMRegister) -> Self {
        Self::new((kAfterMaxLiftoffGpRegCode + reg.base.code() as i32) as u8)
    }

    #[inline]
    pub unsafe fn from_liftoff_code(code: i32) -> Self {
        let reg = Self::new(code as u8);
        // Check that the code is correct by round-tripping through the
        // reg-class-specific constructor.
        reg
    }

    #[inline]
    pub unsafe fn from_code(rc: RegClass, code: i32) -> Self {
        match rc {
            kGpReg => return Self::new_Register(RegisterBase::<Register>::internal_from_code_i8_468cf(code as i8)),
            kFpReg => {
                return Self::new_XMMRegister(RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(code as i8));
            }
            kSimd128Reg => {
                return Self::new_XMMRegister(RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(code as i8));
            }
            _ => {}
        }
        rt::unreachable()
    }

    /// Shifts the register code depending on the type before converting to a
    /// LiftoffRegister.
    #[inline]
    pub unsafe fn from_external_code(rc: RegClass, kind: ValueKind, code: i32) -> Self {
        if kFPAliasing == aliasing_kind::kCombine && kind == kF32 {
            // Liftoff assumes a one-to-one mapping between float registers and
            // double registers, and so does not distinguish between f32 and f64
            // registers. The f32 register code must therefore be halved in order
            // to pass the f64 code to Liftoff.
            return Self::from_code(rc, code >> 1);
        }
        if kNeedS128RegPair && kind == kS128 {
            // Similarly for double registers and SIMD registers, the SIMD code
            // needs to be doubled to pass the f64 code to Liftoff.
            return Self::ForFpPair(RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e((code << 1) as i8));
        }
        Self::from_code(rc, code)
    }

    #[inline]
    pub unsafe fn ForPair(low: Register, high: Register) -> Self {
        let combined_code = (low.base.code() as i32
            | ((high.base.code() as i32) << kBitsPerGpRegCode)
            | (1 << (2 * kBitsPerGpRegCode))) as u8;
        Self::new(combined_code)
    }

    #[inline]
    pub unsafe fn ForFpPair(low: XMMRegister) -> Self {
        let combined_code = (low.base.code() as i32 | (2 << (2 * kBitsPerGpRegCode))) as u8;
        Self::new(combined_code)
    }

    #[inline]
    pub unsafe fn is_pair(self) -> bool {
        (kNeedI64RegPair || kNeedS128RegPair) && (self.code_ as i32 & (3 << (2 * kBitsPerGpRegCode))) != 0
    }

    #[inline]
    pub unsafe fn is_gp_pair(self) -> bool {
        kNeedI64RegPair && (self.code_ as i32 & (1 << (2 * kBitsPerGpRegCode))) != 0
    }

    #[inline]
    pub unsafe fn is_fp_pair(self) -> bool {
        kNeedS128RegPair && (self.code_ as i32 & (2 << (2 * kBitsPerGpRegCode))) != 0
    }

    #[inline]
    pub unsafe fn is_gp(self) -> bool { (self.code_ as i32) < kAfterMaxLiftoffGpRegCode }

    #[inline]
    pub unsafe fn is_fp(self) -> bool {
        self.code_ as i32 >= kAfterMaxLiftoffGpRegCode && (self.code_ as i32) < kAfterMaxLiftoffFpRegCode
    }

    #[inline]
    pub unsafe fn is_simd128(self) -> bool {
        kHasIndependentSimd128Regs
            && (self.code_ as i32 >= kAfterMaxLiftoffFpRegCode && (self.code_ as i32) < kAfterMaxLiftoffSimd128RegCode)
    }

    #[inline]
    pub unsafe fn low(self) -> Self {
        // Common case for most archs where only gp pair supported.
        if !kNeedS128RegPair {
            return Self::new_Register(self.low_gp());
        }
        if self.is_gp_pair() { Self::new_Register(self.low_gp()) } else { Self::new_XMMRegister(self.low_fp()) }
    }

    #[inline]
    pub unsafe fn high(self) -> Self {
        // Common case for most archs where only gp pair supported.
        if !kNeedS128RegPair {
            return Self::new_Register(self.high_gp());
        }
        if self.is_gp_pair() { Self::new_Register(self.high_gp()) } else { Self::new_XMMRegister(self.high_fp()) }
    }

    #[inline]
    pub unsafe fn low_gp(self) -> Register {
        RegisterBase::<Register>::internal_from_code_i8_468cf((self.code_ & LiftoffRegister_low_gp_kCodeMask) as i8)
    }
}

pub const LiftoffRegister_low_gp_kCodeMask: u8 = ((1i32 << kBitsPerGpRegCode) - 1) as u8;

impl LiftoffRegister {
    #[inline]
    pub unsafe fn high_gp(self) -> Register {
        RegisterBase::<Register>::internal_from_code_i8_468cf(
            ((self.code_ as i32 >> kBitsPerGpRegCode) & LiftoffRegister_high_gp_kCodeMask as i32) as i8,
        )
    }
}

pub const LiftoffRegister_high_gp_kCodeMask: u8 = ((1i32 << kBitsPerGpRegCode) - 1) as u8;

impl LiftoffRegister {
    #[inline]
    pub unsafe fn low_fp(self) -> XMMRegister {
        RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e((self.code_ & LiftoffRegister_low_fp_kCodeMask) as i8)
    }
}

pub const LiftoffRegister_low_fp_kCodeMask: u8 = ((1i32 << kBitsPerFpRegCode) - 1) as u8;

impl LiftoffRegister {
    #[inline]
    pub unsafe fn high_fp(self) -> XMMRegister {
        RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(
            ((self.code_ & LiftoffRegister_high_fp_kCodeMask) as i8).wrapping_add(1),
        )
    }
}

pub const LiftoffRegister_high_fp_kCodeMask: u8 = ((1i32 << kBitsPerFpRegCode) - 1) as u8;

impl LiftoffRegister {
    #[inline]
    pub unsafe fn gp(self) -> Register { RegisterBase::<Register>::internal_from_code_i8_468cf(self.code_ as i8) }

    #[inline]
    pub unsafe fn fp(self) -> XMMRegister {
        RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e((self.code_ as i32 - kAfterMaxLiftoffGpRegCode) as i8)
    }

    #[inline]
    pub unsafe fn simd128(self) -> XMMRegister {
        RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e((self.code_ as i32 - kAfterMaxLiftoffFpRegCode) as i8)
    }

    #[inline]
    pub unsafe fn liftoff_code(self) -> i32 { self.code_ as i32 }

    #[inline]
    pub unsafe fn reg_class(self) -> RegClass {
        if self.is_gp() {
            return kGpReg;
        }
        if self.is_fp() {
            return kFpReg;
        }
        if self.is_simd128() {
            return kSimd128Reg;
        }
        if self.is_gp_pair() {
            return kGpRegPair;
        }
        if self.is_fp_pair() {
            return kFpRegPair;
        }
        rt::unreachable()
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.code_ == other.code_ }

    #[inline]
    pub unsafe fn overlaps(this: *const Self, other: Self) -> bool {
        if (*this).is_pair() {
            return Self::overlaps(&(*this).low(), other) || Self::overlaps(&(*this).high(), other);
        }
        if other.is_pair() {
            return (*this).op_eq(other.low()) || (*this).op_eq(other.high());
        }
        (*this).op_eq(other)
    }

    #[inline]
    pub unsafe fn new(code: u8) -> Self { Self { code_: code } }
}

#[inline]
pub unsafe fn op_shl_LiftoffRegister(os: *mut ostream, reg: LiftoffRegister) -> *mut ostream {
    if reg.is_gp_pair() {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_Register_const_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_Register_const_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c"<".as_ptr()), reg.low_gp()),
                    c"+".as_ptr(),
                ),
                reg.high_gp(),
            ),
            c">".as_ptr(),
        )
    } else if reg.is_fp_pair() {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_XMMRegister_const_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_XMMRegister_const_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c"<".as_ptr()), reg.low_fp()),
                    c"+".as_ptr(),
                ),
                reg.high_fp(),
            ),
            c">".as_ptr(),
        )
    } else if reg.is_gp() {
        op_shl_Register_const_i8_ptr(os, reg.gp())
    } else if reg.is_fp() {
        op_shl_XMMRegister_const_i8_ptr(os, reg.fp())
    } else if reg.is_simd128() {
        op_shl_XMMRegister_const_i8_ptr(os, reg.simd128())
    } else {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[inline]
pub unsafe fn CountPopulation_u32(bits: u32) -> u32 { crate::src::copies::base::bits::CountPopulation_u32(bits) }

#[inline]
pub unsafe fn CountTrailingZeros_u32(bits: u32) -> u32 { CountTrailingZeros_u32_32(bits) }

#[inline]
pub unsafe fn CountLeadingZeros_u32(bits: u32) -> u32 { CountLeadingZeros_u32_32(bits) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffRegList {
    pub regs_: u32,
}

impl LiftoffRegList {
    pub const kGpMask: u32 = 37839;

    pub const kFpMask: u32 = 0xff0000;

    /// Sets all even numbered fp registers.
    pub const kEvenFpSetMask: usize = 0x5555555555555555 << kAfterMaxLiftoffGpRegCode;

    pub const kOddFpSetMask: usize = 0xAAAAAAAAAAAAAAAA << kAfterMaxLiftoffGpRegCode;

    #[inline]
    pub unsafe fn new() -> Self { kSimd128CacheRegList }

    /// Allow to construct LiftoffRegList from a number of
    /// {Register|DoubleRegister|LiftoffRegister}.
    #[inline]
    pub unsafe fn new_Register_Register(regs: Register, regs_2: Register) -> Self {
        let mut this = Self { regs_: 0 };
        Self::set(&raw mut this, regs);
        Self::set(&raw mut this, regs_2);
        this
    }

    #[inline]
    pub unsafe fn new_Register_6dea(regs: Register, regs_2: LiftoffRegister, regs_3: Register) -> Self {
        let mut this = Self { regs_: 0 };
        Self::set(&raw mut this, regs);
        Self::set_LiftoffRegister(&raw mut this, regs_2);
        Self::set(&raw mut this, regs_3);
        this
    }

    #[inline]
    pub unsafe fn new_Register(regs: Register) -> Self {
        let mut this = Self { regs_: 0 };
        Self::set(&raw mut this, regs);
        this
    }

    #[inline]
    pub unsafe fn new_LiftoffRegister_dcab(
        regs: LiftoffRegister,
        regs_2: LiftoffRegister,
        regs_3: LiftoffRegister,
        regs_4: LiftoffRegister,
        regs_5: LiftoffRegister,
    ) -> Self {
        let mut this = Self { regs_: 0 };
        Self::set_LiftoffRegister(&raw mut this, regs);
        Self::set_LiftoffRegister(&raw mut this, regs_2);
        Self::set_LiftoffRegister(&raw mut this, regs_3);
        Self::set_LiftoffRegister(&raw mut this, regs_4);
        Self::set_LiftoffRegister(&raw mut this, regs_5);
        this
    }

    #[inline]
    pub unsafe fn new_LiftoffRegister_007f(
        regs: LiftoffRegister,
        regs_2: LiftoffRegister,
        regs_3: LiftoffRegister,
        regs_4: LiftoffRegister,
    ) -> Self {
        let mut this = Self { regs_: 0 };
        Self::set_LiftoffRegister(&raw mut this, regs);
        Self::set_LiftoffRegister(&raw mut this, regs_2);
        Self::set_LiftoffRegister(&raw mut this, regs_3);
        Self::set_LiftoffRegister(&raw mut this, regs_4);
        this
    }

    #[inline]
    pub unsafe fn new_LiftoffRegister_5c2b(
        regs: LiftoffRegister,
        regs_2: LiftoffRegister,
        regs_3: LiftoffRegister,
    ) -> Self {
        let mut this = Self { regs_: 0 };
        Self::set_LiftoffRegister(&raw mut this, regs);
        Self::set_LiftoffRegister(&raw mut this, regs_2);
        Self::set_LiftoffRegister(&raw mut this, regs_3);
        this
    }

    #[inline]
    pub unsafe fn new_LiftoffRegister_LiftoffRegister(regs: LiftoffRegister, regs_2: LiftoffRegister) -> Self {
        let mut this = Self { regs_: 0 };
        Self::set_LiftoffRegister(&raw mut this, regs);
        Self::set_LiftoffRegister(&raw mut this, regs_2);
        this
    }

    #[inline]
    pub unsafe fn new_LiftoffRegister(regs: LiftoffRegister) -> Self {
        let mut this = Self { regs_: 0 };
        Self::set_LiftoffRegister(&raw mut this, regs);
        this
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, reg: Register) -> Register {
        Self::set_LiftoffRegister(this, LiftoffRegister::new_Register(reg)).gp()
    }

    #[inline]
    pub unsafe fn set_XMMRegister(this: *mut Self, reg: XMMRegister) -> XMMRegister {
        Self::set_LiftoffRegister(this, LiftoffRegister::new_XMMRegister(reg)).fp()
    }

    #[inline]
    pub unsafe fn set_LiftoffRegister(this: *mut Self, reg: LiftoffRegister) -> LiftoffRegister {
        if reg.is_pair() {
            (*this).regs_ |= 1u32.wrapping_shl(reg.low().liftoff_code() as u32);
            (*this).regs_ |= 1u32.wrapping_shl(reg.high().liftoff_code() as u32);
        } else {
            (*this).regs_ |= 1u32.wrapping_shl(reg.liftoff_code() as u32);
        }
        reg
    }

    #[inline]
    pub unsafe fn clear_LiftoffRegister(this: *mut Self, reg: LiftoffRegister) -> LiftoffRegister {
        if reg.is_pair() {
            (*this).regs_ &= !1u32.wrapping_shl(reg.low().liftoff_code() as u32);
            (*this).regs_ &= !1u32.wrapping_shl(reg.high().liftoff_code() as u32);
        } else {
            (*this).regs_ &= !1u32.wrapping_shl(reg.liftoff_code() as u32);
        }
        reg
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self, reg: Register) -> Register {
        Self::clear_LiftoffRegister(this, LiftoffRegister::new_Register(reg)).gp()
    }

    #[inline]
    pub unsafe fn has_LiftoffRegister(self, mut reg: LiftoffRegister) -> bool {
        if reg.is_pair() {
            reg = reg.low();
        }
        (self.regs_ & 1u32.wrapping_shl(reg.liftoff_code() as u32)) != 0
    }

    #[inline]
    pub unsafe fn has(self, reg: Register) -> bool { self.has_LiftoffRegister(LiftoffRegister::new_Register(reg)) }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.regs_ == 0 }

    #[inline]
    pub unsafe fn GetNumRegsSet(self) -> u32 { CountPopulation_u32(self.regs_) }

    #[inline]
    pub unsafe fn op_and(self, other: Self) -> Self { Self::new_u32(self.regs_ & other.regs_) }

    #[inline]
    pub unsafe fn op_or(self, other: Self) -> Self { Self::new_u32(self.regs_ | other.regs_) }

    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, other: Self) -> *mut Self {
        (*this).regs_ |= other.regs_;
        this
    }

    #[inline]
    pub unsafe fn GetAdjacentFpRegsSet(self) -> Self {
        // And regs_ with a right shifted version of itself, so reg[i] is set only
        // if reg[i+1] is set. We only care about the even fp registers.
        let available = (self.regs_ >> 1) & self.regs_ & Self::kEvenFpSetMask as u32;
        Self::new_u32(available)
    }

    #[inline]
    pub unsafe fn HasAdjacentFpRegsSet(self) -> bool { !self.GetAdjacentFpRegsSet().is_empty() }

    /// Returns a list where if any part of an adjacent pair of FP regs was set,
    /// both are set in the result. For example, [1, 4] is turned into [0, 1, 4, 5]
    /// because (0, 1) and (4, 5) are adjacent pairs.
    #[inline]
    pub unsafe fn SpreadSetBitsToAdjacentFpRegs(self) -> Self {
        let odd_regs = self.regs_ & Self::kOddFpSetMask as u32;
        let even_regs = self.regs_ & Self::kEvenFpSetMask as u32;
        Self::FromBits(self.regs_ | ((odd_regs >> 1) & Self::kFpMask) | ((even_regs << 1) & Self::kFpMask))
    }

    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool { self.regs_ == p1.regs_ }

    #[inline]
    pub unsafe fn GetFirstRegSet(self) -> LiftoffRegister {
        let first_code = CountTrailingZeros_u32(self.regs_) as i32;
        LiftoffRegister::from_liftoff_code(first_code)
    }

    #[inline]
    pub unsafe fn GetLastRegSet(self) -> LiftoffRegister {
        let last_code = (8 * size_of::<u32>() - 1).wrapping_sub(CountLeadingZeros_u32(self.regs_) as usize) as i32;
        LiftoffRegister::from_liftoff_code(last_code)
    }

    #[inline]
    pub unsafe fn MaskOut(self, mask: Self) -> Self {
        // Masking out is guaranteed to return a correct reg list, hence no checks
        // needed.
        Self::FromBits(self.regs_ & !mask.regs_)
    }

    #[inline]
    pub unsafe fn GetGpList(this: *mut Self) -> RegListBase<Register> {
        Self::GetRegList_RegListBase_Register((*this).regs_ as usize, Self::kGpMask as usize, 0)
    }

    #[inline]
    pub unsafe fn FromBits(bits: u32) -> Self { Self::new_u32(bits) }

    /// Unchecked constructor. Only use for valid bits.
    #[inline]
    pub unsafe fn new_u32(bits: u32) -> Self { Self { regs_: bits } }

    #[inline]
    pub unsafe fn GetRegList_RegListBase_Register(bits: usize, mask: usize, shift: i32) -> RegListBase<Register> {
        let gp_bits = (bits & mask).wrapping_shr(shift as u32);
        RegListBase::<Register>::FromBits(gp_bits as u16)
    }
}

pub const kGpCacheRegList: LiftoffRegList = LiftoffRegList { regs_: 37839 };

pub const kFpCacheRegList: LiftoffRegList = LiftoffRegList { regs_: 0xff0000 };

pub const kSimd128CacheRegList: LiftoffRegList = LiftoffRegList { regs_: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffRegList_Iterator_ {
    pub remaining_: LiftoffRegList,
}

impl LiftoffRegList_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> LiftoffRegister { (*this).remaining_.GetFirstRegSet() }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        LiftoffRegList::clear_LiftoffRegister(&raw mut (*this).remaining_, (*this).remaining_.GetFirstRegSet());
        this
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.remaining_.op_eq(other.remaining_) }

    #[inline]
    pub unsafe fn new(remaining: LiftoffRegList) -> Self { Self { remaining_: remaining } }
}

impl LiftoffRegList {
    #[inline]
    pub unsafe fn begin(self) -> LiftoffRegList_Iterator_ { LiftoffRegList_Iterator_::new(self) }

    #[inline]
    pub unsafe fn end(self) -> LiftoffRegList_Iterator_ { LiftoffRegList_Iterator_::new(Self::new()) }
}

#[inline]
pub unsafe fn GetCacheRegList(rc: RegClass) -> LiftoffRegList {
    if kHasIndependentSimd128Regs && rc == kSimd128Reg {
        return kSimd128CacheRegList;
    }
    const { assert!(kGpReg as i32 == 0 && kFpReg as i32 == 1) };
    *(GetCacheRegList_kRegLists.p() as *const LiftoffRegList).offset(rc as isize)
}

pub static GetCacheRegList_kRegLists: rt::Const<[LiftoffRegList; 2]> =
    rt::Const::new([kGpCacheRegList, kFpCacheRegList]);

#[inline]
pub unsafe fn op_shl(os: *mut ostream, mut reglist: LiftoffRegList) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
    let mut first = true;
    while !reglist.is_empty() {
        let reg = reglist.GetFirstRegSet();
        LiftoffRegList::clear_LiftoffRegister(&raw mut reglist, reg);
        op_shl_LiftoffRegister(
            op_shl_char_traits_i8_i8_ptr(os, if first { rt::EMPTY.as_ptr() } else { c", ".as_ptr() }),
            reg,
        );
        first = false;
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr())
}
