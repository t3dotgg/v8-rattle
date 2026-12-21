// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/phase.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::compiler::backend::code_generator::{TurbolizerCodeOffsetsInfo, TurbolizerInstructionStartInfo};
use crate::src::zone::zone_containers::{IntVector, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

pub static CODEGEN_ZONE_NAME: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"codegen-zone"));

pub static GRAPH_ZONE_NAME: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"graph-zone"));

pub static INSTRUCTION_ZONE_NAME: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"instruction-zone"));

pub static REGISTER_ALLOCATION_ZONE_NAME: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"register-allocation-zone"));

pub static REGISTER_ALLOCATOR_VERIFIER_ZONE_NAME: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"register-allocator-verifier-zone"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStartsAsJSON {
    pub instr_starts: Ptr<ZoneVector<TurbolizerInstructionStartInfo>>,
}

#[inline]
pub unsafe fn print_instruction_starts_as_json(out: Ptr<ostream>, s: InstructionStartsAsJSON) -> Ptr<ostream> {
    print_str(out, c", \"instructionOffsetToPCOffset\": {".p());
    let mut needs_comma = false;
    let mut i: usize = 0;
    while i < s.instr_starts.size() {
        if needs_comma {
            print_str(out, c", ".p());
        }
        let info = s.instr_starts.index(i);
        print_str(print_str(out, c"\"".p()).shl_usize(i), c"\": {".p());
        print_str(out, c"\"gap\": ".p()).shl_i32(info.gap_pc_offset);
        print_str(out, c", \"arch\": ".p()).shl_i32(info.arch_instr_pc_offset);
        print_str(out, c", \"condition\": ".p()).shl_i32(info.condition_pc_offset);
        print_str(out, c"}".p());
        needs_comma = true;
        i += 1;
    }
    print_str(out, c"}".p());
    out
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbolizerCodeOffsetsInfoAsJSON {
    pub offsets_info: Ptr<TurbolizerCodeOffsetsInfo>,
}

#[inline]
pub unsafe fn print_turbolizer_code_offsets_info_as_json(
    out: Ptr<ostream>,
    s: TurbolizerCodeOffsetsInfoAsJSON,
) -> Ptr<ostream> {
    print_str(out, c", \"codeOffsetsInfo\": {".p());
    print_str(
        print_str(out, c"\"codeStartRegisterCheck\": ".p()).shl_i32(s.offsets_info.code_start_register_check),
        c", ".p(),
    );
    print_str(print_str(out, c"\"deoptCheck\": ".p()).shl_i32(s.offsets_info.deopt_check), c", ".p());
    print_str(print_str(out, c"\"blocksStart\": ".p()).shl_i32(s.offsets_info.blocks_start), c", ".p());
    print_str(print_str(out, c"\"outOfLineCode\": ".p()).shl_i32(s.offsets_info.out_of_line_code), c", ".p());
    print_str(print_str(out, c"\"deoptimizationExits\": ".p()).shl_i32(s.offsets_info.deoptimization_exits), c", ".p());
    print_str(print_str(out, c"\"pools\": ".p()).shl_i32(s.offsets_info.pools), c", ".p());
    print_str(out, c"\"jumpTables\": ".p()).shl_i32(s.offsets_info.jump_tables);
    print_str(out, c"}".p());
    out
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockStartsAsJSON {
    pub block_starts: Ptr<IntVector>,
}

#[inline]
pub unsafe fn print_block_starts_as_json(out: Ptr<ostream>, s: BlockStartsAsJSON) -> Ptr<ostream> {
    print_str(out, c", \"blockIdToOffset\": {".p());
    let mut needs_comma = false;
    let mut i: usize = 0;
    while i < s.block_starts.size() {
        if needs_comma {
            print_str(out, c", ".p());
        }
        let offset = *s.block_starts.index(i);
        print_str(print_str(out, c"\"".p()).shl_usize(i), c"\":".p()).shl_i32(offset);
        needs_comma = true;
        i += 1;
    }
    print_str(out, c"},".p());
    out
}
