// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/jump-table-assembler.cc, src/wasm/jump-table-assembler.h

use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::safe_conversions::checked_cast_i32_CheckOnFailure_isize;
use crate::src::codegen::flush_instruction_cache::FlushInstructionCache;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::code_memory_access::{
    ThreadIsolation, WritableJitAllocation, WritableJumpTablePair, thread_isolation_jit_allocation_type,
};
use crate::src::common::globals::{RelaxedStoreTag, kRelaxedStore, kSystemPointerSize};
use crate::src::copies::base::macros::RoundUp_64_u32;
use crate::src::utils::utils::is_int32;

impl JumpTableAssembler {
    // static
    pub unsafe fn GenerateLazyCompileTable(
        base: usize,
        num_slots: u32,
        num_imported_functions: u32,
        wasm_compile_lazy_target: usize,
    ) {
        let lazy_compile_table_size: u32 = num_slots.wrapping_mul(Self::kLazyCompileTableSlotSize as u32);
        let mut jit_allocation = rt::room!(WritableJitAllocation);
        ThreadIsolation::LookupJitAllocation(
            &raw mut jit_allocation,
            base,
            RoundUp_64_u32(lazy_compile_table_size) as usize,
            thread_isolation_jit_allocation_type::kWasmLazyCompileTable,
            false,
        );
        let _jit_allocation = rt::guard(&raw mut jit_allocation);
        // Assume enough space, so the Assembler does not try to grow the buffer.
        let mut jtasm = Self::new(&raw mut jit_allocation, base);
        for slot_index in 0..num_slots {
            Self::EmitLazyCompileJumpSlot(
                &raw mut jtasm,
                slot_index.wrapping_add(num_imported_functions),
                wasm_compile_lazy_target,
            );
        }
        FlushInstructionCache(base, lazy_compile_table_size as usize);
    }

    pub unsafe fn InitializeJumpsToLazyCompileTable(base: usize, num_slots: u32, lazy_compile_table_start: usize) {
        let jump_table_size = Self::SizeForNumberOfSlots(num_slots);
        let mut jit_allocation = rt::room!(WritableJitAllocation);
        ThreadIsolation::LookupJitAllocation(
            &raw mut jit_allocation,
            base,
            RoundUp_64_u32(jump_table_size) as usize,
            thread_isolation_jit_allocation_type::kWasmJumpTable,
            false,
        );
        let _jit_allocation = rt::guard(&raw mut jit_allocation);
        let mut jtasm = Self::new(&raw mut jit_allocation, base);
        for slot_index in 0..num_slots {
            // Make sure we write at the correct offset.
            let slot_offset = Self::JumpSlotIndexToOffset(slot_index) as i32;
            Self::SkipUntil(&raw mut jtasm, slot_offset);
            let target: usize =
                lazy_compile_table_start.wrapping_add(Self::LazyCompileSlotIndexToOffset(slot_index) as usize);
            rt::check!(Self::EmitJumpSlot(&raw mut jtasm, target), V8_Fatal, c"jtasm.EmitJumpSlot(target)");
        }
        FlushInstructionCache(base, jump_table_size as usize);
    }

    pub unsafe fn emit_i32(this: *mut Self, value: i32) {
        WritableJitAllocation::WriteUnalignedValue_i32((*this).jit_allocation_, (*this).pc_, value);
        (*this).pc_ = (*this).pc_.wrapping_add(size_of::<i32>());
    }

    pub unsafe fn emit_u8(this: *mut Self, value: u8) {
        WritableJitAllocation::WriteUnalignedValue_u8((*this).jit_allocation_, (*this).pc_, value);
        (*this).pc_ = (*this).pc_.wrapping_add(size_of::<u8>());
    }

    pub unsafe fn emit_u32(this: *mut Self, value: u32) {
        WritableJitAllocation::WriteUnalignedValue_u32((*this).jit_allocation_, (*this).pc_, value);
        (*this).pc_ = (*this).pc_.wrapping_add(size_of::<u32>());
    }

    pub unsafe fn emit_usize(this: *mut Self, value: usize) {
        WritableJitAllocation::WriteUnalignedValue_usize((*this).jit_allocation_, (*this).pc_, value);
        (*this).pc_ = (*this).pc_.wrapping_add(size_of::<usize>());
    }

    pub unsafe fn emit_usize_RelaxedStoreTag(this: *mut Self, value: usize, p2: RelaxedStoreTag) {
        WritableJitAllocation::WriteValue_usize_RelaxedStoreTag(
            (*this).jit_allocation_,
            (*this).pc_,
            value,
            kRelaxedStore,
        );
        (*this).pc_ = (*this).pc_.wrapping_add(size_of::<usize>());
    }

    pub unsafe fn EmitLazyCompileJumpSlot(this: *mut Self, func_index: u32, lazy_compile_target: usize) {
        // Use a push, because mov to an extended register takes 6 bytes.
        let displacement = lazy_compile_target
            .wrapping_sub((*this).pc_.wrapping_add(Self::kLazyCompileTableSlotSize as usize))
            as isize;
        Self::emit_u8(this, (*JumpTableAssembler_EmitLazyCompileJumpSlot_inst.p())[0]);
        Self::emit_u32(this, func_index);
        Self::emit_u8(this, (*JumpTableAssembler_EmitLazyCompileJumpSlot_inst.p())[5]);
        Self::emit_i32(this, checked_cast_i32_CheckOnFailure_isize(displacement));
    }
}

// Use a push, because mov to an extended register takes 6 bytes.
pub static JumpTableAssembler_EmitLazyCompileJumpSlot_inst: rt::Const<[u8; 10]> =
    rt::Const::new([0x68, 0, 0, 0, 0, 0xe9, 0, 0, 0, 0]);

impl JumpTableAssembler {
    pub unsafe fn EmitJumpSlot(this: *mut Self, target: usize) -> bool {
        let displacement = target.wrapping_sub(
            (*this)
                .pc_
                .wrapping_add(Self::kJumpTableSlotEntryMarkerSize as usize)
                .wrapping_add(Assembler::kIntraSegmentJmpInstrSize as usize),
        ) as isize;
        if !is_int32(displacement) {
            return false;
        }
        let mut inst: [u8; 8] = [0xe9, 0, 0, 0, 0, 0xcc, 0xcc, 0xcc];
        let displacement32 = checked_cast_i32_CheckOnFailure_isize(displacement);
        (&raw mut inst[1] as *mut i32).write_unaligned(displacement32);
        // The jump table is updated live, so the write has to be atomic.
        Self::emit_usize_RelaxedStoreTag(this, *(&raw mut inst as *mut usize), kRelaxedStore);
        true
    }

    pub unsafe fn EmitFarJumpSlot(this: *mut Self, target: usize) {
        Self::emit_usize(this, *(JumpTableAssembler_EmitFarJumpSlot_inst.p() as *const usize));
        Self::emit_usize(this, target);
    }
}

pub static JumpTableAssembler_EmitFarJumpSlot_inst: rt::Const<[u8; 16]> =
    rt::Const::new([0xff, 0x25, 2, 0, 0, 0, 0x66, 0x90, 0, 0, 0, 0, 0, 0, 0, 0]);

impl JumpTableAssembler {
    // static
    pub unsafe fn PatchFarJumpSlot(jit_allocation: *mut WritableJitAllocation, slot: usize, target: usize) {
        // Offset of the target is at 8 bytes, see {EmitFarJumpSlot}.
        WritableJitAllocation::WriteValue_usize_RelaxedStoreTag(
            jit_allocation,
            slot.wrapping_add(kSystemPointerSize as usize),
            target,
            kRelaxedStore,
        );
    }

    pub unsafe fn SkipUntil(this: *mut Self, offset: i32) {
        (*this).pc_ = (*this).pc_.wrapping_add(offset.wrapping_sub(Self::pc_offset(this)) as usize);
    }
}

// The jump table is the central dispatch point for all (direct and indirect)
// invocations in WebAssembly. It holds one slot per function in a module, with
// each slot containing a dispatch to the currently published {WasmCode} that
// corresponds to the function.
//
// Additionally to this main jump table, there exist special jump tables for
// other purposes:
// - the far stub table contains one entry per wasm runtime stub (see
//   {WasmCode::RuntimeStubId}, which jumps to the corresponding embedded
//   builtin, plus (if not the full address space can be reached via the jump
//   table) one entry per wasm function.
// - the lazy compile table contains one entry per wasm function which jumps to
//   the common {WasmCompileLazy} builtin and passes the function index that was
//   invoked.
//
// The main jump table is split into lines of fixed size, with lines laid out
// consecutively within the executable memory of the {NativeModule}. The slots
// in turn are consecutive within a line, but do not cross line boundaries.
//
//   +- L1 -------------------+ +- L2 -------------------+ +- L3 ...
//   | S1 | S2 | ... | Sn | x | | S1 | S2 | ... | Sn | x | | S1  ...
//   +------------------------+ +------------------------+ +---- ...
//
// The above illustrates jump table lines {Li} containing slots {Si} with each
// line containing {n} slots and some padding {x} for alignment purposes.
// Other jump tables are just consecutive.
//
// The main jump table will be patched concurrently while other threads execute
// it. The code at the new target might also have been emitted concurrently, so
// we need to ensure that there is proper synchronization between code emission,
// jump table patching and code execution.
// On Intel platforms, this all works out of the box because there is cache
// coherency between i-cache and d-cache.
// On ARM, it is safe because the i-cache flush after code emission executes an
// "ic ivau" (Instruction Cache line Invalidate by Virtual Address to Point of
// Unification), which broadcasts to all cores. A core which sees the jump table
// update thus also sees the new code. Since the other core does not explicitly
// execute an "isb" (Instruction Synchronization Barrier), it might still
// execute the old code afterwards, which is no problem, since that code remains
// available until it is garbage collected. Garbage collection itself is a
// synchronization barrier though.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableAssembler {
    pub jit_allocation_: *mut WritableJitAllocation,
    pub buffer_start_: usize,
    pub pc_: usize,
}

impl JumpTableAssembler {
    // Translate an offset into the continuous jump table to a jump table index.
    #[inline]
    pub unsafe fn SlotOffsetToIndex(slot_offset: u32) -> u32 {
        let line_index: u32 = slot_offset / Self::kJumpTableLineSize as u32;
        let line_offset: u32 = slot_offset % Self::kJumpTableLineSize as u32;
        line_index
            .wrapping_mul(Self::kJumpTableSlotsPerLine as u32)
            .wrapping_add(line_offset / Self::kJumpTableSlotSize as u32)
    }

    // Translate a jump table index to an offset into the continuous jump table.
    #[inline]
    pub unsafe fn JumpSlotIndexToOffset(slot_index: u32) -> u32 {
        let line_index = slot_index;
        let line_offset: u32 =
            (slot_index % Self::kJumpTableSlotsPerLine as u32).wrapping_mul(Self::kJumpTableSlotSize as u32);
        line_index.wrapping_mul(Self::kJumpTableLineSize as u32).wrapping_add(line_offset)
    }

    // Determine the size of a jump table containing the given number of slots.
    #[inline]
    pub unsafe fn SizeForNumberOfSlots(slot_count: u32) -> u32 {
        slot_count
            .wrapping_add(Self::kJumpTableSlotsPerLine as u32)
            .wrapping_sub(1)
            .wrapping_mul(Self::kJumpTableLineSize as u32)
    }

    // Translate a far jump table index to an offset into the table.
    #[inline]
    pub unsafe fn FarJumpSlotIndexToOffset(slot_index: u32) -> u32 {
        slot_index.wrapping_mul(Self::kFarJumpTableSlotSize as u32)
    }

    // Translate a far jump table offset to the index into the table.
    #[inline]
    pub unsafe fn FarJumpSlotOffsetToIndex(offset: u32) -> u32 { offset / Self::kFarJumpTableSlotSize as u32 }

    // Determine the size of a far jump table containing the given number of
    // slots.
    #[inline]
    pub unsafe fn SizeForNumberOfFarJumpSlots(num_runtime_slots: i32, num_function_slots: i32) -> u32 {
        let num_entries: i32 = num_runtime_slots.wrapping_add(num_function_slots);
        num_entries.wrapping_mul(Self::kFarJumpTableSlotSize) as u32
    }

    // Translate a slot index to an offset into the lazy compile table.
    #[inline]
    pub unsafe fn LazyCompileSlotIndexToOffset(slot_index: u32) -> u32 {
        slot_index.wrapping_mul(Self::kLazyCompileTableSlotSize as u32)
    }

    // Determine the size of a lazy compile table.
    #[inline]
    pub unsafe fn SizeForNumberOfLazyFunctions(slot_count: u32) -> u32 {
        slot_count.wrapping_mul(Self::kLazyCompileTableSlotSize as u32)
    }

    #[inline]
    pub unsafe fn GenerateFarJumpTable(
        jit_allocation: *mut WritableJitAllocation,
        base: usize,
        stub_targets: *mut usize,
        num_runtime_slots: i32,
        num_function_slots: i32,
    ) {
        let table_size = Self::SizeForNumberOfFarJumpSlots(num_runtime_slots, num_function_slots);
        // Assume enough space, so the Assembler does not try to grow the buffer.
        let mut jtasm = Self::new(jit_allocation, base);
        let mut offset: i32 = 0;
        for index in 0..num_runtime_slots.wrapping_add(num_function_slots) {
            // Functions slots initially jump to themselves. They are patched before
            // being used.
            let target: usize = if index < num_runtime_slots {
                *stub_targets.offset(index as isize)
            } else {
                base.wrapping_add(offset as usize)
            };
            Self::EmitFarJumpSlot(&raw mut jtasm, target);
            offset = offset.wrapping_add(Self::kFarJumpTableSlotSize);
        }
        FlushInstructionCache(base, table_size as usize);
    }

    #[inline]
    pub unsafe fn PatchJumpTableSlot(
        jump_table_pair: *mut WritableJumpTablePair,
        jump_table_slot: usize,
        far_jump_table_slot: usize,
        target: usize,
    ) {
        // First, try to patch the jump table slot.
        let mut jtasm = Self::new(WritableJumpTablePair::jump_table(jump_table_pair), jump_table_slot);
        if !Self::EmitJumpSlot(&raw mut jtasm, target) {
            Self::PatchFarJumpSlot(WritableJumpTablePair::far_jump_table(jump_table_pair), far_jump_table_slot, target);
            rt::check!(
                Self::EmitJumpSlot(&raw mut jtasm, far_jump_table_slot),
                V8_Fatal,
                c"jtasm.EmitJumpSlot(far_jump_table_slot)"
            );
        }
        FlushInstructionCache(jump_table_slot, Self::kJumpTableSlotSize as usize);
    }

    // Instantiate a {JumpTableAssembler} for patching.
    #[inline]
    pub unsafe fn new(jit_allocation: *mut WritableJitAllocation, slot_addr: usize) -> Self {
        Self { jit_allocation_: jit_allocation, buffer_start_: slot_addr, pc_: slot_addr }
    }

    pub const kJumpTableSlotSize: i32 = 8;

    pub const kJumpTableSlotEntryMarkerSize: i32 = 0;

    pub const kJumpTableLineSize: i32 = Self::kJumpTableSlotSize;

    pub const kFarJumpTableSlotSize: i32 = 16;

    pub const kLazyCompileTableSlotSize: i32 = 10;

    pub const kJumpTableSlotsPerLine: i32 = Self::kJumpTableLineSize / Self::kJumpTableSlotSize;

    #[inline]
    pub unsafe fn pc_offset(this: *const Self) -> i32 { (*this).pc_.wrapping_sub((*this).buffer_start_) as i32 }
}
