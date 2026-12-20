// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/x64/deoptimizer-x64.cc

use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::{
    ReadUnalignedValue_Float32, ReadUnalignedValue_Float64, base_WriteUnalignedValue_usize_T_53_78337,
};
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, ExternalAssemblerBuffer, builtin_call_jump_mode};
use crate::src::codegen::flush_instruction_cache::FlushInstructionCache;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator, RelocIteratorBase};
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::simd128::Simd128;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::frame_description::{FrameDescription, RegisterValues};
use crate::src::flags::flags::FlagValues;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::is_int32;

pub static Deoptimizer_kEagerDeoptExitSize: rt::Const<i32> = rt::Const::new(4);

pub static Deoptimizer_kLazyDeoptExitSize: rt::Const<i32> = rt::Const::new(4);

pub static Deoptimizer_kAdaptShadowStackOffsetToSubtract: rt::Const<i32> = rt::Const::new(0);

impl Deoptimizer {
    /// Overwrites the code range from start to end with trapping instructions. The
    /// RelocIterator is needed to avoid overwriting GC-relevant reloc info. If the
    /// GC-relevant code segments get overwritten with zap values, the GC would
    /// interpret the zap value as references and behave incorrectly. Note that the
    /// GC may access the code object concurrently to code zapping.
    pub unsafe fn ZapCode(start: usize, end: usize, it: *mut RelocIterator) {
        let _rwx_write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Patch jump to deopt trampoline".as_ptr()));
        let kExtra: i32 = 32;
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
            &AssemblerOptions {
                record_reloc_info_for_serialization: true,
                enable_root_relative_access: false,
                enable_simulator_code: false,
                isolate_independent_code: false,
                builtin_call_jump_mode: builtin_call_jump_mode::kAbsolute,
                use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                generating_embedded_builtin: false,
                code_range_base: 0,
                collect_win64_unwind_info: false,
                emit_code_comments: FlagValues::code_comments.to_bool(),
                is_wasm: false,
            },
            ExternalAssemblerBuffer(
                start as *mut u8 as *mut rt::c_void,
                end.wrapping_sub(start).wrapping_add(kExtra as usize) as i32,
            ),
        );
        let _masm = rt::guard(masm);
        while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>) {
            let info = RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>);
            if RelocInfo::IsGCRelocMode(RelocInfo::rmode(info)) {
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
            RelocIteratorBase::<RelocInfo>::internal_next_e2fc6(it as *mut RelocIteratorBase<RelocInfo>);
        }
        while AssemblerBase::current_pc(masm as *const AssemblerBase) < end {
            Assembler::int3(masm);
        }
        FlushInstructionCache(start, end.wrapping_sub(start));
    }

    /// Patch the generated code to jump to a safepoint entry. This is used only
    /// when Shadow Stack is enabled.
    pub unsafe fn PatchToJump(pc: usize, new_pc: usize) {
        if Assembler::IsJmpRel(pc) {
            // The place holder has been patched already.
            // TODO(ahaas): Check that the offset in the jump in `pc` matches the offset
            // of a jump to `new_pc`.
            return;
        }
        let _rwx_write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Patch jump to deopt trampoline".as_ptr()));
        let displacement = new_pc.wrapping_sub(pc.wrapping_add(Assembler::kIntraSegmentJmpInstrSize as usize)) as isize;
        rt::check!(is_int32(displacement), V8_Fatal, c"is_int32(displacement)");
        // We'll overwrite only one instruction of 5-bytes. Give enough
        // space not to try to grow the buffer.
        let kSize: i32 = 32;
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
            &AssemblerOptions {
                record_reloc_info_for_serialization: true,
                enable_root_relative_access: false,
                enable_simulator_code: false,
                isolate_independent_code: false,
                builtin_call_jump_mode: builtin_call_jump_mode::kAbsolute,
                use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                generating_embedded_builtin: false,
                code_range_base: 0,
                collect_win64_unwind_info: false,
                emit_code_comments: FlagValues::code_comments.to_bool(),
                is_wasm: false,
            },
            ExternalAssemblerBuffer(pc as *mut u8 as *mut rt::c_void, kSize),
        );
        let _masm = rt::guard(masm);
        let offset = new_pc.wrapping_sub(pc) as i32;
        Assembler::jmp_rel(masm, offset);
        FlushInstructionCache(pc, kSize as usize);
    }
}

impl RegisterValues {
    pub unsafe fn GetFloatRegister(this: *const Self, n: u32) -> Float32 {
        ReadUnalignedValue_Float32((&raw const (*this).simd128_registers_ as *const Simd128).offset(n as isize) as usize)
    }

    pub unsafe fn GetDoubleRegister(this: *const Self, n: u32) -> Float64 {
        ReadUnalignedValue_Float64((&raw const (*this).simd128_registers_ as *const Simd128).offset(n as isize) as usize)
    }

    pub unsafe fn SetDoubleRegister(this: *mut Self, n: u32, value: Float64) {
        base_WriteUnalignedValue_usize_T_53_78337::<Float64>(
            (&raw mut (*this).simd128_registers_ as *mut Simd128).offset(n as isize) as usize,
            value,
        );
    }
}

impl FrameDescription {
    pub unsafe fn SetCallerPc(this: *mut Self, offset: u32, value: isize) {
        Self::SetFrameSlot(this, offset, value);
        (*this).caller_pc_ = value;
    }

    pub unsafe fn SetCallerFp(this: *mut Self, offset: u32, value: isize) { Self::SetFrameSlot(this, offset, value); }

    pub unsafe fn SetCallerConstantPool(this: *mut Self, offset: u32, value: isize) {
        // No embedded constant pool support.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn SetPc(this: *mut Self, pc: isize) { (*this).pc_ = pc; }
}
