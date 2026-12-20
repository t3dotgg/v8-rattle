// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/jump-table-assembler.cc, src/wasm/jump-table-assembler.h

use crate::src::base::logging::check;
use crate::src::base::numerics::safe_conversions::checked_cast_i32_isize;
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::code_memory_access::{
    JitAllocationType, ThreadIsolation, WritableJitAllocation, WritableJumpTablePair,
};
use crate::src::common::globals::{RELAXED_STORE, RelaxedStoreTag, SYSTEM_POINTER_SIZE};
use crate::src::copies::base::macros::round_up;
use crate::src::utils::utils::is_int32;
#[cfg(feature = "dchecks")]
use crate::{include::v8_internal::NULL_ADDRESS, src::copies::base::macros::is_aligned_usize_i32};

/// The jump table is the central dispatch point for all (direct and indirect)
/// invocations in WebAssembly. It holds one slot per function in a module, with
/// each slot containing a dispatch to the currently published {WasmCode} that
/// corresponds to the function.
///
/// Additionally to this main jump table, there exist special jump tables for
/// other purposes:
/// - the far stub table contains one entry per wasm runtime stub (see
///   {WasmCode::RuntimeStubId}, which jumps to the corresponding embedded
///   builtin, plus (if not the full address space can be reached via the jump
///   table) one entry per wasm function.
/// - the lazy compile table contains one entry per wasm function which jumps to
///   the common {WasmCompileLazy} builtin and passes the function index that was
///   invoked.
///
/// The main jump table is split into lines of fixed size, with lines laid out
/// consecutively within the executable memory of the {NativeModule}. The slots
/// in turn are consecutive within a line, but do not cross line boundaries.
///
///   +- L1 -------------------+ +- L2 -------------------+ +- L3 ...
///   | S1 | S2 | ... | Sn | x | | S1 | S2 | ... | Sn | x | | S1  ...
///   +------------------------+ +------------------------+ +---- ...
///
/// The above illustrates jump table lines {Li} containing slots {Si} with each
/// line containing {n} slots and some padding {x} for alignment purposes.
/// Other jump tables are just consecutive.
///
/// The main jump table will be patched concurrently while other threads execute
/// it. The code at the new target might also have been emitted concurrently, so
/// we need to ensure that there is proper synchronization between code emission,
/// jump table patching and code execution.
/// On Intel platforms, this all works out of the box because there is cache
/// coherency between i-cache and d-cache.
/// On ARM, it is safe because the i-cache flush after code emission executes an
/// "ic ivau" (Instruction Cache line Invalidate by Virtual Address to Point of
/// Unification), which broadcasts to all cores. A core which sees the jump table
/// update thus also sees the new code. Since the other core does not explicitly
/// execute an "isb" (Instruction Synchronization Barrier), it might still
/// execute the old code afterwards, which is no problem, since that code remains
/// available until it is garbage collected. Garbage collection itself is a
/// synchronization barrier though.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableAssembler {
    pub jit_allocation: *mut WritableJitAllocation,
    pub buffer_start: usize,
    pub pc: usize,
}
const _: () = assert!(JumpTableAssembler::JUMP_TABLE_SLOTS_PER_LINE >= 1);

impl JumpTableAssembler {
    /// Translate an offset into the continuous jump table to a jump table index.
    #[inline]
    pub unsafe fn slot_offset_to_index(slot_offset: u32) -> u32 {
        let line_index = slot_offset / Self::JUMP_TABLE_LINE_SIZE as u32;
        let line_offset = slot_offset % Self::JUMP_TABLE_LINE_SIZE as u32;
        rt::dcheck!(0 == line_offset % Self::JUMP_TABLE_SLOT_SIZE as u32);
        line_index * Self::JUMP_TABLE_SLOTS_PER_LINE as u32 + line_offset / Self::JUMP_TABLE_SLOT_SIZE as u32
    }

    /// Translate a jump table index to an offset into the continuous jump table.
    #[inline]
    pub unsafe fn jump_slot_index_to_offset(slot_index: u32) -> u32 {
        let line_index = slot_index;
        let line_offset = slot_index % Self::JUMP_TABLE_SLOTS_PER_LINE as u32 * Self::JUMP_TABLE_SLOT_SIZE as u32;
        line_index.wrapping_mul(Self::JUMP_TABLE_LINE_SIZE as u32) + line_offset
    }

    /// Determine the size of a jump table containing the given number of slots.
    #[inline]
    pub unsafe fn size_for_number_of_slots(slot_count: u32) -> u32 {
        slot_count
            .wrapping_add(Self::JUMP_TABLE_SLOTS_PER_LINE as u32)
            .wrapping_sub(1)
            .wrapping_mul(Self::JUMP_TABLE_LINE_SIZE as u32)
    }

    /// Translate a far jump table index to an offset into the table.
    #[inline]
    pub unsafe fn far_jump_slot_index_to_offset(slot_index: u32) -> u32 {
        slot_index.wrapping_mul(Self::FAR_JUMP_TABLE_SLOT_SIZE as u32)
    }

    /// Translate a far jump table offset to the index into the table.
    #[inline]
    // DCHECK_EQ(0, offset % FAR_JUMP_TABLE_SLOT_SIZE);
    pub unsafe fn far_jump_slot_offset_to_index(offset: u32) -> u32 { offset / Self::FAR_JUMP_TABLE_SLOT_SIZE as u32 }

    /// Determine the size of a far jump table containing the given number of
    /// slots.
    #[inline]
    pub unsafe fn size_for_number_of_far_jump_slots(num_runtime_slots: i32, num_function_slots: i32) -> u32 {
        let num_entries = num_runtime_slots.wrapping_add(num_function_slots);
        num_entries.wrapping_mul(Self::FAR_JUMP_TABLE_SLOT_SIZE) as u32
    }

    /// Translate a slot index to an offset into the lazy compile table.
    #[inline]
    pub unsafe fn lazy_compile_slot_index_to_offset(slot_index: u32) -> u32 {
        slot_index.wrapping_mul(Self::LAZY_COMPILE_TABLE_SLOT_SIZE as u32)
    }

    /// Determine the size of a lazy compile table.
    #[inline]
    pub unsafe fn size_for_number_of_lazy_functions(slot_count: u32) -> u32 {
        slot_count.wrapping_mul(Self::LAZY_COMPILE_TABLE_SLOT_SIZE as u32)
    }

    #[inline]
    pub unsafe fn generate_far_jump_table(
        jit_allocation: *mut WritableJitAllocation,
        base: usize,
        stub_targets: *mut usize,
        num_runtime_slots: i32,
        num_function_slots: i32,
    ) {
        let table_size = Self::size_for_number_of_far_jump_slots(num_runtime_slots, num_function_slots);
        // Assume enough space, so the Assembler does not try to grow the buffer.
        let mut jtasm = Self::new(jit_allocation, base);
        let mut offset: i32 = 0;
        for index in 0..num_runtime_slots.wrapping_add(num_function_slots) {
            rt::dcheck!(offset as i128 == Self::far_jump_slot_index_to_offset(index as u32) as i128);
            // Functions slots initially jump to themselves. They are patched before
            // being used.
            let target: usize = if index < num_runtime_slots {
                *stub_targets.offset(index as isize)
            } else {
                base.wrapping_add(offset as usize)
            };
            Self::emit_far_jump_slot(&raw mut jtasm, target);
            offset = offset.wrapping_add(Self::FAR_JUMP_TABLE_SLOT_SIZE);
            rt::dcheck!(offset == Self::pc_offset(&raw const jtasm));
        }
        flush_instruction_cache(base, table_size as usize);
    }

    #[inline]
    pub unsafe fn patch_jump_table_slot(
        jump_table_pair: *mut WritableJumpTablePair,
        jump_table_slot: usize,
        far_jump_table_slot: usize,
        target: usize,
    ) {
        // First, try to patch the jump table slot.
        let mut jtasm = Self::new(WritableJumpTablePair::jump_table(jump_table_pair), jump_table_slot);
        if !Self::emit_jump_slot(&raw mut jtasm, target) {
            // If that fails, we need to patch the far jump table slot, and then
            // update the jump table slot to jump to this far jump table slot.
            rt::dcheck!(NULL_ADDRESS != far_jump_table_slot);
            Self::patch_far_jump_slot(
                WritableJumpTablePair::far_jump_table(jump_table_pair),
                far_jump_table_slot,
                target,
            );
            check!(
                Self::emit_jump_slot(&raw mut jtasm, far_jump_table_slot),
                c"jtasm.EmitJumpSlot(far_jump_table_slot)"
            );
        }
        // We write nops here instead of skipping to avoid partial instructions in
        // the jump table. Partial instructions can cause problems for the
        // disassembler.
        rt::dcheck!(Self::JUMP_TABLE_SLOT_SIZE == Self::pc_offset(&raw const jtasm));
        flush_instruction_cache(jump_table_slot, Self::JUMP_TABLE_SLOT_SIZE as usize);
    }

    /// Instantiate a {JumpTableAssembler} for patching.
    #[inline]
    pub unsafe fn new(jit_allocation: *mut WritableJitAllocation, slot_addr: usize) -> Self {
        Self { jit_allocation, buffer_start: slot_addr, pc: slot_addr }
    }

    pub const JUMP_TABLE_SLOT_SIZE: i32 = 8;

    pub const JUMP_TABLE_SLOT_ENTRY_MARKER_SIZE: i32 = 0;

    pub const JUMP_TABLE_LINE_SIZE: i32 = Self::JUMP_TABLE_SLOT_SIZE;

    pub const FAR_JUMP_TABLE_SLOT_SIZE: i32 = 16;

    pub const LAZY_COMPILE_TABLE_SLOT_SIZE: i32 = 10;

    pub const JUMP_TABLE_SLOTS_PER_LINE: i32 = Self::JUMP_TABLE_LINE_SIZE / Self::JUMP_TABLE_SLOT_SIZE;

    #[inline]
    pub unsafe fn pc_offset(this: *const Self) -> i32 { (*this).pc.wrapping_sub((*this).buffer_start) as i32 }

    pub unsafe fn generate_lazy_compile_table(
        base: usize,
        num_slots: u32,
        num_imported_functions: u32,
        wasm_compile_lazy_target: usize,
    ) {
        let lazy_compile_table_size = num_slots.wrapping_mul(Self::LAZY_COMPILE_TABLE_SLOT_SIZE as u32);
        rt::object!(
            WritableJitAllocation,
            jit_allocation = ThreadIsolation::lookup_jit_allocation(
                base,
                round_up(lazy_compile_table_size) as usize,
                JitAllocationType::WasmLazyCompileTable,
                false
            )
        );
        // Assume enough space, so the Assembler does not try to grow the buffer.
        let mut jtasm = Self::new(jit_allocation, base);
        for slot_index in 0..num_slots {
            rt::dcheck!(
                slot_index.wrapping_mul(Self::LAZY_COMPILE_TABLE_SLOT_SIZE as u32) as i128
                    == Self::pc_offset(&raw const jtasm) as i128
            );
            Self::emit_lazy_compile_jump_slot(
                &raw mut jtasm,
                slot_index.wrapping_add(num_imported_functions),
                wasm_compile_lazy_target,
            );
        }
        rt::dcheck!(lazy_compile_table_size as i128 == Self::pc_offset(&raw const jtasm) as i128);
        flush_instruction_cache(base, lazy_compile_table_size as usize);
    }

    /// Initializes the jump table starting at {base} with jumps to the lazy
    /// compile table starting at {lazy_compile_table_start}.
    pub unsafe fn initialize_jumps_to_lazy_compile_table(base: usize, num_slots: u32, lazy_compile_table_start: usize) {
        let jump_table_size = Self::size_for_number_of_slots(num_slots);
        rt::object!(
            WritableJitAllocation,
            jit_allocation = ThreadIsolation::lookup_jit_allocation(
                base,
                round_up(jump_table_size) as usize,
                JitAllocationType::WasmJumpTable,
                false
            )
        );
        let mut jtasm = Self::new(jit_allocation, base);
        for slot_index in 0..num_slots {
            // Make sure we write at the correct offset.
            let slot_offset = Self::jump_slot_index_to_offset(slot_index) as i32;
            Self::skip_until(&raw mut jtasm, slot_offset);
            let target =
                lazy_compile_table_start.wrapping_add(Self::lazy_compile_slot_index_to_offset(slot_index) as usize);
            // This function initializes the first jump table with jumps to the lazy
            // compile table. Both get allocated in the constructor of the
            // {NativeModule}, so they both should end up in the initial code space.
            // Jumps within one code space can always be near jumps, so the following
            // call to {emit_jump_slot} should always succeed. If the call fails, then
            // either the jump table allocation was changed incorrectly so that the lazy
            // compile table was not within near-jump distance of the jump table
            // anymore (e.g. the initial code space was too small to fit both tables),
            // or the code space was allocated larger than the maximum near-jump
            // distance.
            check!(Self::emit_jump_slot(&raw mut jtasm, target), c"jtasm.EmitJumpSlot(target)");
            // DCHECK_EQ(JUMP_TABLE_SLOT_SIZE, jtasm.pc_offset() - offset_before_emit);
        }
        flush_instruction_cache(base, jump_table_size as usize);
    }

    pub unsafe fn emit<T: Copy>(this: *mut Self, value: T) {
        WritableJitAllocation::write_unaligned_value((*this).jit_allocation, (*this).pc, value);
        (*this).pc = (*this).pc.wrapping_add(size_of::<T>());
    }

    pub unsafe fn emit_usize(this: *mut Self, value: usize, p2: RelaxedStoreTag) {
        WritableJitAllocation::write_value_usize((*this).jit_allocation, (*this).pc, value, RELAXED_STORE);
        (*this).pc = (*this).pc.wrapping_add(size_of::<usize>());
    }

    // The implementation is compact enough to implement it inline here. If it gets
    // much bigger, we might want to split it in a separate file per architecture.

    pub unsafe fn emit_lazy_compile_jump_slot(this: *mut Self, func_index: u32, lazy_compile_target: usize) {
        // Use a push, because mov to an extended register takes 6 bytes.
        let displacement = lazy_compile_target
            .wrapping_sub((*this).pc.wrapping_add(Self::LAZY_COMPILE_TABLE_SLOT_SIZE as usize))
            as isize;
        Self::emit(this, (*EMIT_LAZY_COMPILE_JUMP_SLOT_INST.p())[0]);
        Self::emit(this, func_index);
        Self::emit(this, (*EMIT_LAZY_COMPILE_JUMP_SLOT_INST.p())[5]);
        Self::emit(this, checked_cast_i32_isize(displacement));
    }
}

/// Use a push, because mov to an extended register takes 6 bytes.
pub static EMIT_LAZY_COMPILE_JUMP_SLOT_INST: rt::Const<
    [u8; JumpTableAssembler::LAZY_COMPILE_TABLE_SLOT_SIZE as usize],
> = rt::Const::new([0x68, 0, 0, 0, 0, 0xe9, 0, 0, 0, 0]);

impl JumpTableAssembler {
    /// Returns {true} if the jump fits in the jump table slot, {false} otherwise.
    pub unsafe fn emit_jump_slot(this: *mut Self, target: usize) -> bool {
        let displacement = target.wrapping_sub(
            ((*this).pc + Self::JUMP_TABLE_SLOT_ENTRY_MARKER_SIZE as usize)
                .wrapping_add(Assembler::INTRA_SEGMENT_JMP_INSTR_SIZE as usize),
        ) as isize;
        if !is_int32(displacement) {
            return false;
        }
        let mut inst: [u8; 8] =
            [0xe9, 0, 0, 0, /* near_jmp displacement */ 0, 0xcc, 0xcc, /* int3 * 3 */ 0xcc];
        let displacement32 = checked_cast_i32_isize(displacement);
        (&raw mut inst[1] as *mut i32).write_unaligned(displacement32);
        // The jump table is updated live, so the write has to be atomic.
        Self::emit_usize(this, *(&raw mut inst as *mut usize), RELAXED_STORE);
        true
    }

    /// Initially emit a far jump slot.
    pub unsafe fn emit_far_jump_slot(this: *mut Self, target: usize) {
        Self::emit(this, *(EMIT_FAR_JUMP_SLOT_INST.p() as *const usize));
        Self::emit(this, target);
    }
}

pub static EMIT_FAR_JUMP_SLOT_INST: rt::Const<[u8; JumpTableAssembler::FAR_JUMP_TABLE_SLOT_SIZE as usize]> =
    rt::Const::new([0xff, 0x25, 2, 0, 0, 0, 0x66, 0x90, 0, 0, 0, 0, 0, 0, 0, 0]);

impl JumpTableAssembler {
    /// Patch an existing far jump slot, and make sure that this updated eventually
    /// becomes available to all execution units that might execute this code.
    pub unsafe fn patch_far_jump_slot(jit_allocation: *mut WritableJitAllocation, slot: usize, target: usize) {
        // The slot needs to be pointer-size aligned so we can atomically update it.
        rt::dcheck!(is_aligned_usize_i32(slot, SYSTEM_POINTER_SIZE));
        // Offset of the target is at 8 bytes, see {emit_far_jump_slot}.
        WritableJitAllocation::write_value_usize(
            jit_allocation,
            slot.wrapping_add(SYSTEM_POINTER_SIZE as usize),
            target,
            RELAXED_STORE,
        );
        // The update is atomic because the address is properly aligned.
        // Because of cache coherence, the data update will eventually be seen by all
        // cores. It's ok if they temporarily jump to the old target.
    }

    pub unsafe fn skip_until(this: *mut Self, offset: i32) {
        rt::dcheck!(offset >= Self::pc_offset(this));
        (*this).pc = (*this).pc.wrapping_add(offset.wrapping_sub(Self::pc_offset(this)) as usize);
    }
}
