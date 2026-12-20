// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/liftoff-varstate.h

use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::NewWithKind;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::wasm::baseline::liftoff_register::LiftoffRegister;
use crate::src::wasm::value_type::ValueKind;
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "dchecks")]
use crate::{src::wasm::baseline::liftoff_register::reg_class_for};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffVarState {
    pub loc: LiftoffVarStateLocation,
    /// TODO(wasm): This is redundant, the decoder already knows the type of each
    /// stack value. Try to collapse.
    pub kind: ValueKind,
    /// used if loc == IntConst
    pub i32_const: i32,
    pub spill_offset: i32,
}

impl LiftoffVarState {
    /// used if loc == Register
    #[inline(always)]
    pub unsafe fn reg_value(&self) -> *mut LiftoffRegister { &raw const self.i32_const as *mut LiftoffRegister }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LiftoffVarStateLocation {
    Stack,
    Register,
    IntConst,
}

impl LiftoffVarState {
    #[inline]
    // DCHECK_LE(0, offset);
    pub unsafe fn new(kind: ValueKind, offset: i32) -> Self {
        Self { loc: LiftoffVarStateLocation::Stack, kind, i32_const: 0, spill_offset: offset }
    }

    #[inline]
    pub unsafe fn with_value(kind: ValueKind, r: LiftoffRegister, offset: i32) -> Self {
        let mut this = Self { loc: LiftoffVarStateLocation::Register, kind, i32_const: 0, spill_offset: offset };
        *this.reg_value() = r;
        rt::dcheck!(r.reg_class() == reg_class_for(kind));
        rt::dcheck!(0 <= offset);
        this
    }

    #[inline]
    // DCHECK(kind == kI32 || kind == I64 || kind == F32 || kind == F64);
    // DCHECK_LE(0, offset);
    pub unsafe fn with_offset(kind: ValueKind, i32_const: i32, offset: i32) -> Self {
        Self { loc: LiftoffVarStateLocation::IntConst, kind, i32_const, spill_offset: offset }
    }

    #[inline]
    pub unsafe fn is_stack(self) -> bool { matches!(self.loc, LiftoffVarStateLocation::Stack) }

    #[inline]
    pub unsafe fn is_gp_reg(mut self) -> bool {
        matches!(self.loc, LiftoffVarStateLocation::Register) && (*self.reg_value()).is_gp()
    }

    #[inline]
    pub unsafe fn is_fp_reg(mut self) -> bool {
        matches!(self.loc, LiftoffVarStateLocation::Register) && (*self.reg_value()).is_fp()
    }

    #[inline]
    pub unsafe fn is_simd128_reg(mut self) -> bool {
        matches!(self.loc, LiftoffVarStateLocation::Register) && (*self.reg_value()).is_simd128()
    }

    #[inline]
    pub unsafe fn is_gp_reg_pair(mut self) -> bool {
        matches!(self.loc, LiftoffVarStateLocation::Register) && (*self.reg_value()).is_gp_pair()
    }

    #[inline]
    pub unsafe fn is_fp_reg_pair(mut self) -> bool {
        matches!(self.loc, LiftoffVarStateLocation::Register) && (*self.reg_value()).is_fp_pair()
    }

    #[inline]
    pub unsafe fn is_reg(self) -> bool { matches!(self.loc, LiftoffVarStateLocation::Register) }

    #[inline]
    pub unsafe fn is_const(self) -> bool { matches!(self.loc, LiftoffVarStateLocation::IntConst) }

    #[inline]
    pub unsafe fn kind(self) -> ValueKind { self.kind }

    #[inline]
    pub unsafe fn loc(self) -> LiftoffVarStateLocation { self.loc }

    /// The constant as 32-bit value, to be sign-extended if {kind()} is 64-bit.
    #[inline]
    // DCHECK_EQ(loc, IntConst);
    pub unsafe fn i32_const(self) -> i32 { self.i32_const }

    #[inline]
    pub unsafe fn constant(this: *const Self) -> WasmValue {
        rt::dcheck!(matches!((*this).loc, LiftoffVarStateLocation::IntConst));
        match (*this).kind {
            ValueKind::I32 => {
                rt::local!(v = WasmValue::construct_from_i32((*this).i32_const));
                *v
            }
            ValueKind::I64 => {
                rt::local!(v = WasmValue::construct_from_isize((*this).i32_const as isize));
                *v
            }
            ValueKind::F32 => {
                rt::local!(v = WasmValue::construct_from_float32(Float32::from_bits((*this).i32_const as u32)));
                *v
            }
            ValueKind::F64 => {
                rt::local!(v = WasmValue::construct_from_float64(Float64::from_bits((*this).i32_const as usize)));
                *v
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn offset(self) -> i32 { self.spill_offset }

    #[inline]
    pub unsafe fn set_offset(this: *mut Self, offset: i32) {
        rt::dcheck!(0 <= (*this).spill_offset);
        (*this).spill_offset = offset;
    }

    #[inline]
    // DCHECK_EQ(loc, Register);
    pub unsafe fn reg(mut self) -> LiftoffRegister { *self.reg_value() }

    #[inline]
    pub unsafe fn make_stack(this: *mut Self) { (*this).loc = LiftoffVarStateLocation::Stack; }

    #[inline]
    pub unsafe fn make_register(this: *mut Self, r: LiftoffRegister) {
        (*this).loc = LiftoffVarStateLocation::Register;
        *(*this).reg_value() = r;
    }

    #[inline]
    pub unsafe fn make_constant(this: *mut Self, i32_const: i32) {
        rt::dcheck!(matches!((*this).kind, ValueKind::I32 | ValueKind::I64 | ValueKind::F32 | ValueKind::F64));
        (*this).loc = LiftoffVarStateLocation::IntConst;
        (*this).i32_const = i32_const;
    }

    /// Copy src to this, except for offset, since src and this could have been
    /// from different stack states.
    #[inline]
    pub unsafe fn copy(this: *mut Self, src: Self) {
        (*this).loc = src.loc();
        (*this).kind = src.kind();
        if matches!((*this).loc, LiftoffVarStateLocation::Register) {
            *(*this).reg_value() = src.reg();
        } else if matches!((*this).loc, LiftoffVarStateLocation::IntConst) {
            (*this).i32_const = src.i32_const();
        }
    }
}

rt::forward!(LiftoffVarState as NewWithKind<LiftoffRegister>: new(kind: ValueKind, r: LiftoffRegister, offset: i32) -> Self = Self::with_value);
rt::forward!(LiftoffVarState as NewWithKind<i32>: new(kind: ValueKind, i32_const: i32, offset: i32) -> Self = Self::with_offset);
