// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/x64/deoptimizer-x64.cc

use crate::builtin_definitions::builtin;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::memory::{read_unaligned_value_2, write_unaligned_value_2};
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, BuiltinCallJumpMode, external_assembler_buffer};
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator, RelocIteratorBase};
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::common::simd128::Simd128;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::frame_description::{FrameDescription, RegisterValues};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::is_int32;

const _: () = assert!(
    IsolateData::BUILTIN_TIER0_ENTRY_TABLE_OFFSET.wrapping_sub(IsolateData::ISOLATE_ROOT_BIAS as i32)
        + builtin::DeoptimizationEntry_Eager * SYSTEM_POINTER_SIZE
        <= 0x7F
);

const _: () = assert!(
    IsolateData::BUILTIN_TIER0_ENTRY_TABLE_OFFSET.wrapping_sub(IsolateData::ISOLATE_ROOT_BIAS as i32)
        + builtin::DeoptimizationEntry_Lazy * SYSTEM_POINTER_SIZE
        <= 0x7F
);

pub static EAGER_DEOPT_EXIT_SIZE: rt::Const<i32> = rt::Const::new(4);

pub static LAZY_DEOPT_EXIT_SIZE: rt::Const<i32> = rt::Const::new(4);

pub static ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT: rt::Const<i32> = rt::Const::new(0);

impl Deoptimizer {
    /// Overwrites the code range from start to end with trapping instructions. The
    /// RelocIterator is needed to avoid overwriting GC-relevant reloc info. If the
    /// GC-relevant code segments get overwritten with zap values, the GC would
    /// interpret the zap value as references and behave incorrectly. Note that the
    /// GC may access the code object concurrently to code zapping.
    pub unsafe fn zap_code(start: usize, end: usize, it: *mut RelocIterator) {
        let _rwx_write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Patch jump to deopt trampoline".as_ptr()));
        let extra: i32 = 32;
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                external_assembler_buffer(
                    start as *mut u8 as *mut rt::c_void,
                    end.wrapping_sub(start).wrapping_add(extra as usize) as i32
                )
            )
        );
        while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>) {
            let info = RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>);
            if RelocInfo::is_gc_reloc_mode(RelocInfo::rmode(info)) {
                let next_hole = RelocInfo::target_address_address_for_gc(info);
                if next_hole > end {
                    break;
                }
                while AssemblerBase::current_pc(masm as *const AssemblerBase) < next_hole {
                    Assembler::int3(masm);
                }
                AssemblerBase::skip_bytes(
                    masm as *mut AssemblerBase,
                    RelocInfo::target_address_size_for_gc(info) as i32,
                );
            }
            RelocIteratorBase::<RelocInfo>::next(it as *mut RelocIteratorBase<RelocInfo>);
        }
        while AssemblerBase::current_pc(masm as *const AssemblerBase) < end {
            Assembler::int3(masm);
        }
        flush_instruction_cache(start, end.wrapping_sub(start));
    }

    /// Patch the generated code to jump to a safepoint entry. This is used only
    /// when Shadow Stack is enabled.
    pub unsafe fn patch_to_jump(pc: usize, new_pc: usize) {
        if Assembler::is_jmp_rel(pc) {
            // The place holder has been patched already.
            // TODO(ahaas): Check that the offset in the jump in `pc` matches the offset
            // of a jump to `new_pc`.
            return;
        }
        let _rwx_write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Patch jump to deopt trampoline".as_ptr()));
        let displacement =
            new_pc.wrapping_sub(pc.wrapping_add(Assembler::INTRA_SEGMENT_JMP_INSTR_SIZE as usize)) as isize;
        check!(is_int32(displacement), c"is_int32(displacement)");
        // We'll overwrite only one instruction of 5-bytes. Give enough
        // space not to try to grow the buffer.
        let size: i32 = 32;
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                external_assembler_buffer(pc as *mut u8 as *mut rt::c_void, size)
            )
        );
        let offset = new_pc.wrapping_sub(pc) as i32;
        Assembler::jmp_rel(masm, offset);
        flush_instruction_cache(pc, size as usize);
    }
}

impl RegisterValues {
    pub unsafe fn get_float_register(this: *const Self, n: u32) -> Float32 {
        read_unaligned_value_2::<Float32>(
            (&raw const (*this).simd128_registers as *const Simd128).offset(n as isize) as usize
        )
    }

    pub unsafe fn get_double_register(this: *const Self, n: u32) -> Float64 {
        read_unaligned_value_2::<Float64>(
            (&raw const (*this).simd128_registers as *const Simd128).offset(n as isize) as usize
        )
    }

    pub unsafe fn set_double_register(this: *mut Self, n: u32, value: Float64) {
        write_unaligned_value_2::<Float64>(
            (&raw mut (*this).simd128_registers as *mut Simd128).offset(n as isize) as usize,
            value,
        );
    }
}

impl FrameDescription {
    pub unsafe fn set_caller_pc(this: *mut Self, offset: u32, value: isize) {
        Self::set_frame_slot(this, offset, value);
        (*this).caller_pc = value;
    }

    pub unsafe fn set_caller_fp(this: *mut Self, offset: u32, value: isize) {
        Self::set_frame_slot(this, offset, value);
    }

    pub unsafe fn set_caller_constant_pool(this: *mut Self, offset: u32, value: isize) {
        // No embedded constant pool support.
        unreachable!()
    }

    pub unsafe fn set_pc(this: *mut Self, pc: isize) { (*this).pc = pc; }
}
