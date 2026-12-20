// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/parallel-move-inl.h, src/wasm/baseline/parallel-move.cc, src/wasm/baseline/parallel-move.h

use crate::src::base::logging::V8_Fatal;
use crate::src::wasm::baseline::liftoff_assembler::LiftoffAssembler;
use crate::src::wasm::baseline::liftoff_register::{
    LiftoffRegList, LiftoffRegList_Iterator_, LiftoffRegister, RegPairHalf, kAfterMaxLiftoffRegCode, kHighWord,
    kLowWord, kNeedI64RegPair, kNeedS128RegPair,
};
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::value_type::{ValueKind, is_reference, kF64, kI32, kS128};

impl ParallelMove {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn ctor(this: *mut Self, wasm_asm: *mut LiftoffAssembler) {
        (*this).src_reg_use_count_ = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        (*this).move_dst_regs_ = LiftoffRegList::new();
        (*this).load_dst_regs_ = LiftoffRegList::new();
        (*this).asm_ = wasm_asm;
        (*this).last_spill_offset_ = LiftoffAssembler::TopSpillOffset((*this).asm_);
    }

    pub unsafe fn TransferToStack(this: *mut Self, dst_offset: i32, src: *const LiftoffVarState) {
        match (*src).loc() {
            LiftoffVarState::kStack => {
                // Same offsets can happen even if we move values down in the value stack,
                // because of alignment.
                if (*src).offset() == dst_offset {
                    return;
                }
                LiftoffAssembler::MoveStackValue(
                    (*this).asm_,
                    dst_offset as u32,
                    (*src).offset() as u32,
                    (*src).kind(),
                );
            }
            LiftoffVarState::kRegister => {
                LiftoffAssembler::Spill_i32_LiftoffRegister_ValueKind(
                    (*this).asm_,
                    dst_offset,
                    (*src).reg(),
                    (*src).kind(),
                );
            }
            LiftoffVarState::kIntConst => {
                LiftoffAssembler::Spill_i32_WasmValue((*this).asm_, dst_offset, LiftoffVarState::constant(src));
            }
            _ => {}
        }
    }

    #[inline(never)]
    pub unsafe fn ExecuteMoves(this: *mut Self) {
        // Execute all moves whose {dst} is not being used as src in another move.
        // If any src count drops to zero, also (transitively) execute the
        // corresponding move to that register.
        let mut begin_1 = (*this).move_dst_regs_.begin();
        let end_1 = (*this).move_dst_regs_.end();
        while !begin_1.op_eq(end_1) {
            'next: {
                let dst = LiftoffRegList_Iterator_::op_deref(&raw mut begin_1);
                // Check if already handled via transitivity in {ClearExecutedMove}.
                if !(*this).move_dst_regs_.has_LiftoffRegister(dst) {
                    break 'next;
                }
                if *Self::src_reg_use_count(this, dst) != 0 {
                    break 'next;
                }
                Self::ExecuteMove(this, dst);
            }
            LiftoffRegList_Iterator_::op_inc(&raw mut begin_1);
        }
        // All remaining moves are parts of a cycle. Just spill the first one, then
        // process all remaining moves in that cycle. Repeat for all cycles.
        while !(*this).move_dst_regs_.is_empty() {
            // TODO(clemensb): Use an unused register if available.
            let dst = (*this).move_dst_regs_.GetFirstRegSet();
            let move_ = Self::register_move(this, dst);
            (*this).last_spill_offset_ =
                (*this).last_spill_offset_.wrapping_add(LiftoffAssembler::SlotSizeForType((*move_).kind));
            let spill_reg = (*move_).src;
            LiftoffAssembler::Spill_i32_LiftoffRegister_ValueKind(
                (*this).asm_,
                (*this).last_spill_offset_,
                spill_reg,
                (*move_).kind,
            );
            // Remember to reload into the destination register later.
            Self::LoadStackSlot(this, dst, (*this).last_spill_offset_, (*move_).kind);
            Self::ClearExecutedMove(this, dst);
        }
    }

    #[inline(never)]
    pub unsafe fn ExecuteLoads(this: *mut Self) {
        let mut begin_1 = (*this).load_dst_regs_.begin();
        let end_1 = (*this).load_dst_regs_.end();
        while !begin_1.op_eq(end_1) {
            let dst = LiftoffRegList_Iterator_::op_deref(&raw mut begin_1);
            let load = Self::register_load(this, dst);
            match (*load).load_kind {
                ParallelMove_RegisterLoad::kNop => {}
                ParallelMove_RegisterLoad::kConstant => {
                    LiftoffAssembler::LoadConstant(
                        (*this).asm_,
                        dst,
                        LiftoffVarState::constant(&LiftoffVarState::new_i32((*load).kind, (*load).value, 0)),
                    );
                }
                ParallelMove_RegisterLoad::kStack => {
                    if kNeedS128RegPair && (*load).kind == kS128 {
                        LiftoffAssembler::Fill(
                            (*this).asm_,
                            LiftoffRegister::ForFpPair(dst.fp()),
                            (*load).value,
                            (*load).kind,
                        );
                    } else {
                        LiftoffAssembler::Fill((*this).asm_, dst, (*load).value, (*load).kind);
                    }
                }
                ParallelMove_RegisterLoad::kLowHalfStack => {
                    // Half of a register pair, {dst} must be a gp register.
                    LiftoffAssembler::FillI64Half((*this).asm_, dst.gp(), (*load).value, kLowWord);
                }
                ParallelMove_RegisterLoad::kHighHalfStack => {
                    // Half of a register pair, {dst} must be a gp register.
                    LiftoffAssembler::FillI64Half((*this).asm_, dst.gp(), (*load).value, kHighWord);
                }
                _ => {}
            }
            LiftoffRegList_Iterator_::op_inc(&raw mut begin_1);
        }
        (*this).load_dst_regs_ = LiftoffRegList::new();
    }
}

/// ParallelMove is a utility class that encodes multiple moves from registers to
/// registers (`RegisterMove`), constants to registers (`RegisterLoad` with
/// `LoadKind::kConstant`), or stack slots to registers (other
/// `RegisterLoad`s).
/// It can handle cyclic moves, e.g., swaps between registers.
/// The moves are typically prepared/encoded into an instance via the high-level
/// entry point `Transfer`, which takes two Wasm value stack configurations
/// (`VarState`) as input.
/// Code is actually emitted to the underlying `LiftoffAssembler` only at the
/// end via `Execute` or implicitly in the destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelMove {
    /// uninitialized
    pub register_moves_: [i8; kAfterMaxLiftoffRegCode as usize * size_of::<ParallelMove_RegisterMove>()],
    /// uninitialized
    pub register_loads_: [i8; kAfterMaxLiftoffRegCode as usize * size_of::<ParallelMove_RegisterLoad>()],
    pub src_reg_use_count_: [i32; kAfterMaxLiftoffRegCode as usize],
    pub move_dst_regs_: LiftoffRegList,
    pub load_dst_regs_: LiftoffRegList,
    pub asm_: *mut LiftoffAssembler,
    /// Cache the last spill offset in case we need to spill for resolving move
    /// cycles.
    pub last_spill_offset_: i32,
}

impl rt::Destroy for ParallelMove {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParallelMove) { ParallelMove::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelMove_RegisterMove {
    pub src: LiftoffRegister,
    pub kind: ValueKind,
}

impl ParallelMove_RegisterMove {
    #[inline]
    pub unsafe fn new(src: LiftoffRegister, kind: ValueKind) -> Self { Self { src, kind } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelMove_RegisterLoad {
    pub load_kind: ParallelMove_RegisterLoad_LoadKind,
    pub kind: ValueKind,
    /// `value` stores the i32 constant value (sign-extended if `kind == kI64`),
    /// or stack offset, depending on `load_kind`.
    pub value: i32,
}

pub type ParallelMove_RegisterLoad_LoadKind = u8;
impl ParallelMove_RegisterLoad {
    /// no-op, used for high fp of a fp pair.
    pub const kNop: ParallelMove_RegisterLoad_LoadKind = 0;
    /// load a constant value into a register.
    pub const kConstant: ParallelMove_RegisterLoad_LoadKind = 1;
    /// fill a register from a stack slot.
    pub const kStack: ParallelMove_RegisterLoad_LoadKind = 2;
    /// fill a register from the low half of a stack slot.
    pub const kLowHalfStack: ParallelMove_RegisterLoad_LoadKind = 3;
    /// fill a register from the high half of a stack slot.
    pub const kHighHalfStack: ParallelMove_RegisterLoad_LoadKind = 4;

    /// Named constructors.
    #[inline]
    pub unsafe fn Const(kind: ValueKind, constant: i32) -> Self { Self::new(Self::kConstant, kind, constant) }

    #[inline]
    pub unsafe fn Stack(offset: i32, kind: ValueKind) -> Self { Self::new(Self::kStack, kind, offset) }

    #[inline]
    pub unsafe fn HalfStack(offset: i32, half: RegPairHalf) -> Self {
        Self::new(if half == kLowWord { Self::kLowHalfStack } else { Self::kHighHalfStack }, kI32, offset)
    }

    #[inline]
    pub unsafe fn Nop() -> Self {
        // ValueKind does not matter.
        Self::new(Self::kNop, kI32, 0)
    }

    #[inline]
    pub unsafe fn new(load_kind: ParallelMove_RegisterLoad_LoadKind, kind: ValueKind, value: i32) -> Self {
        Self { load_kind, kind, value }
    }
}

impl ParallelMove {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { Self::Execute(this); }

    #[inline(always)]
    pub unsafe fn Execute(this: *mut Self) {
        // First, execute register moves. Then load constants and stack values into
        // registers.
        if !(*this).move_dst_regs_.is_empty() {
            Self::ExecuteMoves(this);
        }
        if !(*this).load_dst_regs_.is_empty() {
            Self::ExecuteLoads(this);
        }
        // Tell the compiler that the ParallelMove is empty after this, so it
        // can eliminate a second {Execute} in the destructor.
        let all_done = (*this).move_dst_regs_.is_empty() && (*this).load_dst_regs_.is_empty();
    }

    #[inline(always)]
    pub unsafe fn Transfer(this: *mut Self, dst: LiftoffVarState, src: *const LiftoffVarState) {
        if dst.is_stack() {
            if !((*src).is_stack() && (*src).offset() == dst.offset()) {
                Self::TransferToStack(this, dst.offset(), src);
            }
        } else if dst.is_reg() {
            Self::LoadIntoRegister(this, dst.reg(), *src);
        }
    }

    #[inline(always)]
    pub unsafe fn LoadIntoRegister(this: *mut Self, dst: LiftoffRegister, src: LiftoffVarState) {
        if src.is_reg() {
            if !dst.op_eq(src.reg()) {
                Self::MoveRegister(this, dst, src.reg(), src.kind());
            }
        } else if src.is_stack() {
            Self::LoadStackSlot(this, dst, src.offset(), src.kind());
        } else {
            Self::LoadConstant(this, dst, src.kind(), src.i32_const());
        }
    }

    #[inline]
    pub unsafe fn LoadI64HalfIntoRegister(
        this: *mut Self,
        dst: LiftoffRegister,
        src: *const LiftoffVarState,
        half: RegPairHalf,
    ) {
        // Use CHECK such that the remaining code is statically dead if
        // {kNeedI64RegPair} is false.
        rt::check!(kNeedI64RegPair, V8_Fatal, c"kNeedI64RegPair");
        match (*src).loc() {
            LiftoffVarState::kStack => {
                Self::LoadI64HalfStackSlot(this, dst, (*src).offset(), half);
            }
            LiftoffVarState::kRegister => {
                let src_half: LiftoffRegister = if half == kLowWord { (*src).reg().low() } else { (*src).reg().high() };
                if !dst.op_eq(src_half) {
                    Self::MoveRegister(this, dst, src_half, kI32);
                }
            }
            LiftoffVarState::kIntConst => {
                let mut value = (*src).i32_const();
                // The high word is the sign extension of the low word.
                if half == kHighWord {
                    value = value >> 31;
                }
                Self::LoadConstant(this, dst, kI32, value);
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn MoveRegister(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, kind: ValueKind) {
        if src.is_gp_pair() {
            if !dst.low().op_eq(src.low()) {
                Self::MoveRegister(this, dst.low(), src.low(), kI32);
            }
            if !dst.high().op_eq(src.high()) {
                Self::MoveRegister(this, dst.high(), src.high(), kI32);
            }
            return;
        }
        if src.is_fp_pair() {
            if !dst.low().op_eq(src.low()) {
                Self::MoveRegister(this, dst.low(), src.low(), kF64);
                Self::MoveRegister(this, dst.high(), src.high(), kF64);
            }
            return;
        }
        if (*this).move_dst_regs_.has_LiftoffRegister(dst) {
            // Check for compatible value kinds.
            // - references can occur with mixed kRef / kRefNull kinds.
            // - FP registers can only occur with f32 / f64 / s128 kinds (mixed kinds
            //   only if they hold the initial zero value).
            // - others must match exactly.
            if !is_reference(kind) && !dst.is_fp() {}
            // Potentially upgrade an existing `kF32` move to a `kF64` move.
            if kind == kF64 {
                (*Self::register_move(this, dst)).kind = kF64;
            }
            return;
        }
        LiftoffRegList::set_LiftoffRegister(&raw mut (*this).move_dst_regs_, dst);
        let p_1 = Self::src_reg_use_count(this, src);
        *p_1 = (*p_1).wrapping_add(1);
        *Self::register_move(this, dst) = ParallelMove_RegisterMove::new(src, kind);
    }

    /// Note: {constant} will be sign-extended if {kind == kI64}.
    #[inline]
    pub unsafe fn LoadConstant(this: *mut Self, dst: LiftoffRegister, kind: ValueKind, constant: i32) {
        LiftoffRegList::set_LiftoffRegister(&raw mut (*this).load_dst_regs_, dst);
        if dst.is_gp_pair() {
            *Self::register_load(this, dst.low()) = ParallelMove_RegisterLoad::Const(kI32, constant);
            // The high word is either 0 or 0xffffffff.
            *Self::register_load(this, dst.high()) = ParallelMove_RegisterLoad::Const(kI32, constant >> 31);
        } else {
            *Self::register_load(this, dst) = ParallelMove_RegisterLoad::Const(kind, constant);
        }
    }

    #[inline]
    pub unsafe fn LoadStackSlot(this: *mut Self, dst: LiftoffRegister, stack_offset: i32, kind: ValueKind) {
        if (*this).load_dst_regs_.has_LiftoffRegister(dst) {
            // It can happen that we spilled the same register to different stack
            // slots, and then we reload them later into the same dst register.
            // In that case, it is enough to load one of the stack slots.
            return;
        }
        LiftoffRegList::set_LiftoffRegister(&raw mut (*this).load_dst_regs_, dst);
        // Make sure that we only spill to positions after this stack offset to
        // avoid overwriting the content.
        if stack_offset > (*this).last_spill_offset_ {
            (*this).last_spill_offset_ = stack_offset;
        }
        if dst.is_gp_pair() {
            *Self::register_load(this, dst.low()) = ParallelMove_RegisterLoad::HalfStack(stack_offset, kLowWord);
            *Self::register_load(this, dst.high()) = ParallelMove_RegisterLoad::HalfStack(stack_offset, kHighWord);
        } else if dst.is_fp_pair() {
            // Only need register_load for low_gp since we load 128 bits at one go.
            // Both low and high need to be set in load_dst_regs_ but when iterating
            // over it, both low and high will be cleared, so we won't load twice.
            *Self::register_load(this, dst.low()) = ParallelMove_RegisterLoad::Stack(stack_offset, kind);
            *Self::register_load(this, dst.high()) = ParallelMove_RegisterLoad::Nop();
        } else {
            *Self::register_load(this, dst) = ParallelMove_RegisterLoad::Stack(stack_offset, kind);
        }
    }

    #[inline]
    pub unsafe fn LoadI64HalfStackSlot(this: *mut Self, dst: LiftoffRegister, offset: i32, half: RegPairHalf) {
        if (*this).load_dst_regs_.has_LiftoffRegister(dst) {
            // It can happen that we spilled the same register to different stack
            // slots, and then we reload them later into the same dst register.
            // In that case, it is enough to load one of the stack slots.
            return;
        }
        LiftoffRegList::set_LiftoffRegister(&raw mut (*this).load_dst_regs_, dst);
        *Self::register_load(this, dst) = ParallelMove_RegisterLoad::HalfStack(offset, half);
    }

    #[inline]
    pub unsafe fn register_move(this: *mut Self, reg: LiftoffRegister) -> *mut ParallelMove_RegisterMove {
        (&raw mut (*this).register_moves_ as *mut ParallelMove_RegisterMove).offset(reg.liftoff_code() as isize)
    }

    #[inline]
    pub unsafe fn register_load(this: *mut Self, reg: LiftoffRegister) -> *mut ParallelMove_RegisterLoad {
        (&raw mut (*this).register_loads_ as *mut ParallelMove_RegisterLoad).offset(reg.liftoff_code() as isize)
    }

    #[inline]
    pub unsafe fn src_reg_use_count(this: *mut Self, reg: LiftoffRegister) -> *mut i32 {
        (&raw mut (*this).src_reg_use_count_ as *mut i32).offset(reg.liftoff_code() as isize)
    }

    #[inline]
    pub unsafe fn ExecuteMove(this: *mut Self, dst: LiftoffRegister) {
        let move_ = Self::register_move(this, dst);
        LiftoffAssembler::Move((*this).asm_, dst, (*move_).src, (*move_).kind);
        Self::ClearExecutedMove(this, dst);
    }

    #[inline]
    pub unsafe fn ClearExecutedMove(this: *mut Self, dst: LiftoffRegister) {
        LiftoffRegList::clear_LiftoffRegister(&raw mut (*this).move_dst_regs_, dst);
        let move_ = Self::register_move(this, dst);
        let p_1 = Self::src_reg_use_count(this, (*move_).src);
        *p_1 = (*p_1).wrapping_sub(1);
        if *p_1 != 0 {
            return;
        }
        // src count dropped to zero. If this is a destination register, execute
        // that move now.
        if !(*this).move_dst_regs_.has_LiftoffRegister((*move_).src) {
            return;
        }
        Self::ExecuteMove(this, (*move_).src);
    }
}
