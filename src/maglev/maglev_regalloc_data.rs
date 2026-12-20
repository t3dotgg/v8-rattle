// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-regalloc-data.h

use crate::src::base::pointer_with_payload::PointerWithPayloadVoidRegisterStateFlags;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::maglev::maglev_ir::ValueNode;

pub const ALLOCATABLE_GENERAL_REGISTER_COUNT: i32 = 11;

pub const ALLOCATABLE_DOUBLE_REGISTER_COUNT: i32 = 15;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatableRegistersRegister {
    pub _empty: u8,
}

impl AllocatableRegistersRegister {
    pub const REGISTERS: RegListBase<Register> = RegListBase::<Register> { regs: 39887, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatableRegistersXMMRegister {
    pub _empty: u8,
}

impl AllocatableRegistersXMMRegister {
    pub const REGISTERS: RegListBase<XMMRegister> =
        RegListBase::<XMMRegister> { regs: 32767, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterStateFlags {
    pub is_initialized: bool,
    pub is_merge: bool,
}

impl RegisterStateFlags {
    /// TODO(v8:7700): Use the good old Flags mechanism.
    pub const IS_MERGE_SHIFT: i32 = 0;

    pub const IS_INITIALIZED_SHIFT: i32 = 1;

    #[inline]
    pub unsafe fn to_usize(self) -> usize {
        (if self.is_initialized { 1i32 << Self::IS_INITIALIZED_SHIFT } else { 0i32 }
            | if self.is_merge { 1 << Self::IS_MERGE_SHIFT } else { 0 }) as usize
    }

    #[inline]
    pub unsafe fn new(state: usize) -> Self {
        Self {
            is_initialized: (state & (1i32 << Self::IS_INITIALIZED_SHIFT) as usize) != 0,
            is_merge: (state & (1i32 << Self::IS_MERGE_SHIFT) as usize) != 0,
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
pub unsafe fn load_merge_state(
    state: PointerWithPayloadVoidRegisterStateFlags,
    merge: *mut *mut RegisterMerge,
) -> bool {
    if state.get_payload_register_state_flags().is_merge {
        *merge = state.get_pointer::<rt::c_void, { PointerWithPayloadVoidRegisterStateFlags::POINTER_MASK }>()
            as *mut RegisterMerge;
        return true;
    }
    *merge = std::ptr::null_mut::<RegisterMerge>();
    false
}

#[inline]
pub unsafe fn load_merge_state_value_node(
    state: PointerWithPayloadVoidRegisterStateFlags,
    node: *mut *mut ValueNode,
    merge: *mut *mut RegisterMerge,
) -> bool {
    if load_merge_state(state, merge) {
        *node = (**merge).node;
        return true;
    }
    *node =
        state.get_pointer::<rt::c_void, { PointerWithPayloadVoidRegisterStateFlags::POINTER_MASK }>() as *mut ValueNode;
    false
}
