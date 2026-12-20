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
    pub gp_regs: *const Register,
    pub fp_count: i32,
    pub fp_offset: i32,
    pub fp_regs: *const XMMRegister,
    pub simd128_count: i32,
    pub simd128_offset: i32,
    pub simd128_regs: *const XMMRegister,
    pub slot_allocator: AlignedSlotAllocator,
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
    pub unsafe fn can_allocate_gp(this: *const Self) -> bool { (*this).gp_offset < (*this).gp_count }

    #[inline]
    pub unsafe fn can_allocate_fp(this: *const Self, rep: MachineRepresentation) -> bool {
        (*this).fp_offset < (*this).fp_count
    }

    #[inline]
    pub unsafe fn can_allocate_simd128(this: *const Self, rep: MachineRepresentation) -> bool {
        (*this).simd128_offset < (*this).simd128_count
    }

    #[inline]
    pub unsafe fn next_gp_reg(this: *mut Self) -> i32 {
        rt::dcheck!((*this).gp_offset < (*this).gp_count);
        (*(*this).gp_regs.offset({
            let v = (*this).gp_offset;
            (*this).gp_offset = v.wrapping_add(1);
            v
        } as isize))
        .base
        .code() as i32
    }

    #[inline]
    pub unsafe fn next_fp_reg(this: *mut Self, rep: MachineRepresentation) -> i32 {
        rt::dcheck!(Self::can_allocate_fp(this, rep));
        (*(*this).fp_regs.offset({
            let v = (*this).fp_offset;
            (*this).fp_offset = v.wrapping_add(1);
            v
        } as isize))
        .base
        .code() as i32
    }

    #[inline]
    pub unsafe fn has_simd128_regs(this: *const Self) -> bool { (*this).simd128_count > 0 }

    #[inline]
    pub unsafe fn next_simd128_reg(this: *mut Self) -> i32 {
        rt::dcheck!((*this).simd128_offset < (*this).simd128_count);
        (*(*this).simd128_regs.offset({
            let v = (*this).simd128_offset;
            (*this).simd128_offset = v.wrapping_add(1);
            v
        } as isize))
        .base
        .code() as i32
    }

    /// Stackslots are counted upwards starting from 0 (or the offset set by
    /// {SetStackOffset}. If {type} needs more than one stack slot, the lowest
    /// used stack slot is returned.
    #[inline]
    pub unsafe fn next_stack_slot(this: *mut Self, type_: MachineRepresentation) -> i32 {
        let num_slots = AlignedSlotAllocator::num_slots_for_width(element_size_in_bytes(type_));
        let slot = AlignedSlotAllocator::allocate(&raw mut (*this).slot_allocator, num_slots);
        slot
    }

    #[inline]
    pub unsafe fn num_stack_slots(this: *const Self) -> i32 { (*this).slot_allocator.size() }

    #[inline]
    pub unsafe fn end_slot_area(this: *mut Self) {
        AlignedSlotAllocator::allocate_unaligned(&raw mut (*this).slot_allocator, 0);
    }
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
        gp: *const [Register; NUM_GP_REGS],
        fp: *const [XMMRegister; NUM_GP_REGS],
        simd128: array_0<XMMRegister, 1>,
        slot_offset: i32,
    ) -> Self {
        Self {
            allocator: LinkageAllocator::new(gp as *const Register, N, fp as *const XMMRegister, N, simd128.data(), 0),
            slot_offset,
        }
    }

    #[inline]
    pub unsafe fn next(this: *mut Self, rep: MachineRepresentation) -> LinkageLocation {
        let type_ = MachineType::TypeForRepresentation(rep, true);
        if is_simd128(rep) && LinkageAllocator::has_simd128_regs(&raw const (*this).allocator) {
            if LinkageAllocator::can_allocate_simd128(&raw const (*this).allocator, rep) {
                let reg_code = LinkageAllocator::next_simd128_reg(&raw mut (*this).allocator);
                return LinkageLocation::for_register(reg_code, type_);
            }
        } else if is_floating_point(rep) {
            if LinkageAllocator::can_allocate_fp(&raw const (*this).allocator, rep) {
                let reg_code = LinkageAllocator::next_fp_reg(&raw mut (*this).allocator, rep);
                return LinkageLocation::for_register(reg_code, type_);
            }
        } else if LinkageAllocator::can_allocate_gp(&raw const (*this).allocator) {
            let reg_code = LinkageAllocator::next_gp_reg(&raw mut (*this).allocator);
            return LinkageLocation::for_register(reg_code, type_);
        }
        // Cannot use register; use stack slot.
        let index: i32 =
            -1 - (*this).slot_offset.wrapping_add(LinkageAllocator::next_stack_slot(&raw mut (*this).allocator, rep));
        LinkageLocation::for_caller_frame_slot(index, type_)
    }

    #[inline]
    pub unsafe fn num_stack_slots(this: *const Self) -> i32 {
        LinkageAllocator::num_stack_slots(&raw const (*this).allocator)
    }

    #[inline]
    pub unsafe fn end_slot_area(this: *mut Self) { LinkageAllocator::end_slot_area(&raw mut (*this).allocator); }
}
