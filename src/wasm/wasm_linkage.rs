// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-linkage.h

use crate::src::codegen::aligned_slot_allocator::AlignedSlotAllocator;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{
    ElementSizeInBytes, IsFloatingPoint, IsSimd128, MachineRepresentation, MachineType,
};
use crate::src::codegen::x64::register_x64::{
    Register, XMMRegister, r9, rax, rbx, rcx, rdx, rsi, xmm1, xmm2, xmm3, xmm4, xmm5, xmm6,
};
use crate::src::copies::lib::array::array_XMMRegister_0;

// ===========================================================================
// == x64 ====================================================================
// ===========================================================================
pub static kGpParamRegisters: rt::Const<[Register; 6]> = rt::Const::new([rsi, rax, rdx, rcx, rbx, r9]);

pub static kGpReturnRegisters: rt::Const<[Register; 2]> = rt::Const::new([rax, rdx]);

pub static kFpParamRegisters: rt::Const<[XMMRegister; 6]> = rt::Const::new([xmm1, xmm2, xmm3, xmm4, xmm5, xmm6]);

pub static kFpReturnRegisters: rt::Const<[XMMRegister; 2]> = rt::Const::new([xmm1, xmm2]);

pub static kSimd128ParamRegisters: rt::Const<array_XMMRegister_0> = rt::Const::new(rt::zeroed());

pub static kSimd128ReturnRegisters: rt::Const<array_XMMRegister_0> = rt::Const::new(rt::zeroed());

pub const kIsFpAlwaysDouble: bool = false;

pub const kIsBigEndian: bool = false;

pub const kIsBigEndianOnSim: bool = false;

pub const kFP32NeedNanBox: bool = false;

// The parameter index where the trusted instance data should be placed in wasm
// call descriptors. This is used by the Int64Lowering::LowerNode method.
pub const kWasmInstanceDataParameterIndex: i32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageAllocator {
    pub gp_count_: i32,
    pub gp_offset_: i32,
    pub gp_regs_: *const Register,
    pub fp_count_: i32,
    pub fp_offset_: i32,
    pub fp_regs_: *const XMMRegister,
    pub simd128_count_: i32,
    pub simd128_offset_: i32,
    pub simd128_regs_: *const XMMRegister,
    pub slot_allocator_: AlignedSlotAllocator,
}

impl LinkageAllocator {
    #[inline]
    pub unsafe fn new(
        gp: *const Register,
        gpc: i32,
        fp: *const XMMRegister,
        fpc: i32,
        simd128: *const XMMRegister,
        simd128c: i32,
    ) -> Self {
        Self {
            gp_count_: gpc,
            gp_offset_: 0,
            gp_regs_: gp,
            fp_count_: fpc,
            fp_offset_: 0,
            fp_regs_: fp,
            simd128_count_: simd128c,
            simd128_offset_: 0,
            simd128_regs_: simd128,
            slot_allocator_: AlignedSlotAllocator::new(),
        }
    }

    #[inline]
    pub unsafe fn CanAllocateGP(this: *const Self) -> bool { (*this).gp_offset_ < (*this).gp_count_ }

    #[inline]
    pub unsafe fn CanAllocateFP(this: *const Self, rep: MachineRepresentation) -> bool {
        (*this).fp_offset_ < (*this).fp_count_
    }

    #[inline]
    pub unsafe fn CanAllocateSimd128(this: *const Self, rep: MachineRepresentation) -> bool {
        (*this).simd128_offset_ < (*this).simd128_count_
    }

    #[inline]
    pub unsafe fn NextGpReg(this: *mut Self) -> i32 {
        (*(*this).gp_regs_.offset({
            let v_1 = (*this).gp_offset_;
            (*this).gp_offset_ = v_1.wrapping_add(1);
            v_1
        } as isize))
        .base
        .code() as i32
    }

    #[inline]
    pub unsafe fn NextFpReg(this: *mut Self, rep: MachineRepresentation) -> i32 {
        (*(*this).fp_regs_.offset({
            let v_1 = (*this).fp_offset_;
            (*this).fp_offset_ = v_1.wrapping_add(1);
            v_1
        } as isize))
        .base
        .code() as i32
    }

    #[inline]
    pub unsafe fn HasSimd128Regs(this: *const Self) -> bool { (*this).simd128_count_ > 0 }

    #[inline]
    pub unsafe fn NextSimd128Reg(this: *mut Self) -> i32 {
        (*(*this).simd128_regs_.offset({
            let v_1 = (*this).simd128_offset_;
            (*this).simd128_offset_ = v_1.wrapping_add(1);
            v_1
        } as isize))
        .base
        .code() as i32
    }

    // Stackslots are counted upwards starting from 0 (or the offset set by
    // {SetStackOffset}. If {type} needs more than one stack slot, the lowest
    // used stack slot is returned.
    #[inline]
    pub unsafe fn NextStackSlot(this: *mut Self, type_: MachineRepresentation) -> i32 {
        let num_slots = AlignedSlotAllocator::NumSlotsForWidth(ElementSizeInBytes(type_));
        let slot = AlignedSlotAllocator::Allocate(&raw mut (*this).slot_allocator_, num_slots);
        slot
    }

    #[inline]
    pub unsafe fn NumStackSlots(this: *const Self) -> i32 { (*this).slot_allocator_.Size() }

    #[inline]
    pub unsafe fn EndSlotArea(this: *mut Self) {
        AlignedSlotAllocator::AllocateUnaligned(&raw mut (*this).slot_allocator_, 0);
    }
}

// Helper for allocating either a GP, FP or Simd128 reg, or the next stack slot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageLocationAllocator {
    pub allocator_: LinkageAllocator,
    // Since params and returns are in different stack frames, we must allocate
    // them separately. Parameter slots don't need an offset, but return slots
    // must be offset to just before the param slots, using this |slot_offset_|.
    pub slot_offset_: i32,
}

impl LinkageLocationAllocator {
    #[inline]
    pub unsafe fn new_2_2_0(
        gp: *const [Register; 2],
        fp: *const [XMMRegister; 2],
        simd128: array_XMMRegister_0,
        slot_offset: i32,
    ) -> Self {
        Self {
            allocator_: LinkageAllocator::new(gp as *const Register, 2, fp as *const XMMRegister, 2, simd128.data(), 0),
            slot_offset_: slot_offset,
        }
    }

    #[inline]
    pub unsafe fn new_6_6_0(
        gp: *const [Register; 6],
        fp: *const [XMMRegister; 6],
        simd128: array_XMMRegister_0,
        slot_offset: i32,
    ) -> Self {
        Self {
            allocator_: LinkageAllocator::new(gp as *const Register, 6, fp as *const XMMRegister, 6, simd128.data(), 0),
            slot_offset_: slot_offset,
        }
    }

    #[inline]
    pub unsafe fn Next(this: *mut Self, rep: MachineRepresentation) -> LinkageLocation {
        let type_ = MachineType::TypeForRepresentation(rep, true);
        if IsSimd128(rep) && LinkageAllocator::HasSimd128Regs(&raw const (*this).allocator_) {
            if LinkageAllocator::CanAllocateSimd128(&raw const (*this).allocator_, rep) {
                let reg_code = LinkageAllocator::NextSimd128Reg(&raw mut (*this).allocator_);
                return LinkageLocation::ForRegister(reg_code, type_);
            }
        } else if IsFloatingPoint(rep) {
            if LinkageAllocator::CanAllocateFP(&raw const (*this).allocator_, rep) {
                let reg_code = LinkageAllocator::NextFpReg(&raw mut (*this).allocator_, rep);
                return LinkageLocation::ForRegister(reg_code, type_);
            }
        } else if LinkageAllocator::CanAllocateGP(&raw const (*this).allocator_) {
            let reg_code = LinkageAllocator::NextGpReg(&raw mut (*this).allocator_);
            return LinkageLocation::ForRegister(reg_code, type_);
        }
        // Cannot use register; use stack slot.
        let index: i32 = (-1i32).wrapping_sub(
            (*this).slot_offset_.wrapping_add(LinkageAllocator::NextStackSlot(&raw mut (*this).allocator_, rep)),
        );
        LinkageLocation::ForCallerFrameSlot(index, type_)
    }

    #[inline]
    pub unsafe fn NumStackSlots(this: *const Self) -> i32 {
        LinkageAllocator::NumStackSlots(&raw const (*this).allocator_)
    }

    #[inline]
    pub unsafe fn EndSlotArea(this: *mut Self) { LinkageAllocator::EndSlotArea(&raw mut (*this).allocator_); }
}
