// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/liftoff-varstate.h

use crate::src::base::logging::V8_Fatal;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::wasm::baseline::liftoff_register::LiftoffRegister;
use crate::src::wasm::value_type::{ValueKind, kF32, kF64, kI32, kI64};
use crate::src::wasm::wasm_value::WasmValue;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffVarState {
    pub loc_: LiftoffVarState_Location,
    /// TODO(wasm): This is redundant, the decoder already knows the type of each
    /// stack value. Try to collapse.
    pub kind_: ValueKind,
    /// used if loc_ == kIntConst
    pub i32_const_: i32,
    pub spill_offset_: i32,
}

impl LiftoffVarState {
    /// used if loc_ == kRegister
    #[inline(always)]
    pub unsafe fn reg_(&self) -> *mut LiftoffRegister { (&raw const *self as *mut u8).add(4) as *mut LiftoffRegister }
}

pub type LiftoffVarState_Location = u8;
impl LiftoffVarState {
    pub const kStack: LiftoffVarState_Location = 0;
    pub const kRegister: LiftoffVarState_Location = 1;
    pub const kIntConst: LiftoffVarState_Location = 2;

    #[inline]
    pub unsafe fn new(kind: ValueKind, offset: i32) -> Self {
        Self { loc_: Self::kStack, kind_: kind, i32_const_: 0, spill_offset_: offset }
    }

    #[inline]
    pub unsafe fn new_LiftoffRegister(kind: ValueKind, r: LiftoffRegister, offset: i32) -> Self {
        let mut this = Self { loc_: Self::kRegister, kind_: kind, i32_const_: 0, spill_offset_: offset };
        *this.reg_() = r;
        this
    }

    #[inline]
    pub unsafe fn new_i32(kind: ValueKind, i32_const: i32, offset: i32) -> Self {
        Self { loc_: Self::kIntConst, kind_: kind, i32_const_: i32_const, spill_offset_: offset }
    }

    #[inline]
    pub unsafe fn is_stack(self) -> bool { self.loc_ == Self::kStack }

    #[inline]
    pub unsafe fn is_gp_reg(mut self) -> bool { self.loc_ == Self::kRegister && (*self.reg_()).is_gp() }

    #[inline]
    pub unsafe fn is_fp_reg(mut self) -> bool { self.loc_ == Self::kRegister && (*self.reg_()).is_fp() }

    #[inline]
    pub unsafe fn is_simd128_reg(mut self) -> bool { self.loc_ == Self::kRegister && (*self.reg_()).is_simd128() }

    #[inline]
    pub unsafe fn is_gp_reg_pair(mut self) -> bool { self.loc_ == Self::kRegister && (*self.reg_()).is_gp_pair() }

    #[inline]
    pub unsafe fn is_fp_reg_pair(mut self) -> bool { self.loc_ == Self::kRegister && (*self.reg_()).is_fp_pair() }

    #[inline]
    pub unsafe fn is_reg(self) -> bool { self.loc_ == Self::kRegister }

    #[inline]
    pub unsafe fn is_const(self) -> bool { self.loc_ == Self::kIntConst }

    #[inline]
    pub unsafe fn kind(self) -> ValueKind { self.kind_ }

    #[inline]
    pub unsafe fn loc(self) -> LiftoffVarState_Location { self.loc_ }

    /// The constant as 32-bit value, to be sign-extended if {kind()} is 64-bit.
    #[inline]
    pub unsafe fn i32_const(self) -> i32 { self.i32_const_ }

    #[inline]
    pub unsafe fn constant(this: *const Self) -> WasmValue {
        match (*this).kind_ {
            kI32 => {
                rt::local!(v_1, WasmValue);
                WasmValue::ctor_i32(v_1, (*this).i32_const_);
                *v_1
            }
            kI64 => {
                rt::local!(v_2, WasmValue);
                WasmValue::ctor_isize(v_2, (*this).i32_const_ as isize);
                *v_2
            }
            kF32 => {
                rt::local!(v_3, WasmValue);
                WasmValue::ctor_Float32(v_3, Float32::FromBits((*this).i32_const_ as u32));
                *v_3
            }
            kF64 => {
                rt::local!(v_4, WasmValue);
                WasmValue::ctor_Float64(v_4, Float64::FromBits((*this).i32_const_ as usize));
                *v_4
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn offset(self) -> i32 { self.spill_offset_ }

    #[inline]
    pub unsafe fn set_offset(this: *mut Self, offset: i32) { (*this).spill_offset_ = offset; }

    #[inline]
    pub unsafe fn reg(mut self) -> LiftoffRegister { *self.reg_() }

    #[inline]
    pub unsafe fn MakeStack(this: *mut Self) { (*this).loc_ = Self::kStack; }

    #[inline]
    pub unsafe fn MakeRegister(this: *mut Self, r: LiftoffRegister) {
        (*this).loc_ = Self::kRegister;
        *(*this).reg_() = r;
    }

    #[inline]
    pub unsafe fn MakeConstant(this: *mut Self, i32_const: i32) {
        (*this).loc_ = Self::kIntConst;
        (*this).i32_const_ = i32_const;
    }

    /// Copy src to this, except for offset, since src and this could have been
    /// from different stack states.
    #[inline]
    pub unsafe fn Copy_(this: *mut Self, src: Self) {
        (*this).loc_ = src.loc();
        (*this).kind_ = src.kind();
        if (*this).loc_ == Self::kRegister {
            *(*this).reg_() = src.reg();
        } else if (*this).loc_ == Self::kIntConst {
            (*this).i32_const_ = src.i32_const();
        }
    }
}
