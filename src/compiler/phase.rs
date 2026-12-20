// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/phase.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::compiler::backend::code_generator::{TurbolizerCodeOffsetsInfo, TurbolizerInstructionStartInfo};
use crate::src::zone::zone_containers::{IntVector, ZoneVector_TurbolizerInstructionStartInfo};

pub static kCodegenZoneName: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"codegen-zone"));

pub static kGraphZoneName: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"graph-zone"));

pub static kInstructionZoneName: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"instruction-zone"));

pub static kRegisterAllocationZoneName: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"register-allocation-zone"));

pub static kRegisterAllocatorVerifierZoneName: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"register-allocator-verifier-zone"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStartsAsJSON {
    pub instr_starts: *const ZoneVector_TurbolizerInstructionStartInfo,
}

#[inline]
pub unsafe fn op_shl_InstructionStartsAsJSON(out: *mut ostream, s: InstructionStartsAsJSON) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(out, c", \"instructionOffsetToPCOffset\": {".as_ptr());
    let mut needs_comma: bool = false;
    let mut i: usize = 0;
    while i < ZoneVector_TurbolizerInstructionStartInfo::size(s.instr_starts) {
        if needs_comma {
            op_shl_char_traits_i8_i8_ptr(out, c", ".as_ptr());
        }
        let info: *const TurbolizerInstructionStartInfo =
            ZoneVector_TurbolizerInstructionStartInfo::op_index_const(s.instr_starts, i);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(out, c"\"".as_ptr()), i),
            c"\": {".as_ptr(),
        );
        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(out, c"\"gap\": ".as_ptr()), (*info).gap_pc_offset);
        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(out, c", \"arch\": ".as_ptr()), (*info).arch_instr_pc_offset);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(out, c", \"condition\": ".as_ptr()),
            (*info).condition_pc_offset,
        );
        op_shl_char_traits_i8_i8_ptr(out, c"}".as_ptr());
        needs_comma = true;
        i = i.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(out, c"}".as_ptr());
    out
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbolizerCodeOffsetsInfoAsJSON {
    pub offsets_info: *const TurbolizerCodeOffsetsInfo,
}

#[inline]
pub unsafe fn op_shl_TurbolizerCodeOffsetsInfoAsJSON(
    out: *mut ostream,
    s: TurbolizerCodeOffsetsInfoAsJSON,
) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(out, c", \"codeOffsetsInfo\": {".as_ptr());
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(out, c"\"codeStartRegisterCheck\": ".as_ptr()),
            (*s.offsets_info).code_start_register_check,
        ),
        c", ".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(out, c"\"deoptCheck\": ".as_ptr()),
            (*s.offsets_info).deopt_check,
        ),
        c", ".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(out, c"\"blocksStart\": ".as_ptr()),
            (*s.offsets_info).blocks_start,
        ),
        c", ".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(out, c"\"outOfLineCode\": ".as_ptr()),
            (*s.offsets_info).out_of_line_code,
        ),
        c", ".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(out, c"\"deoptimizationExits\": ".as_ptr()),
            (*s.offsets_info).deoptimization_exits,
        ),
        c", ".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(out, c"\"pools\": ".as_ptr()), (*s.offsets_info).pools),
        c", ".as_ptr(),
    );
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(out, c"\"jumpTables\": ".as_ptr()), (*s.offsets_info).jump_tables);
    op_shl_char_traits_i8_i8_ptr(out, c"}".as_ptr());
    out
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockStartsAsJSON {
    pub block_starts: *const IntVector,
}

#[inline]
pub unsafe fn op_shl(out: *mut ostream, s: BlockStartsAsJSON) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(out, c", \"blockIdToOffset\": {".as_ptr());
    let mut needs_comma: bool = false;
    let mut i: usize = 0;
    while i < IntVector::size(s.block_starts) {
        if needs_comma {
            op_shl_char_traits_i8_i8_ptr(out, c", ".as_ptr());
        }
        let offset = *IntVector::op_index_const(s.block_starts, i);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(out, c"\"".as_ptr()), i),
                c"\":".as_ptr(),
            ),
            offset,
        );
        needs_comma = true;
        i = i.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(out, c"},".as_ptr());
    out
}
