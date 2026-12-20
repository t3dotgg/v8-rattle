// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-regalloc-data.h

use crate::src::base::pointer_with_payload::RegisterState;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::maglev::maglev_ir::ValueNode;

pub const kAllocatableGeneralRegisterCount: i32 = 11;

pub const kAllocatableDoubleRegisterCount: i32 = 15;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatableRegisters_Register {
    pub _empty: u8,
}

impl AllocatableRegisters_Register {
    pub const kRegisters: RegListBase<Register> =
        RegListBase::<Register> { regs_: 39887, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatableRegisters_XMMRegister {
    pub _empty: u8,
}

impl AllocatableRegisters_XMMRegister {
    pub const kRegisters: RegListBase<XMMRegister> =
        RegListBase::<XMMRegister> { regs_: 32767, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterStateFlags {
    pub is_initialized: bool,
    pub is_merge: bool,
}

impl RegisterStateFlags {
    /// TODO(v8:7700): Use the good old Flags mechanism.
    pub const kIsMergeShift: i32 = 0;

    pub const kIsInitializedShift: i32 = 1;

    #[inline]
    pub unsafe fn to_usize(self) -> usize {
        (if self.is_initialized { 1i32 << Self::kIsInitializedShift } else { 0i32 }
            | if self.is_merge { 1 << Self::kIsMergeShift } else { 0 }) as usize
    }

    #[inline]
    pub unsafe fn new(state: usize) -> Self {
        Self {
            is_initialized: (state & (1i32 << Self::kIsInitializedShift) as usize) != 0,
            is_merge: (state & (1i32 << Self::kIsMergeShift) as usize) != 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterMerge {
    pub node: *mut ValueNode,
}

impl RegisterMerge {
    #[inline]
    pub unsafe fn operands(this: *mut Self) -> *mut InstructionOperand { this.add(1) as *mut InstructionOperand }

    #[inline]
    pub unsafe fn operand(this: *mut Self, i: usize) -> *mut InstructionOperand { Self::operands(this).add(i) }
}

#[inline]
pub unsafe fn LoadMergeState(state: RegisterState, merge: *mut *mut RegisterMerge) -> bool {
    if state.base_GetPayload_const_f2b87().is_merge {
        *merge = state.base_GetPointer_const_a1739::<rt::c_void, { RegisterState::base_kPointerMask_df39d }>()
            as *mut RegisterMerge;
        return true;
    }
    *merge = std::ptr::null_mut::<RegisterMerge>();
    false
}

#[inline]
pub unsafe fn LoadMergeState_ValueNode_ptr_ptr(
    state: RegisterState,
    node: *mut *mut ValueNode,
    merge: *mut *mut RegisterMerge,
) -> bool {
    if LoadMergeState(state, merge) {
        *node = (**merge).node;
        return true;
    }
    *node =
        state.base_GetPointer_const_a1739::<rt::c_void, { RegisterState::base_kPointerMask_df39d }>() as *mut ValueNode;
    false
}
