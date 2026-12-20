// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/phase.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::compiler::backend::code_generator::{TurbolizerCodeOffsetsInfo, TurbolizerInstructionStartInfo};
use crate::src::zone::zone_containers::{IntVector, ZoneVector};

pub static CODEGEN_ZONE_NAME: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"codegen-zone"));

pub static GRAPH_ZONE_NAME: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"graph-zone"));

pub static INSTRUCTION_ZONE_NAME: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"instruction-zone"));

pub static REGISTER_ALLOCATION_ZONE_NAME: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"register-allocation-zone"));

pub static REGISTER_ALLOCATOR_VERIFIER_ZONE_NAME: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"register-allocator-verifier-zone"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStartsAsJSON {
    pub instr_starts: *const ZoneVector<TurbolizerInstructionStartInfo>,
}

#[inline]
pub unsafe fn print_instruction_starts_as_json(out: *mut ostream, s: InstructionStartsAsJSON) -> *mut ostream {
    print_str(out, c", \"instructionOffsetToPCOffset\": {".as_ptr());
    let mut needs_comma = false;
    let mut i: usize = 0;
    while i < ZoneVector::<TurbolizerInstructionStartInfo>::size(s.instr_starts) {
        if needs_comma {
            print_str(out, c", ".as_ptr());
        }
        let info = ZoneVector::<TurbolizerInstructionStartInfo>::index(s.instr_starts, i);
        print_str(ostream::shl_usize(print_str(out, c"\"".as_ptr()), i), c"\": {".as_ptr());
        ostream::shl_i32(print_str(out, c"\"gap\": ".as_ptr()), (*info).gap_pc_offset);
        ostream::shl_i32(print_str(out, c", \"arch\": ".as_ptr()), (*info).arch_instr_pc_offset);
        ostream::shl_i32(print_str(out, c", \"condition\": ".as_ptr()), (*info).condition_pc_offset);
        print_str(out, c"}".as_ptr());
        needs_comma = true;
        i += 1;
    }
    print_str(out, c"}".as_ptr());
    out
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbolizerCodeOffsetsInfoAsJSON {
    pub offsets_info: *const TurbolizerCodeOffsetsInfo,
}

#[inline]
pub unsafe fn print_turbolizer_code_offsets_info_as_json(
    out: *mut ostream,
    s: TurbolizerCodeOffsetsInfoAsJSON,
) -> *mut ostream {
    print_str(out, c", \"codeOffsetsInfo\": {".as_ptr());
    print_str(
        ostream::shl_i32(
            print_str(out, c"\"codeStartRegisterCheck\": ".as_ptr()),
            (*s.offsets_info).code_start_register_check,
        ),
        c", ".as_ptr(),
    );
    print_str(
        ostream::shl_i32(print_str(out, c"\"deoptCheck\": ".as_ptr()), (*s.offsets_info).deopt_check),
        c", ".as_ptr(),
    );
    print_str(
        ostream::shl_i32(print_str(out, c"\"blocksStart\": ".as_ptr()), (*s.offsets_info).blocks_start),
        c", ".as_ptr(),
    );
    print_str(
        ostream::shl_i32(print_str(out, c"\"outOfLineCode\": ".as_ptr()), (*s.offsets_info).out_of_line_code),
        c", ".as_ptr(),
    );
    print_str(
        ostream::shl_i32(print_str(out, c"\"deoptimizationExits\": ".as_ptr()), (*s.offsets_info).deoptimization_exits),
        c", ".as_ptr(),
    );
    print_str(ostream::shl_i32(print_str(out, c"\"pools\": ".as_ptr()), (*s.offsets_info).pools), c", ".as_ptr());
    ostream::shl_i32(print_str(out, c"\"jumpTables\": ".as_ptr()), (*s.offsets_info).jump_tables);
    print_str(out, c"}".as_ptr());
    out
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockStartsAsJSON {
    pub block_starts: *const IntVector,
}

#[inline]
pub unsafe fn print_block_starts_as_json(out: *mut ostream, s: BlockStartsAsJSON) -> *mut ostream {
    print_str(out, c", \"blockIdToOffset\": {".as_ptr());
    let mut needs_comma = false;
    let mut i: usize = 0;
    while i < IntVector::size(s.block_starts) {
        if needs_comma {
            print_str(out, c", ".as_ptr());
        }
        let offset = *IntVector::index(s.block_starts, i);
        ostream::shl_i32(print_str(ostream::shl_usize(print_str(out, c"\"".as_ptr()), i), c"\":".as_ptr()), offset);
        needs_comma = true;
        i += 1;
    }
    print_str(out, c"},".as_ptr());
    out
}
