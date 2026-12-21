// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-linkage.h

use crate::lib::array::array_0;
use crate::src::codegen::aligned_slot_allocator::AlignedSlotAllocator;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{
    MachineRepresentation, MachineType, element_size_in_bytes, is_floating_point, is_simd128,
};
use crate::src::codegen::x64::register_x64::{
    R9, RAX, RBX, RCX, RDX, RSI, Register, XMM1, XMM2, XMM3, XMM4, XMM5, XMM6, XMMRegister,
};
use rt::{Place as _, Ptr, Text as _};

/// ===========================================================================
/// == x64 ====================================================================
/// ===========================================================================
pub static GP_PARAM_REGISTERS: rt::Const<[Register; 6]> = rt::Const::new([RSI, RAX, RDX, RCX, RBX, R9]);

pub static GP_RETURN_REGISTERS: rt::Const<[Register; 2]> = rt::Const::new([RAX, RDX]);

pub static FP_PARAM_REGISTERS: rt::Const<[XMMRegister; 6]> = rt::Const::new([XMM1, XMM2, XMM3, XMM4, XMM5, XMM6]);

pub static FP_RETURN_REGISTERS: rt::Const<[XMMRegister; 2]> = rt::Const::new([XMM1, XMM2]);

pub static SIMD128_PARAM_REGISTERS: rt::Const<array_0<XMMRegister, 1>> = rt::Const::new(rt::zeroed());

pub static SIMD128_RETURN_REGISTERS: rt::Const<array_0<XMMRegister, 1>> = rt::Const::new(rt::zeroed());

pub const IS_FP_ALWAYS_DOUBLE: bool = false;

pub const IS_BIG_ENDIAN: bool = false;

pub const IS_BIG_ENDIAN_ON_SIM: bool = false;

pub const FP32_NEED_NAN_BOX: bool = false;

/// The parameter index where the trusted instance data should be placed in wasm
/// call descriptors. This is used by the Int64Lowering::LowerNode method.
pub const WASM_INSTANCE_DATA_PARAMETER_INDEX: i32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageAllocator {
    pub gp_count: i32,
    pub gp_offset: i32,
    pub gp_regs: Ptr<Register>,
    pub fp_count: i32,
    pub fp_offset: i32,
    pub fp_regs: Ptr<XMMRegister>,
    pub simd128_count: i32,
    pub simd128_offset: i32,
    pub simd128_regs: Ptr<XMMRegister>,
    pub slot_allocator: AlignedSlotAllocator,
}

impl LinkageAllocator {
    #[inline]
    pub unsafe fn new(
        gp: Ptr<Register>,
        gpc: i32,
        fp: Ptr<XMMRegister>,
        fpc: i32,
        simd128: Ptr<XMMRegister>,
        simd128c: i32,
    ) -> Self {
        Self {
            gp_count: gpc,
            gp_offset: 0,
            gp_regs: gp,
            fp_count: fpc,
            fp_offset: 0,
            fp_regs: fp,
            simd128_count: simd128c,
            simd128_offset: 0,
            simd128_regs: simd128,
            slot_allocator: AlignedSlotAllocator::new(),
        }
    }

    #[inline]
    pub unsafe fn can_allocate_gp(&self) -> bool { self.gp_offset < self.gp_count }

    #[inline]
    pub unsafe fn can_allocate_fp(&self, rep: MachineRepresentation) -> bool { self.fp_offset < self.fp_count }

    #[inline]
    pub unsafe fn can_allocate_simd128(&self, rep: MachineRepresentation) -> bool {
        self.simd128_offset < self.simd128_count
    }

    #[inline]
    pub unsafe fn next_gp_reg(&self) -> i32 {
        rt::dcheck!(self.gp_offset < self.gp_count);
        self.gp_regs
            .offset({
                let v = self.gp_offset;
                self.m().gp_offset = v.wrapping_add(1);
                v
            } as isize)
            .code() as i32
    }

    #[inline]
    pub unsafe fn next_fp_reg(&self, rep: MachineRepresentation) -> i32 {
        rt::dcheck!(self.can_allocate_fp(rep));
        self.fp_regs
            .offset({
                let v = self.fp_offset;
                self.m().fp_offset = v.wrapping_add(1);
                v
            } as isize)
            .code() as i32
    }

    #[inline]
    pub unsafe fn has_simd128_regs(&self) -> bool { self.simd128_count > 0 }

    #[inline]
    pub unsafe fn next_simd128_reg(&self) -> i32 {
        rt::dcheck!(self.simd128_offset < self.simd128_count);
        self.simd128_regs
            .offset({
                let v = self.simd128_offset;
                self.m().simd128_offset = v.wrapping_add(1);
                v
            } as isize)
            .code() as i32
    }

    /// Stackslots are counted upwards starting from 0 (or the offset set by
    /// {SetStackOffset}. If {type} needs more than one stack slot, the lowest
    /// used stack slot is returned.
    #[inline]
    pub unsafe fn next_stack_slot(&self, type_: MachineRepresentation) -> i32 {
        let num_slots = AlignedSlotAllocator::num_slots_for_width(element_size_in_bytes(type_));
        let slot = self.slot_allocator.allocate(num_slots);
        slot
    }

    #[inline]
    pub unsafe fn num_stack_slots(&self) -> i32 { self.slot_allocator.size() }

    #[inline]
    pub unsafe fn end_slot_area(&self) { self.slot_allocator.allocate_unaligned(0); }
}

/// Helper for allocating either a GP, FP or Simd128 reg, or the next stack slot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageLocationAllocator {
    pub allocator: LinkageAllocator,
    /// Since params and returns are in different stack frames, we must allocate
    /// them separately. Parameter slots don't need an offset, but return slots
    /// must be offset to just before the param slots, using this |slot_offset|.
    pub slot_offset: i32,
}

impl LinkageLocationAllocator {
    #[inline]
    pub unsafe fn new<const NUM_GP_REGS: usize, const N: i32>(
        gp: Ptr<[Register; NUM_GP_REGS]>,
        fp: Ptr<[XMMRegister; NUM_GP_REGS]>,
        simd128: array_0<XMMRegister, 1>,
        slot_offset: i32,
    ) -> Self {
        Self { allocator: LinkageAllocator::new(gp.cast(), N, fp.cast(), N, simd128.data(), 0), slot_offset }
    }

    #[inline]
    pub unsafe fn next(&self, rep: MachineRepresentation) -> LinkageLocation {
        let type_ = MachineType::TypeForRepresentation(rep, true);
        if is_simd128(rep) && self.allocator.has_simd128_regs() {
            if self.allocator.can_allocate_simd128(rep) {
                let reg_code = self.allocator.next_simd128_reg();
                return LinkageLocation::for_register(reg_code, type_);
            }
        } else if is_floating_point(rep) {
            if self.allocator.can_allocate_fp(rep) {
                let reg_code = self.allocator.next_fp_reg(rep);
                return LinkageLocation::for_register(reg_code, type_);
            }
        } else if self.allocator.can_allocate_gp() {
            let reg_code = self.allocator.next_gp_reg();
            return LinkageLocation::for_register(reg_code, type_);
        }
        // Cannot use register; use stack slot.
        let index: i32 = -1 - self.slot_offset.wrapping_add(self.allocator.next_stack_slot(rep));
        LinkageLocation::for_caller_frame_slot(index, type_)
    }

    #[inline]
    pub unsafe fn num_stack_slots(&self) -> i32 { self.allocator.num_stack_slots() }

    #[inline]
    pub unsafe fn end_slot_area(&self) { self.allocator.end_slot_area(); }
}
