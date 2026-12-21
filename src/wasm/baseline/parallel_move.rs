// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/parallel-move-inl.h, src/wasm/baseline/parallel-move.cc, src/wasm/baseline/parallel-move.h

use crate::src::base::logging::v8_fatal;
use crate::src::wasm::baseline::liftoff_assembler::LiftoffAssembler;
use crate::src::wasm::baseline::liftoff_register::{
    AFTER_MAX_LIFTOFF_REG_CODE, LiftoffRegList, LiftoffRegister, NEED_I64_REG_PAIR, NEED_S128_REG_PAIR, RegPairHalf,
};
use crate::src::wasm::baseline::liftoff_varstate::{LiftoffVarState, LiftoffVarStateLocation};
use crate::src::wasm::value_type::{ValueKind, is_reference};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::wasm::baseline::liftoff_register::reg_class_for};

/// ParallelMove is a utility class that encodes multiple moves from registers to
/// registers (`RegisterMove`), constants to registers (`RegisterLoad` with
/// `LoadKind::Constant`), or stack slots to registers (other
/// `RegisterLoad`s).
/// It can handle cyclic moves, e.g., swaps between registers.
/// The moves are typically prepared/encoded into an instance via the high-level
/// entry point `Transfer`, which takes two Wasm value stack configurations
/// (`VarState`) as input.
/// Code is actually emitted to the underlying `LiftoffAssembler` only at the
/// end via `execute` or implicitly in the destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelMove {
    /// uninitialized
    pub register_moves: [rt::Room<RegisterMove>; AFTER_MAX_LIFTOFF_REG_CODE as usize],
    /// uninitialized
    pub register_loads: [rt::Room<RegisterLoad>; AFTER_MAX_LIFTOFF_REG_CODE as usize],
    pub src_reg_use_count: [i32; AFTER_MAX_LIFTOFF_REG_CODE as usize],
    pub move_dst_regs: LiftoffRegList,
    pub load_dst_regs: LiftoffRegList,
    pub asm: Ptr<LiftoffAssembler>,
    /// Cache the last spill offset in case we need to spill for resolving move
    /// cycles.
    pub last_spill_offset: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterMove {
    pub src: LiftoffRegister,
    pub kind: ValueKind,
}

impl RegisterMove {
    #[inline]
    pub unsafe fn new(src: LiftoffRegister, kind: ValueKind) -> Self { Self { src, kind } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterLoad {
    pub load_kind: LoadKind,
    pub kind: ValueKind,
    /// `value` stores the i32 constant value (sign-extended if `kind == I64`),
    /// or stack offset, depending on `load_kind`.
    pub value: i32,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LoadKind {
    /// no-op, used for high fp of a fp pair.
    Nop,
    /// load a constant value into a register.
    Constant,
    /// fill a register from a stack slot.
    Stack,
    /// fill a register from the low half of a stack slot.
    LowHalfStack,
    /// fill a register from the high half of a stack slot.
    HighHalfStack,
}

impl RegisterLoad {
    /// Named constructors.
    #[inline]
    pub unsafe fn const_(kind: ValueKind, constant: i32) -> Self { Self::new(LoadKind::Constant, kind, constant) }

    #[inline]
    pub unsafe fn stack(offset: i32, kind: ValueKind) -> Self { Self::new(LoadKind::Stack, kind, offset) }

    #[inline]
    pub unsafe fn half_stack(offset: i32, half: RegPairHalf) -> Self {
        Self::new(
            if matches!(half, RegPairHalf::LowWord) { LoadKind::LowHalfStack } else { LoadKind::HighHalfStack },
            ValueKind::I32,
            offset,
        )
    }

    #[inline]
    pub unsafe fn nop() -> Self {
        // ValueKind does not matter.
        Self::new(LoadKind::Nop, ValueKind::I32, 0)
    }

    #[inline]
    pub unsafe fn new(load_kind: LoadKind, kind: ValueKind, value: i32) -> Self { Self { load_kind, kind, value } }
}

impl ParallelMove {
    #[inline(always)]
    pub unsafe fn destroy(&self) { self.execute(); }

    #[inline(always)]
    pub unsafe fn execute(&self) {
        // First, execute register moves. Then load constants and stack values into
        // registers.
        if !self.move_dst_regs.is_empty() {
            self.execute_moves();
        }
        rt::dcheck!(self.move_dst_regs.is_empty());
        if !self.load_dst_regs.is_empty() {
            self.execute_loads();
        }
        rt::dcheck!(self.load_dst_regs.is_empty());
        // Tell the compiler that the ParallelMove is empty after this, so it
        // can eliminate a second {Execute} in the destructor.
        let all_done = self.move_dst_regs.is_empty() && self.load_dst_regs.is_empty();
    }

    #[inline(always)]
    pub unsafe fn transfer(&self, dst: LiftoffVarState, src: Ptr<LiftoffVarState>) {
        // DCHECK(CompatibleStackSlotTypes(dst.kind(), src.kind()));
        if dst.is_stack() {
            if !(src.is_stack() && (*src).offset() == dst.offset()) {
                self.transfer_to_stack(dst.offset(), src);
            }
        } else if dst.is_reg() {
            self.load_into_register(dst.reg(), *src);
            // DCHECK(dst.is_const());
            // DCHECK_EQ(dst.i32_const(), src.i32_const());
        }
    }

    #[inline(always)]
    pub unsafe fn load_into_register(&self, dst: LiftoffRegister, src: LiftoffVarState) {
        if src.is_reg() {
            // DCHECK_EQ(dst.reg_class(), src.reg_class());
            if !dst.eq(src.reg()) {
                self.move_register(dst, src.reg(), src.kind());
            }
        } else if src.is_stack() {
            self.load_stack_slot(dst, src.offset(), src.kind());
        } else {
            rt::dcheck!(src.is_const());
            self.load_constant(dst, src.kind(), src.i32_const());
        }
    }

    #[inline]
    pub unsafe fn load_i64_half_into_register(
        &self,
        dst: LiftoffRegister,
        src: Ptr<LiftoffVarState>,
        half: RegPairHalf,
    ) {
        // Use CHECK such that the remaining code is statically dead if
        // {NEED_I64_REG_PAIR} is false.
        rt::check!(NEED_I64_REG_PAIR, v8_fatal, c"kNeedI64RegPair");
        rt::dcheck!(matches!(src.kind(), ValueKind::I64));
        match src.loc() {
            LiftoffVarStateLocation::Stack => {
                self.load_i64_half_stack_slot(dst, (*src).offset(), half);
            }
            LiftoffVarStateLocation::Register => {
                let src_half: LiftoffRegister =
                    if matches!(half, RegPairHalf::LowWord) { src.reg().low() } else { src.reg().high() };
                if !dst.eq(src_half) {
                    self.move_register(dst, src_half, ValueKind::I32);
                }
            }
            LiftoffVarStateLocation::IntConst => {
                let mut value = src.i32_const();
                // The high word is the sign extension of the low word.
                if matches!(half, RegPairHalf::HighWord) {
                    value = value >> 31;
                }
                self.load_constant(dst, ValueKind::I32, value);
            }
        }
    }

    #[inline]
    pub unsafe fn move_register(&self, dst: LiftoffRegister, src: LiftoffRegister, kind: ValueKind) {
        rt::dcheck!(!dst.eq(src));
        rt::dcheck!(dst.reg_class() == src.reg_class());
        rt::dcheck!(reg_class_for(kind) == src.reg_class());
        if src.is_gp_pair() {
            rt::dcheck!(matches!(kind, ValueKind::I64));
            if !dst.low().eq(src.low()) {
                self.move_register(dst.low(), src.low(), ValueKind::I32);
            }
            if !dst.high().eq(src.high()) {
                self.move_register(dst.high(), src.high(), ValueKind::I32);
            }
            return;
        }
        if src.is_fp_pair() {
            rt::dcheck!(matches!(kind, ValueKind::S128));
            if !dst.low().eq(src.low()) {
                self.move_register(dst.low(), src.low(), ValueKind::F64);
                self.move_register(dst.high(), src.high(), ValueKind::F64);
            }
            return;
        }
        if self.move_dst_regs.has(dst) {
            rt::dcheck!(self.register_move(dst).src.eq(src));
            // Check for compatible value kinds.
            // - references can occur with mixed Ref / RefNull kinds.
            // - FP registers can only occur with f32 / f64 / s128 kinds (mixed kinds
            //   only if they hold the initial zero value).
            // - others must match exactly.
            rt::dcheck!(is_reference(self.register_move(dst).kind) == is_reference(kind));
            rt::dcheck!(!dst.is_simd128() || matches!(self.register_move(dst).kind, ValueKind::S128));
            rt::dcheck!(
                dst.is_fp()
                    == (matches!(self.register_move(dst).kind, ValueKind::F32)
                        || matches!(self.register_move(dst).kind, ValueKind::F64)
                        || (!dst.is_simd128() && matches!(self.register_move(dst).kind, ValueKind::S128)))
            );
            // DCHECK_EQ(register_move(dst)->kind, kind);
            if !is_reference(kind) && !dst.is_fp() {}
            // Potentially upgrade an existing `F32` move to a `F64` move.
            if matches!(kind, ValueKind::F64) {
                self.register_move(dst).m().kind = ValueKind::F64;
            }
            return;
        }
        self.move_dst_regs.set_liftoff_register(dst);
        let p = self.src_reg_use_count(src);
        *p.m() = (*p).wrapping_add(1);
        *self.register_move(dst).m() = RegisterMove::new(src, kind);
    }

    /// Note: {constant} will be sign-extended if {kind == I64}.
    #[inline]
    pub unsafe fn load_constant(&self, dst: LiftoffRegister, kind: ValueKind, constant: i32) {
        rt::dcheck!(!self.load_dst_regs.has(dst));
        self.load_dst_regs.set_liftoff_register(dst);
        if dst.is_gp_pair() {
            rt::dcheck!(matches!(kind, ValueKind::I64));
            *self.register_load(dst.low()).m() = RegisterLoad::const_(ValueKind::I32, constant);
            // The high word is either 0 or 0xffffffff.
            *self.register_load(dst.high()).m() = RegisterLoad::const_(ValueKind::I32, constant >> 31);
        } else {
            *self.register_load(dst).m() = RegisterLoad::const_(kind, constant);
        }
    }

    #[inline]
    pub unsafe fn load_stack_slot(&self, dst: LiftoffRegister, stack_offset: i32, kind: ValueKind) {
        if self.load_dst_regs.has(dst) {
            // It can happen that we spilled the same register to different stack
            // slots, and then we reload them later into the same dst register.
            // In that case, it is enough to load one of the stack slots.
            return;
        }
        self.load_dst_regs.set_liftoff_register(dst);
        // Make sure that we only spill to positions after this stack offset to
        // avoid overwriting the content.
        if stack_offset > self.last_spill_offset {
            self.m().last_spill_offset = stack_offset;
        }
        if dst.is_gp_pair() {
            rt::dcheck!(matches!(kind, ValueKind::I64));
            *self.register_load(dst.low()).m() = RegisterLoad::half_stack(stack_offset, RegPairHalf::LowWord);
            *self.register_load(dst.high()).m() = RegisterLoad::half_stack(stack_offset, RegPairHalf::HighWord);
        } else if dst.is_fp_pair() {
            rt::dcheck!(matches!(kind, ValueKind::S128));
            // Only need register_load for low_gp since we load 128 bits at one go.
            // Both low and high need to be set in load_dst_regs but when iterating
            // over it, both low and high will be cleared, so we won't load twice.
            *self.register_load(dst.low()).m() = RegisterLoad::stack(stack_offset, kind);
            *self.register_load(dst.high()).m() = RegisterLoad::nop();
        } else {
            *self.register_load(dst).m() = RegisterLoad::stack(stack_offset, kind);
        }
    }

    #[inline]
    pub unsafe fn load_i64_half_stack_slot(&self, dst: LiftoffRegister, offset: i32, half: RegPairHalf) {
        if self.load_dst_regs.has(dst) {
            // It can happen that we spilled the same register to different stack
            // slots, and then we reload them later into the same dst register.
            // In that case, it is enough to load one of the stack slots.
            return;
        }
        self.load_dst_regs.set_liftoff_register(dst);
        *self.register_load(dst).m() = RegisterLoad::half_stack(offset, half);
    }

    #[inline]
    pub unsafe fn register_move(&self, reg: LiftoffRegister) -> Ptr<RegisterMove> {
        self.register_moves.p().cast::<RegisterMove>().offset(reg.liftoff_code() as isize)
    }

    #[inline]
    pub unsafe fn register_load(&self, reg: LiftoffRegister) -> Ptr<RegisterLoad> {
        self.register_loads.p().cast::<RegisterLoad>().offset(reg.liftoff_code() as isize)
    }

    #[inline]
    pub unsafe fn src_reg_use_count(&self, reg: LiftoffRegister) -> Ptr<i32> {
        self.src_reg_use_count.p().cast::<i32>().offset(reg.liftoff_code() as isize)
    }

    #[inline]
    pub unsafe fn execute_move(&self, dst: LiftoffRegister) {
        let move_ = self.register_move(dst);
        rt::dcheck!(0 == *self.src_reg_use_count(dst));
        self.asm.move_liftoff_register(dst, move_.src, move_.kind);
        self.clear_executed_move(dst);
    }

    #[inline]
    pub unsafe fn clear_executed_move(&self, dst: LiftoffRegister) {
        rt::dcheck!(self.move_dst_regs.has(dst));
        self.move_dst_regs.clear(dst);
        let move_ = self.register_move(dst);
        rt::dcheck!(0 < *self.src_reg_use_count(move_.src));
        let p = self.src_reg_use_count(move_.src);
        *p.m() = (*p).wrapping_sub(1);
        if *p != 0 {
            return;
        }
        // src count dropped to zero. If this is a destination register, execute
        // that move now.
        if !self.move_dst_regs.has(move_.src) {
            return;
        }
        self.execute_move(move_.src);
    }
}

impl rt::Destroy for ParallelMove {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParallelMove) { ParallelMove::destroy(&*this) }
}

impl ParallelMove {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn construct(&self, wasm_asm: Ptr<LiftoffAssembler>) {
        self.m().src_reg_use_count = [0; AFTER_MAX_LIFTOFF_REG_CODE as usize];
        self.m().move_dst_regs = LiftoffRegList::new();
        self.m().load_dst_regs = LiftoffRegList::new();
        self.m().asm = wasm_asm;
        self.m().last_spill_offset = self.asm.top_spill_offset();
    }

    pub unsafe fn transfer_to_stack(&self, dst_offset: i32, src: Ptr<LiftoffVarState>) {
        match src.loc() {
            LiftoffVarStateLocation::Stack => {
                // Same offsets can happen even if we move values down in the value stack,
                // because of alignment.
                if (*src).offset() == dst_offset {
                    return;
                }
                self.asm.move_stack_value(dst_offset as u32, (*src).offset() as u32, src.kind());
            }
            LiftoffVarStateLocation::Register => {
                self.asm.spill_i32_liftoff_register(dst_offset, src.reg(), src.kind());
            }
            LiftoffVarStateLocation::IntConst => {
                self.asm.spill_i32(dst_offset, src.constant());
            }
        }
    }

    #[inline(never)]
    pub unsafe fn execute_moves(&self) {
        // Execute all moves whose {dst} is not being used as src in another move.
        // If any src count drops to zero, also (transitively) execute the
        // corresponding move to that register.
        let begin = self.move_dst_regs.begin();
        let end = self.move_dst_regs.end();
        while !begin.eq(end) {
            'next: {
                let dst = begin.deref();
                // Check if already handled via transitivity in {clear_executed_move}.
                if !self.move_dst_regs.has(dst) {
                    break 'next;
                }
                if *self.src_reg_use_count(dst) != 0 {
                    break 'next;
                }
                self.execute_move(dst);
            }
            begin.inc();
        }
        // All remaining moves are parts of a cycle. Just spill the first one, then
        // process all remaining moves in that cycle. Repeat for all cycles.
        while !self.move_dst_regs.is_empty() {
            // TODO(clemensb): Use an unused register if available.
            let dst = self.move_dst_regs.get_first_reg_set();
            let move_ = self.register_move(dst);
            self.m().last_spill_offset =
                self.last_spill_offset.wrapping_add(LiftoffAssembler::slot_size_for_type(move_.kind));
            let spill_reg = move_.src;
            self.asm.spill_i32_liftoff_register(self.last_spill_offset, spill_reg, move_.kind);
            // Remember to reload into the destination register later.
            self.load_stack_slot(dst, self.last_spill_offset, move_.kind);
            self.clear_executed_move(dst);
        }
    }

    #[inline(never)]
    pub unsafe fn execute_loads(&self) {
        let begin = self.load_dst_regs.begin();
        let end = self.load_dst_regs.end();
        while !begin.eq(end) {
            let dst = begin.deref();
            let load = self.register_load(dst);
            match load.load_kind {
                LoadKind::Nop => {}
                LoadKind::Constant => {
                    self.asm.load_constant(dst, LiftoffVarState::with_offset(load.kind, load.value, 0).constant());
                }
                LoadKind::Stack => {
                    if NEED_S128_REG_PAIR && matches!(load.kind, ValueKind::S128) {
                        self.asm.fill(LiftoffRegister::for_fp_pair(dst.fp()), load.value, load.kind);
                    } else {
                        self.asm.fill(dst, load.value, load.kind);
                    }
                }
                LoadKind::LowHalfStack => {
                    // Half of a register pair, {dst} must be a gp register.
                    self.asm.fill_i64_half(dst.gp(), load.value, RegPairHalf::LowWord);
                }
                LoadKind::HighHalfStack => {
                    // Half of a register pair, {dst} must be a gp register.
                    self.asm.fill_i64_half(dst.gp(), load.value, RegPairHalf::HighWord);
                }
            }
            begin.inc();
        }
        self.m().load_dst_regs = LiftoffRegList::new();
    }
}
