// Copyright 2008-2009 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-bytecode-generator-inl.h, src/regexp/regexp-bytecode-generator.cc, src/regexp/regexp-bytecode-generator.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_internal::{KB, MB};
use crate::lib::bit::bit_ceil;
use crate::lib::map::ne_tree_const_iterator;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleI32, TupleI32I32Label_2, TupleI32I32U32, TupleU32, get_mut_0_tuple, get_mut_1_tuple, get_mut_2_tuple,
    get_mut_3_tuple, get_mut_i32, make_tuple_with_12_args, make_tuple_with_20_args, make_tuple_with_2_args,
    make_tuple_with_3_args, make_tuple_with_4_args, make_tuple_with_6_args, make_tuple_with_7_args,
    make_tuple_with_arg, tuple, tuple_0, tuple_1, tuple_1_2, tuple_4, tuple_6,
};
use crate::src::base::bounds::is_in_range;
use crate::src::base::flags::Flags;
use crate::src::base::iterator::New;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::macros::round_up;
use crate::src::base::vector::Vector;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{AllocationType, BITS_PER_BYTE, INT32_SIZE};
use crate::src::copies::lib::tuple::{
    TupleI32I32, TupleI32Label, TupleI32StackCheckFlag, TupleLabelByteArray, TupleStandardCharacterSetLabel,
    TupleU16Label, get_mut_i32_0_i32_3, get_mut_i32_1_i32, make_tuple,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedByteArray};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_regexp::RegExpData;
use crate::src::regexp::regexp::IrregexpResult;
use crate::src::regexp::regexp_ast::{CharacterRange, StandardCharacterSet};
use crate::src::regexp::regexp_bytecode_peephole::BytecodePeepholeOptimization;
use crate::src::regexp::regexp_bytecodes::{
    Bytecode, BytecodeOperandType, BytecodeOperandsBase, BytecodeOperandsBase0, BytecodeOperandsBase1,
    BytecodeOperandsBaseBitTable, BytecodeOperandsBaseChar, BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd,
    BytecodeOperandsBaseJumpTarget, BytecodeOperandsBaseUint32, BytecodeOperandsBase_2, Bytecodes,
    OperandTypeTraitsChar,
};
use crate::src::regexp::regexp_macro_assembler::{
    IrregexpImplementation, MaskedCharacter, RegExpMacroAssembler, RegExpMacroAssemblerGlobalMode,
    RegExpMacroAssemblerMode, SkipUntilOneOfMasked3Args, StackCheckFlag,
};
use crate::src::utils::memcopy::mem_copy;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneMapLess, ZoneVector};
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::NewWithScopesClosure;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter {
    pub vptr: Ptr<rt::Table>,
    pub buffer: ZoneVector<u8>,
    /// The program counter. Always points at the beginning of a bytecode while
    /// we generate the ByteArray. Points to the end when we are done.
    pub pc: i32,
    /// Stores jump edges emitted for the bytecode (used by
    /// BytecodePeepholeOptimization).
    /// Key: jump source (offset in buffer where jump destination is stored).
    /// Value: jump destination (offset in buffer to jump to).
    pub jump_edges: ZoneMapLess<i32, i32>,
}

impl BytecodeWriter {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BYTECODE_WRITER_VTABLE));
        self.jump_edges.destroy();
    }

    /// Bytecode buffer access.
    /// TODO(jgruber): Remove access to details, at least the non-const accessors.
    #[inline]
    pub unsafe fn pc(&self) -> i32 { self.pc }

    #[inline]
    pub unsafe fn buffer_mut(&self) -> Ptr<ZoneVector<u8>> { self.buffer.p() }

    #[inline]
    pub unsafe fn buffer(&self) -> Ptr<ZoneVector<u8>> { self.buffer.p() }

    #[inline]
    // DCHECK_GE(pc, 0);
    pub unsafe fn length(&self) -> u32 { self.pc as u32 }

    #[inline]
    pub unsafe fn jump_edges_mut(&self) -> Ptr<ZoneMapLess<i32, i32>> { self.jump_edges.p() }

    #[inline]
    pub unsafe fn jump_edges(&self) -> Ptr<ZoneMapLess<i32, i32>> { self.jump_edges.p() }

    /// The buffer into which code and relocation info are generated.
    pub const INITIAL_BUFFER_SIZE_IN_BYTES: i32 = 1 * KB;

    pub const MAX_BUFFER_GROWTH_IN_BYTES: usize = (1 * MB) as usize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterVtable {
    pub destroy: unsafe fn(*mut BytecodeWriter),
    pub delete: unsafe fn(*mut BytecodeWriter),
}

impl rt::Destroy for BytecodeWriter {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeWriter) { BytecodeWriter::destroy(&*this) }
}

pub static BYTECODE_WRITER_VTABLE: rt::Const<(rt::VTable<BytecodeWriterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytecodeWriterVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// An assembler/generator for the Irregexp byte code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator {
    pub base_regexp_macro_assembler: RegExpMacroAssembler,
    pub base_bytecode_writer: BytecodeWriter,
    pub backtrack: Label,
    pub advance_current_start: i32,
    pub advance_current_offset: i32,
    pub advance_current_end: i32,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(BytecodeGenerator, base_regexp_macro_assembler: RegExpMacroAssembler);

impl BytecodeGenerator {
    #[inline]
    pub unsafe fn check_character_in_range_array(
        &self,
        ranges: Ptr<ZoneList<CharacterRange>>,
        on_in_range: Ptr<Label>,
    ) -> bool {
        // Disabled in the interpreter, because 1) there is no constant pool that
        // could store the ByteArray pointer, 2) bytecode size limits are not as
        // restrictive as code (e.g. branch distances on arm), 3) bytecode for
        // large character classes is already quite compact.
        // TODO(jgruber): Consider using BytecodeArrays (with a constant pool)
        // instead of plain ByteArrays; then we could implement
        // check_character_in_range_array in the interpreter.
        false
    }

    #[inline]
    pub unsafe fn check_character_not_in_range_array(
        &self,
        ranges: Ptr<ZoneList<CharacterRange>>,
        on_not_in_range: Ptr<Label>,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn record_comment(&self, comment: string_view) {}

    #[inline]
    pub unsafe fn masm(&self) -> Ptr<MacroAssembler> { Ptr::null() }

    /// Tracks a just-emitted advance_current_position so the next go_to can fuse
    /// both into a single AdvanceCpAndGoto bytecode.
    pub const INVALID_PC: i32 = -1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorVtable {
    pub destroy: unsafe fn(*mut BytecodeGenerator),
    pub delete: unsafe fn(*mut BytecodeGenerator),
    pub get_code: unsafe fn(*mut BytecodeGenerator, usize, u32) -> DirectHandle<HeapObject>,
    pub aborted_code_generation: unsafe fn(*mut BytecodeGenerator),
    pub advance_current_position: unsafe fn(*mut BytecodeGenerator, i32),
    pub advance_register: unsafe fn(*mut BytecodeGenerator, i32, i32),
    pub backtrack: unsafe fn(*mut BytecodeGenerator),
    pub bind: unsafe fn(*mut BytecodeGenerator, *mut Label),
    pub check_character: unsafe fn(*mut BytecodeGenerator, u32, *mut Label),
    pub check_character_after_and: unsafe fn(*mut BytecodeGenerator, u32, u32, *mut Label),
    pub check_character_gt: unsafe fn(*mut BytecodeGenerator, u16, *mut Label),
    pub check_character_lt: unsafe fn(*mut BytecodeGenerator, u16, *mut Label),
    pub check_fixed_length_loop: unsafe fn(*mut BytecodeGenerator, *mut Label),
    pub check_at_start: unsafe fn(*mut BytecodeGenerator, i32, *mut Label),
    pub check_not_at_start: unsafe fn(*mut BytecodeGenerator, i32, *mut Label),
    pub check_not_back_reference: unsafe fn(*mut BytecodeGenerator, i32, bool, *mut Label),
    pub check_not_back_reference_ignore_case: unsafe fn(*mut BytecodeGenerator, i32, bool, bool, *mut Label),
    pub check_not_character: unsafe fn(*mut BytecodeGenerator, u32, *mut Label),
    pub check_not_character_after_and: unsafe fn(*mut BytecodeGenerator, u32, u32, *mut Label),
    pub check_not_character_after_minus_and: unsafe fn(*mut BytecodeGenerator, u16, u16, u16, *mut Label),
    pub check_character_in_range: unsafe fn(*mut BytecodeGenerator, u16, u16, *mut Label),
    pub check_character_not_in_range: unsafe fn(*mut BytecodeGenerator, u16, u16, *mut Label),
    pub check_character_in_range_array:
        unsafe fn(*mut BytecodeGenerator, *const ZoneList<CharacterRange>, *mut Label) -> bool,
    pub check_character_not_in_range_array:
        unsafe fn(*mut BytecodeGenerator, *const ZoneList<CharacterRange>, *mut Label) -> bool,
    pub check_bit_in_table: unsafe fn(*mut BytecodeGenerator, usize, *mut Label),
    pub skip_until_bit_in_table: unsafe fn(*mut BytecodeGenerator, i32, usize, usize, i32, i32, *mut Label, *mut Label),
    pub skip_until_bit_in_table_use_simd: unsafe fn(*mut BytecodeGenerator, i32) -> bool,
    pub skip_until_char_and: unsafe fn(*mut BytecodeGenerator, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char_and_use_simd: unsafe fn(*mut BytecodeGenerator, i32) -> bool,
    pub skip_until_char_and_simd: unsafe fn(*mut BytecodeGenerator, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char: unsafe fn(*mut BytecodeGenerator, i32, i32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char_use_simd: unsafe fn(*mut BytecodeGenerator, i32) -> bool,
    pub skip_until_char_simd: unsafe fn(*mut BytecodeGenerator, i32, i32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char_or_char: unsafe fn(*mut BytecodeGenerator, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char_or_char_use_simd: unsafe fn(*mut BytecodeGenerator, i32) -> bool,
    pub skip_until_char_or_char_simd:
        unsafe fn(*mut BytecodeGenerator, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub skip_until_gt_or_not_bit_in_table:
        unsafe fn(*mut BytecodeGenerator, i32, i32, u32, usize, i32, *mut Label, *mut Label),
    pub skip_until_masked_pair_use_simd: unsafe fn(*mut BytecodeGenerator) -> bool,
    pub skip_until_masked_pair:
        unsafe fn(*mut BytecodeGenerator, *const MaskedCharacter, *const MaskedCharacter, i32, *mut Label, *mut Label),
    pub skip_until_one_of_masked: unsafe fn(
        *mut BytecodeGenerator,
        i32,
        i32,
        u32,
        u32,
        i32,
        u32,
        u32,
        u32,
        u32,
        *mut Label,
        *mut Label,
        *mut Label,
    ),
    pub skip_until_one_of_masked3_use_simd: unsafe fn(*mut BytecodeGenerator, *const SkipUntilOneOfMasked3Args) -> bool,
    pub skip_until_one_of_masked3: unsafe fn(*mut BytecodeGenerator, *const SkipUntilOneOfMasked3Args),
    pub can_table_switch_on_bits: unsafe fn(*mut BytecodeGenerator) -> bool,
    pub table_switch_on_bits: unsafe fn(*mut BytecodeGenerator, i32, i32, *mut Label),
    pub emit_table_switch_table: unsafe fn(*mut BytecodeGenerator, *mut Label, Vector<Ptr<Label>>),
    pub check_position: unsafe fn(*mut BytecodeGenerator, i32, *mut Label),
    pub check_special_class_ranges: unsafe fn(*mut BytecodeGenerator, StandardCharacterSet, *mut Label),
    pub bind_jump_target: unsafe fn(*mut BytecodeGenerator, *mut Label),
    pub fail: unsafe fn(*mut BytecodeGenerator),
    pub go_to: unsafe fn(*mut BytecodeGenerator, *mut Label),
    pub if_register_ge: unsafe fn(*mut BytecodeGenerator, i32, i32, *mut Label),
    pub if_register_lt: unsafe fn(*mut BytecodeGenerator, i32, i32, *mut Label),
    pub if_register_eq_pos: unsafe fn(*mut BytecodeGenerator, i32, *mut Label),
    pub load_current_character_impl: unsafe fn(*mut BytecodeGenerator, i32, *mut Label, bool, i32, i32),
    pub pop_current_position: unsafe fn(*mut BytecodeGenerator),
    pub pop_register: unsafe fn(*mut BytecodeGenerator, i32),
    pub push_backtrack: unsafe fn(*mut BytecodeGenerator, *mut Label),
    pub push_current_position: unsafe fn(*mut BytecodeGenerator),
    pub push_register: unsafe fn(*mut BytecodeGenerator, i32, u8),
    pub read_current_position_from_register: unsafe fn(*mut BytecodeGenerator, i32),
    pub read_stack_pointer_from_register: unsafe fn(*mut BytecodeGenerator, i32),
    pub set_current_position_from_end: unsafe fn(*mut BytecodeGenerator, i32),
    pub set_register: unsafe fn(*mut BytecodeGenerator, i32, i32),
    pub succeed: unsafe fn(*mut BytecodeGenerator) -> bool,
    pub write_current_position_to_register: unsafe fn(*mut BytecodeGenerator, i32, i32),
    pub clear_registers: unsafe fn(*mut BytecodeGenerator, i32, i32),
    pub write_stack_pointer_to_register: unsafe fn(*mut BytecodeGenerator, i32),
    pub record_comment: unsafe fn(*mut BytecodeGenerator, string_view),
    pub masm: unsafe fn(*mut BytecodeGenerator) -> *mut MacroAssembler,
    pub implementation: unsafe fn(*mut BytecodeGenerator) -> u32,
    pub set_backtrack_limit: unsafe fn(*mut BytecodeGenerator, u32),
    pub set_can_fallback: unsafe fn(*mut BytecodeGenerator, bool),
    pub set_fail_label: unsafe fn(*mut BytecodeGenerator, *mut Label),
    pub prologue_pushes_fail_label: unsafe fn(*const BytecodeGenerator) -> bool,
    pub set_reads_initial_character: unsafe fn(*mut BytecodeGenerator, bool),
    pub set_always_written_registers: unsafe fn(*mut BytecodeGenerator, i32),
    pub set_global_mode: unsafe fn(*mut BytecodeGenerator, u32),
}

impl rt::Destroy for BytecodeGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator) { BytecodeGenerator::destroy(&*this) }
}

pub static BYTECODE_GENERATOR_VTABLE: rt::Const<(
    rt::VTable<BytecodeGeneratorVtable>,
    rt::VTable<BytecodeWriterVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeGeneratorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_code: |p0, p1, p2| unsafe { (*p0).get_code(rt::same_bytes(p1), rt::same_bytes(p2)) },
            aborted_code_generation: |p0| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).aborted_code_generation()
            },
            advance_current_position: |p0, p1| unsafe { (*p0).advance_current_position(p1) },
            advance_register: |p0, p1, p2| unsafe { (*p0).advance_register(p1, p2) },
            backtrack: |p0| unsafe { (*p0).backtrack() },
            bind: |p0, p1| unsafe { (*p0).bind(Ptr::new(p1)) },
            check_character: |p0, p1, p2| unsafe { (*p0).check_character(p1, Ptr::new(p2)) },
            check_character_after_and: |p0, p1, p2, p3| unsafe {
                (*p0).check_character_after_and(p1, p2, Ptr::new(p3))
            },
            check_character_gt: |p0, p1, p2| unsafe { (*p0).check_character_gt(p1, Ptr::new(p2)) },
            check_character_lt: |p0, p1, p2| unsafe { (*p0).check_character_lt(p1, Ptr::new(p2)) },
            check_fixed_length_loop: |p0, p1| unsafe { (*p0).check_fixed_length_loop(Ptr::new(p1)) },
            check_at_start: |p0, p1, p2| unsafe { (*p0).check_at_start(p1, Ptr::new(p2)) },
            check_not_at_start: |p0, p1, p2| unsafe { (*p0).check_not_at_start(p1, Ptr::new(p2)) },
            check_not_back_reference: |p0, p1, p2, p3| unsafe { (*p0).check_not_back_reference(p1, p2, Ptr::new(p3)) },
            check_not_back_reference_ignore_case: |p0, p1, p2, p3, p4| unsafe {
                (*p0).check_not_back_reference_ignore_case(p1, p2, p3, Ptr::new(p4))
            },
            check_not_character: |p0, p1, p2| unsafe { (*p0).check_not_character(p1, Ptr::new(p2)) },
            check_not_character_after_and: |p0, p1, p2, p3| unsafe {
                (*p0).check_not_character_after_and(p1, p2, Ptr::new(p3))
            },
            check_not_character_after_minus_and: |p0, p1, p2, p3, p4| unsafe {
                (*p0).check_not_character_after_minus_and(p1, p2, p3, Ptr::new(p4))
            },
            check_character_in_range: |p0, p1, p2, p3| unsafe { (*p0).check_character_in_range(p1, p2, Ptr::new(p3)) },
            check_character_not_in_range: |p0, p1, p2, p3| unsafe {
                (*p0).check_character_not_in_range(p1, p2, Ptr::new(p3))
            },
            check_character_in_range_array: |p0, p1, p2| unsafe {
                (*p0).check_character_in_range_array(Ptr::new(p1), Ptr::new(p2))
            },
            check_character_not_in_range_array: |p0, p1, p2| unsafe {
                (*p0).check_character_not_in_range_array(Ptr::new(p1), Ptr::new(p2))
            },
            check_bit_in_table: |p0, p1, p2| unsafe { (*p0).check_bit_in_table(rt::same_bytes(p1), Ptr::new(p2)) },
            skip_until_bit_in_table: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                (*p0).skip_until_bit_in_table(
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    Ptr::new(p6),
                    Ptr::new(p7),
                )
            },
            skip_until_bit_in_table_use_simd: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_bit_in_table_use_simd(p1)
            },
            skip_until_char_and: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                (*p0).skip_until_char_and(p1, p2, p3, p4, p5, Ptr::new(p6), Ptr::new(p7))
            },
            skip_until_char_and_use_simd: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char_and_use_simd(p1)
            },
            skip_until_char_and_simd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char_and_simd(
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    Ptr::new(p6),
                    Ptr::new(p7),
                )
            },
            skip_until_char: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                (*p0).skip_until_char(p1, p2, p3, p4, Ptr::new(p5), Ptr::new(p6))
            },
            skip_until_char_use_simd: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char_use_simd(p1)
            },
            skip_until_char_simd: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char_simd(
                    p1,
                    p2,
                    p3,
                    p4,
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            skip_until_char_or_char: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                (*p0).skip_until_char_or_char(p1, p2, p3, p4, p5, Ptr::new(p6), Ptr::new(p7))
            },
            skip_until_char_or_char_use_simd: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char_or_char_use_simd(p1)
            },
            skip_until_char_or_char_simd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char_or_char_simd(
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    Ptr::new(p6),
                    Ptr::new(p7),
                )
            },
            skip_until_gt_or_not_bit_in_table: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                (*p0).skip_until_gt_or_not_bit_in_table(p1, p2, p3, rt::same_bytes(p4), p5, Ptr::new(p6), Ptr::new(p7))
            },
            skip_until_masked_pair_use_simd: |p0| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_masked_pair_use_simd()
            },
            skip_until_masked_pair: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_masked_pair(
                    Ptr::new(p1),
                    Ptr::new(p2),
                    p3,
                    Ptr::new(p4),
                    Ptr::new(p5),
                )
            },
            skip_until_one_of_masked: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12| unsafe {
                (*p0).skip_until_one_of_masked(
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    p6,
                    p7,
                    p8,
                    p9,
                    Ptr::new(p10),
                    Ptr::new(p11),
                    Ptr::new(p12),
                )
            },
            skip_until_one_of_masked3_use_simd: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_one_of_masked3_use_simd(Ptr::new(p1))
            },
            skip_until_one_of_masked3: |p0, p1| unsafe { (*p0).skip_until_one_of_masked3(Ptr::new(p1)) },
            can_table_switch_on_bits: |p0| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).can_table_switch_on_bits()
            },
            table_switch_on_bits: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).table_switch_on_bits(p1, p2, Ptr::new(p3))
            },
            emit_table_switch_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).emit_table_switch_table(Ptr::new(p1), p2)
            },
            check_position: |p0, p1, p2| unsafe { (*p0).check_position(p1, Ptr::new(p2)) },
            check_special_class_ranges: |p0, p1, p2| unsafe { (*p0).check_special_class_ranges(p1, Ptr::new(p2)) },
            bind_jump_target: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).bind_jump_target(Ptr::new(p1))
            },
            fail: |p0| unsafe { (*p0).fail() },
            go_to: |p0, p1| unsafe { (*p0).go_to(Ptr::new(p1)) },
            if_register_ge: |p0, p1, p2, p3| unsafe { (*p0).if_register_ge(p1, p2, Ptr::new(p3)) },
            if_register_lt: |p0, p1, p2, p3| unsafe { (*p0).if_register_lt(p1, p2, Ptr::new(p3)) },
            if_register_eq_pos: |p0, p1, p2| unsafe { (*p0).if_register_eq_pos(p1, Ptr::new(p2)) },
            load_current_character_impl: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).load_current_character_impl(p1, Ptr::new(p2), p3, p4, p5)
            },
            pop_current_position: |p0| unsafe { (*p0).pop_current_position() },
            pop_register: |p0, p1| unsafe { (*p0).pop_register(p1) },
            push_backtrack: |p0, p1| unsafe { (*p0).push_backtrack(Ptr::new(p1)) },
            push_current_position: |p0| unsafe { (*p0).push_current_position() },
            push_register: |p0, p1, p2| unsafe { (*p0).push_register(p1, StackCheckFlag::from_raw(p2)) },
            read_current_position_from_register: |p0, p1| unsafe { (*p0).read_current_position_from_register(p1) },
            read_stack_pointer_from_register: |p0, p1| unsafe { (*p0).read_stack_pointer_from_register(p1) },
            set_current_position_from_end: |p0, p1| unsafe { (*p0).set_current_position_from_end(p1) },
            set_register: |p0, p1, p2| unsafe { (*p0).set_register(p1, p2) },
            succeed: |p0| unsafe { (*p0).succeed() },
            write_current_position_to_register: |p0, p1, p2| unsafe {
                (*p0).write_current_position_to_register(p1, p2)
            },
            clear_registers: |p0, p1, p2| unsafe { (*p0).clear_registers(p1, p2) },
            write_stack_pointer_to_register: |p0, p1| unsafe { (*p0).write_stack_pointer_to_register(p1) },
            record_comment: |p0, p1| unsafe { (*p0).record_comment(p1) },
            masm: |p0| unsafe {
                let p_ = (*p0).masm();
                p_.raw()
            },
            implementation: |p0| unsafe { (*p0).implementation() as u32 },
            set_backtrack_limit: |p0, p1| unsafe { Ptr::new(p0 as *mut RegExpMacroAssembler).set_backtrack_limit(p1) },
            set_can_fallback: |p0, p1| unsafe { Ptr::new(p0 as *mut RegExpMacroAssembler).set_can_fallback(p1) },
            set_fail_label: |p0, p1| unsafe { Ptr::new(p0 as *mut RegExpMacroAssembler).set_fail_label(Ptr::new(p1)) },
            prologue_pushes_fail_label: |p0| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).prologue_pushes_fail_label()
            },
            set_reads_initial_character: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).set_reads_initial_character(p1)
            },
            set_always_written_registers: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).set_always_written_registers(p1)
            },
            set_global_mode: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).set_global_mode(RegExpMacroAssemblerGlobalMode::from_raw(p1))
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BytecodeGenerator, base_bytecode_writer) as isize),
        type_info: ptr::null(),
        slots: BytecodeWriterVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BytecodeGenerator, base_bytecode_writer))
                    .cast::<BytecodeGenerator>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BytecodeGenerator, base_bytecode_writer))
                    .cast::<BytecodeGenerator>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(BytecodeGenerator, base_bytecode_writer))
                        .cast::<rt::c_void>(),
                );
            },
        },
    },
));

impl BytecodeWriter {
    // Include the non-inl header before the rest of the headers.

    /// Code and bitmap emission.
    #[inline]
    pub unsafe fn emit_with_value<T: Copy>(&self, value: T, offset: i32) {
        let new_pc_within_bc = self.pc.wrapping_add(offset);
        // DCHECK(base::IsInRange(new_pc_within_bc, pc_within_bc, end_of_bc));
        // DCHECK_LE(new_pc_within_bc + sizeof(T), buffer.size());
        // DCHECK_LE(new_pc_within_bc + sizeof(T), end_of_bc);
        // DCHECK(is_aligned(new_pc_within_bc, sizeof(T)));
        *self.buffer.data_mut().offset(new_pc_within_bc as isize).cast::<T>().m() = value;
    }

    /// Templated code emission.
    pub unsafe fn emit<
        const BYTECODE: u8,
        Args0: Copy,
        Args1: Copy,
        T: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
        U: Copy,
        const L: i32,
        V: Copy,
    >(
        &self,
        args: Args0,
        args_2: Args1,
    ) where
        T: New<Args0, Args1, Ptr<Args0>, Ptr<Args1>>,
        Ptr<T>: Get<Args0, 0, Args0, Args1> + Get<Args1, 1, Args0, Args1>,
        Self: EmitOperand<Args0, N, U> + EmitOperand<Args1, M, V>,
    {
        let mut arguments_tuple = make_tuple_with_2_args::<Ptr<Args0>, Ptr<Args1>, _, _, T>(args, args_2);
        self.emit_bytecode(Bytecode::from_raw(BYTECODE));
        BytecodeOperandsBase::<BYTECODE, N, M>::for_each_operand_with_index::<Args0, Args1, T, K, U, L, V>(Ptr::to(
            &mut BytecodeWriterEmitClosure::<BYTECODE, Args0, Args1, T> {
                arguments_tuple: arguments_tuple.p(),
                this_: self.p(),
                _of: PhantomData,
            },
        ));
        self.finalize(Bytecode::from_raw(BYTECODE));
    }

    pub unsafe fn emit_3<const BYTECODE: u8, Args0: Copy, T: Copy, const N: u8, const M: i32, U: Copy>(
        &self,
        args: Args0,
    ) where
        T: NewWithScopesClosure<Args0, Ptr<Args0>>,
        Ptr<T>: GetStr<Args0>,
        Self: EmitOperand<Args0, N, U>,
    {
        let mut arguments_tuple = make_tuple_with_arg::<Ptr<Args0>, _, T>(args);
        self.emit_bytecode(Bytecode::from_raw(BYTECODE));
        BytecodeOperandsBase1::<BYTECODE, N>::for_each_operand_with_index::<Args0, T, M, U>(Ptr::to(
            &mut BytecodeWriterEmitClosure_2::<BYTECODE, Args0, T> {
                arguments_tuple: arguments_tuple.p(),
                this_: self.p(),
                _of: PhantomData,
            },
        ));
        self.finalize(Bytecode::from_raw(BYTECODE));
    }

    pub unsafe fn emit_label<
        const BYTECODE: u8,
        Args0: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
        T: Copy,
        const L: i32,
        U: Copy,
        const N2: i32,
    >(
        &self,
        args: Args0,
        args_2: Args0,
        args_3: Ptr<Label>,
    ) where
        Self: EmitOperand<Args0, N, T> + EmitOperand<Args0, M, U>,
    {
        let mut arguments_tuple = make_tuple_with_3_args(args, args_2, args_3);
        self.emit_bytecode(Bytecode::from_raw(BYTECODE));
        BytecodeOperandsBaseJumpTarget::<BYTECODE, N, M>::for_each_operand_with_index::<Args0, K, T, L, U, N2>(
            Ptr::to(&mut BytecodeWriterEmitClosureLabel::<BYTECODE, Args0> {
                arguments_tuple: arguments_tuple.p(),
                this_: self.p(),
            }),
        );
        self.finalize(Bytecode::from_raw(BYTECODE));
    }

    pub unsafe fn emit_2<const BYTECODE: u8>(&self) {
        let mut arguments_tuple = make_tuple();
        self.emit_bytecode(Bytecode::from_raw(BYTECODE));
        BytecodeOperandsBase0::for_each_operand_with_index(Ptr::to(&mut BytecodeWriterEmitClosure_4::<BYTECODE> {
            arguments_tuple: arguments_tuple.p(),
            this_: self.p(),
        }));
        self.finalize(Bytecode::from_raw(BYTECODE));
    }

    pub unsafe fn emit_4<
        const BYTECODE: u8,
        Args2: Copy,
        const N: u8,
        const M: i32,
        T: Copy,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        &self,
        args: i32,
        args_2: i32,
        args_3: Args2,
        args_4: i32,
        args_5: Ptr<Label>,
        args_6: Ptr<Label>,
    ) where
        Self: EmitOperand<Args2, N, T>,
    {
        let mut arguments_tuple = make_tuple_with_6_args(args, args_2, args_3, args_4, args_5, args_6);
        self.emit_bytecode(Bytecode::from_raw(BYTECODE));
        BytecodeOperandsBase_2::<BYTECODE, N>::for_each_operand_with_index::<Args2, M, T, K, L, N2>(Ptr::to(
            &mut BytecodeWriterEmitClosure_3::<BYTECODE, Args2> {
                arguments_tuple: arguments_tuple.p(),
                this_: self.p(),
            },
        ));
        self.finalize(Bytecode::from_raw(BYTECODE));
    }

    pub unsafe fn emit_u32<const BYTECODE: u8, const N: u8, T: Copy>(
        &self,
        args: i32,
        args_2: i32,
        args_3: u32,
        args_4: u32,
        args_5: i32,
        args_6: Ptr<Label>,
        args_7: Ptr<Label>,
    ) where
        Self: GetCheckedBasicOperandValue<u32, T, N>,
    {
        let mut arguments_tuple = make_tuple_with_7_args(args, args_2, args_3, args_4, args_5, args_6, args_7);
        self.emit_bytecode(Bytecode::from_raw(BYTECODE));
        BytecodeOperandsBaseChar::<BYTECODE, N>::for_each_operand_with_index::<T>(Ptr::to(
            &mut BytecodeWriterEmitClosureU32::<BYTECODE> { arguments_tuple: arguments_tuple.p(), this_: self.p() },
        ));
        self.finalize(Bytecode::from_raw(BYTECODE));
    }

    // DCHECK_GE(value, Traits::MIN_VALUE);
    // DCHECK_LE(value, Traits::MAX_VALUE);
    pub unsafe fn get_checked_basic_operand_value<T: Copy>(&self, value: T) -> T { value }

    // DCHECK_GE(value, Traits::MIN_VALUE);
    // DCHECK_LE(value, Traits::MAX_VALUE);
    pub unsafe fn get_checked_basic_operand_value_i32(&self, value: i32) -> i16 { value as i16 }

    pub unsafe fn emit_operand<const OPERAND_TYPE: u8, T: Copy, U: Copy>(&self, value: T, offset: i32)
    where
        Self: GetCheckedBasicOperandValue<T, U, OPERAND_TYPE>,
    {
        self.emit_with_value(
            <Self as GetCheckedBasicOperandValue<T, U, OPERAND_TYPE>>::get_checked_basic_operand_value(self, value),
            offset,
        );
    }

    #[inline]
    pub unsafe fn emit_with_value_u8(&self, value: u8, offset: i32) {
        let new_pc_within_bc = self.pc.wrapping_add(offset);
        // DCHECK(base::IsInRange(new_pc_within_bc, pc_within_bc, end_of_bc));
        // DCHECK_LE(new_pc_within_bc + sizeof(T), buffer.size());
        // DCHECK_LE(new_pc_within_bc + sizeof(T), end_of_bc);
        // DCHECK(is_aligned(new_pc_within_bc, sizeof(T)));
        *self.buffer.data_mut().offset(new_pc_within_bc as isize).m() = value;
    }

    /// Helpers for peephole optimization.
    pub unsafe fn overwrite_value(&self, value: u32, absolute_offset: i32) {
        // TODO(jgruber): Consider specializing this function; there should be very
        // few uses (updating jump offsets).
        // DCHECK(is_aligned(absolute_offset, sizeof(T)));
        // DCHECK_LE(absolute_offset + sizeof(T), buffer.size());
        *self.buffer.data_mut().offset(absolute_offset as isize).cast::<u32>().m() = value;
    }

    #[inline]
    pub unsafe fn emit_bytecode(&self, bc: Bytecode) {
        // DCHECK_EQ(pc, end_of_bc);
        // DCHECK_EQ(pc_within_bc, end_of_bc);
        self.ensure_capacity(Bytecodes::size(bc) as usize);
        self.emit_with_value_u8(Bytecodes::to_byte(bc), 0);
    }

    /// TODO(jgruber): Reasonable protected/private organisation once the dust has
    /// settled.
    #[inline]
    pub unsafe fn ensure_capacity(&self, size_delta: usize) {
        let required_size = (self.pc as usize).wrapping_add(size_delta);
        let mut size = self.buffer.size();
        if size >= required_size {
            return;
        }
        if required_size < Self::INITIAL_BUFFER_SIZE_IN_BYTES as usize {
            size = Self::INITIAL_BUFFER_SIZE_IN_BYTES as usize;
        } else if required_size <= Self::MAX_BUFFER_GROWTH_IN_BYTES {
            // We use a doubling strategy until hitting the limit.
            size = bit_ceil(required_size);
        } else {
            // .. and MAX_BUFFER_GROWTH_IN_BYTES chunks afterwards.
            size = round_up::<1048576>(required_size);
        }
        self.expand_buffer(size);
        // DCHECK_LE(required_size, buffer.size());
    }

    /// Update bookkeeping at bytecode boundaries.
    #[inline]
    pub unsafe fn reset_pc(&self, new_pc: i32) {
        // Resetting is only allowed at the beginning of a bytecode.
        // DCHECK_EQ(pc, pc_within_bc);
        rt::dcheck!(new_pc <= self.pc);
        self.m().pc = new_pc;
    }
}

/// Used to decide whether we use the `Char` or `4Chars` variant of a bytecode.
pub const MAX_SINGLE_CHAR_VALUE: i32 = OperandTypeTraitsChar::MAX_VALUE as i32;

impl BytecodeWriter {
    // TODO(jgruber): Move all Writer methods before Generator methods.

    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().vptr = Ptr::new(rt::table!(BYTECODE_WRITER_VTABLE));
        self.m().buffer = ZoneVector::<u8>::new(zone);
        self.m().pc = 0;
        self.jump_edges.construct(zone);
    }

    pub unsafe fn expand_buffer(&self, new_size: usize) {
        // TODO(jgruber): It's not necessary to default-initialize new elements.
        self.buffer.resize_u8(new_size);
    }

    /// MUST start and end at a bytecode boundary.
    pub unsafe fn emit_raw_bytecode_stream(&self, data: Ptr<u8>, len: i32) {
        self.ensure_capacity(len as usize);
        // Must start at a bytecode boundary.
        // DCHECK_EQ(pc_within_bc, end_of_bc);
        // We cannot check whether we also end at a boundary since we don't know what
        // data contains. Let's at least verify alignment.
        // TODO(jgruber): We could use BytecodeIterator to verify in DEBUG.
        // DCHECK(is_aligned(len, kBytecodeAlignment));
        mem_copy(self.buffer.data_mut().offset(self.pc as isize).cast(), data.cast(), len as usize);
        // End at a bytecode boundary, update bookkeeping.
        self.m().pc = self.pc.wrapping_add(len);
    }

    pub unsafe fn emit_raw_bytecode_stream_bytecode_writer(&self, src_writer: Ptr<Self>, src_offset: i32, length: i32) {
        let start_pc = self.pc;
        self.emit_raw_bytecode_stream(src_writer.buffer().data().offset(src_offset as isize), length);
        // Copy jumps in range.
        let src_edges = src_writer.jump_edges();
        let jump_iter = src_edges.lower_bound(src_offset.p());
        // Iterate over all jumps that start in the copied range.
        while ne_tree_const_iterator(jump_iter, src_edges.end())
            && jump_iter.arrow().first < src_offset.wrapping_add(length)
        {
            let old_source = jump_iter.arrow().first;
            let mut old_target = jump_iter.arrow().second;
            let mut new_source = start_pc.wrapping_add(old_source.wrapping_sub(src_offset));
            self.jump_edges.emplace(new_source.p(), old_target.p());
            jump_iter.post_inc(0);
        }
    }

    pub unsafe fn finalize(&self, bc: Bytecode) {
        let size = Bytecodes::size(bc) as i32;
        self.m().pc = self.pc.wrapping_add(size);
    }
}

impl BytecodeGenerator {
    /// Create an assembler. Instructions and relocation information are emitted
    /// into a buffer, with the instructions starting from the beginning and the
    /// relocation information starting from the end of the buffer. See CodeDesc
    /// for a detailed comment on the layout (globals.h).
    ///
    /// The assembler allocates and grows its own buffer, and buffer_size
    /// determines the initial buffer size. The buffer is owned by the assembler
    /// and deallocated upon destruction of the assembler.
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, mode: RegExpMacroAssemblerMode) {
        RegExpMacroAssembler::construct(self, isolate, zone, mode);
        rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter).construct(zone);
        self.m().vptr = Ptr::new(rt::table!(BYTECODE_GENERATOR_VTABLE));
        self.m().base_bytecode_writer.vptr = Ptr::new(rt::table!(BYTECODE_GENERATOR_VTABLE, 1));
        self.m().backtrack = Label::new();
        self.m().advance_current_start = 0;
        self.m().advance_current_offset = 0;
        self.m().advance_current_end = Self::INVALID_PC;
        self.m().isolate = isolate;
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BYTECODE_GENERATOR_VTABLE));
        self.m().base_bytecode_writer.vptr = Ptr::new(rt::table!(BYTECODE_GENERATOR_VTABLE, 1));
        if self.backtrack.is_linked() {
            self.backtrack.unuse();
        }
        rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter).destroy();
        RegExpMacroAssembler::destroy(self);
    }

    pub unsafe fn implementation(&self) -> IrregexpImplementation { IrregexpImplementation::BytecodeImplementation }
}

impl BytecodeWriter {
    pub unsafe fn emit_u16(&self, args: u16, args_2: u16, args_3: u16, args_4: Ptr<Label>) {
        let mut arguments_tuple = make_tuple_with_4_args(args, args_2, args_3, args_4);
        self.emit_bytecode(Bytecode::CheckNotCharacterAfterMinusAnd);
        BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd::for_each_operand_with_index(Ptr::to(
            &mut BytecodeWriterEmitClosureCheckNotCharacterAfterMinusAnd {
                arguments_tuple: arguments_tuple.p(),
                this_: self.p(),
            },
        ));
        self.finalize(Bytecode::CheckNotCharacterAfterMinusAnd);
    }

    pub unsafe fn emit_u32_skip_until_one_of_masked(
        &self,
        args: i32,
        args_2: i32,
        args_3: u32,
        args_4: u32,
        args_5: i32,
        args_6: u32,
        args_7: u32,
        args_8: u32,
        args_9: u32,
        args_10: Ptr<Label>,
        args_11: Ptr<Label>,
        args_12: Ptr<Label>,
    ) {
        let mut arguments_tuple = make_tuple_with_12_args(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
        );
        self.emit_bytecode(Bytecode::SkipUntilOneOfMasked);
        BytecodeOperandsBaseUint32::for_each_operand_with_index(Ptr::to(
            &mut BytecodeWriterEmitClosureSkipUntilOneOfMasked {
                arguments_tuple: arguments_tuple.p(),
                this_: self.p(),
            },
        ));
        self.finalize(Bytecode::SkipUntilOneOfMasked);
    }

    pub unsafe fn emit_byte_array(
        &self,
        args: i32,
        args_2: i32,
        args_3: Handle_2<ByteArray>,
        args_4: i32,
        args_5: Ptr<Label>,
        args_6: i32,
        args_7: u32,
        args_8: u32,
        args_9: i32,
        args_10: i32,
        args_11: i32,
        args_12: u32,
        args_13: u32,
        args_14: Ptr<Label>,
        args_15: u32,
        args_16: u32,
        args_17: Ptr<Label>,
        args_18: u32,
        args_19: u32,
        args_20: Ptr<Label>,
    ) {
        let mut arguments_tuple = make_tuple_with_20_args(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12, args_13,
            args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        );
        self.emit_bytecode(Bytecode::SkipUntilOneOfMasked3);
        BytecodeOperandsBaseBitTable::for_each_operand_with_index(Ptr::to(
            &mut BytecodeWriterEmitClosureSkipUntilOneOfMasked3 {
                arguments_tuple: arguments_tuple.p(),
                this_: self.p(),
            },
        ));
        self.finalize(Bytecode::SkipUntilOneOfMasked3);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosure_2<const BYTECODE: u8, Args0, T = tuple_1_2> {
    pub arguments_tuple: Ptr<T>,
    pub this_: Ptr<BytecodeWriter>,
    pub _of: PhantomData<Args0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosure<const BYTECODE: u8, Args0, Args1, T = TupleI32Label> {
    pub arguments_tuple: Ptr<T>,
    pub this_: Ptr<BytecodeWriter>,
    pub _of: PhantomData<(Args0, Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosureLabel<const BYTECODE: u8, Args0> {
    pub arguments_tuple: Ptr<tuple<Args0, Args0, Ptr<Label>>>,
    pub this_: Ptr<BytecodeWriter>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosure_3<const BYTECODE: u8, Args2> {
    pub arguments_tuple: Ptr<tuple_6<i32, i32, Args2, i32, Ptr<Label>, Ptr<Label>>>,
    pub this_: Ptr<BytecodeWriter>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosureCheckNotCharacterAfterMinusAnd {
    pub arguments_tuple: Ptr<tuple_4<u16, u16, u16, Ptr<Label>>>,
    pub this_: Ptr<BytecodeWriter>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosureSkipUntilOneOfMasked3 {
    pub arguments_tuple: Ptr<TupleI32<i32, Handle_2<ByteArray>, Ptr<Label>>>,
    pub this_: Ptr<BytecodeWriter>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosureU32<const BYTECODE: u8> {
    pub arguments_tuple: Ptr<TupleI32I32Label_2>,
    pub this_: Ptr<BytecodeWriter>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosure_4<const BYTECODE: u8> {
    pub arguments_tuple: Ptr<tuple_0>,
    pub this_: Ptr<BytecodeWriter>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosureSkipUntilOneOfMasked {
    pub arguments_tuple: Ptr<TupleI32I32U32>,
    pub this_: Ptr<BytecodeWriter>,
}

impl<const BYTECODE: u8, Args0: Copy, T: Copy> BytecodeWriterEmitClosure_2<BYTECODE, Args0, T> {
    #[inline]
    pub unsafe fn call<const N: i32, const M: u8, U: Copy>(&self)
    where
        Ptr<T>: GetStr<Args0>,
        BytecodeWriter: EmitOperand<Args0, M, U>,
    {
        let offset: i32 = N;
        let value = *<Ptr<T> as GetStr<Args0>>::get(self.arguments_tuple);
        <BytecodeWriter as EmitOperand<Args0, M, U>>::emit_operand(&self.this_, value, offset);
    }
}

impl<const BYTECODE: u8, Args0: Copy, Args1: Copy, T: Copy> BytecodeWriterEmitClosure<BYTECODE, Args0, Args1, T> {
    #[inline]
    pub unsafe fn call<const INDEX: usize, const N: i32, U: Copy, const M: u8, V: Copy>(&self)
    where
        Ptr<T>: Get<U, INDEX, Args0, Args1>,
        BytecodeWriter: EmitOperand<U, M, V>,
    {
        let offset: i32 = N;
        let value = *<Ptr<T> as Get<U, INDEX, Args0, Args1>>::get(self.arguments_tuple);
        <BytecodeWriter as EmitOperand<U, M, V>>::emit_operand(&self.this_, value, offset);
    }
}

impl<const BYTECODE: u8, Args2: Copy> BytecodeWriterEmitClosure_3<BYTECODE, Args2> {
    #[inline]
    pub unsafe fn call<const INDEX: usize, const N: i32, T: Copy, const M: u8, U: Copy>(&self)
    where
        Ptr<tuple_6<i32, i32, Args2, i32, Ptr<Label>, Ptr<Label>>>: GetI32_3<T, INDEX>,
        BytecodeWriter: EmitOperand<T, M, U>,
    {
        let offset: i32 = N;
        let value = *<Ptr<tuple_6<i32, i32, Args2, i32, Ptr<Label>, Ptr<Label>>> as GetI32_3<T, INDEX>>::get(
            self.arguments_tuple,
        );
        <BytecodeWriter as EmitOperand<T, M, U>>::emit_operand(&self.this_, value, offset);
    }
}

impl BytecodeWriterEmitClosureSkipUntilOneOfMasked {
    #[inline]
    pub unsafe fn call<const INDEX: usize, const N: i32, T: Copy, const M: u8, U: Copy>(&self)
    where
        Ptr<TupleI32I32U32>: GetI32<T, INDEX>,
        BytecodeWriter: EmitOperand<T, M, U>,
    {
        let offset: i32 = N;
        let value = *<Ptr<TupleI32I32U32> as GetI32<T, INDEX>>::get(self.arguments_tuple);
        <BytecodeWriter as EmitOperand<T, M, U>>::emit_operand(&self.this_, value, offset);
    }
}

impl<const BYTECODE: u8> BytecodeWriterEmitClosureU32<BYTECODE> {
    #[inline]
    pub unsafe fn call<const INDEX: usize, const N: i32, T: Copy, const M: u8, U: Copy>(&self)
    where
        Ptr<TupleI32I32Label_2>: GetI32_2<T, INDEX>,
        BytecodeWriter: EmitOperand<T, M, U>,
    {
        let offset: i32 = N;
        let value = *<Ptr<TupleI32I32Label_2> as GetI32_2<T, INDEX>>::get(self.arguments_tuple);
        <BytecodeWriter as EmitOperand<T, M, U>>::emit_operand(&self.this_, value, offset);
    }
}

impl BytecodeWriterEmitClosureSkipUntilOneOfMasked3 {
    #[inline]
    pub unsafe fn call_bc0_advance_by(&self) {
        let offset: i32 = 4;
        let value = *get_mut_i32_1_i32(self.arguments_tuple);
        self.this_.emit_operand::<{ BytecodeOperandType::Offset as u8 }, _, i16>(value, offset);
    }

    #[inline]
    pub unsafe fn call_bc0_cp_offset(&self) {
        let offset: i32 = 2;
        let value = *get_mut_i32_0_i32_3(self.arguments_tuple);
        self.this_.emit_operand::<{ BytecodeOperandType::Offset as u8 }, _, i16>(value, offset);
    }

    #[inline]
    pub unsafe fn call<const INDEX: usize, const N: i32, T: Copy, const M: usize, const K: u8, U: Copy>(&self)
    where
        BytecodeWriter: EmitOperand<T, K, U>,
    {
        let offset: i32 = N;
        let value = *get_mut_i32::<INDEX, T, M>(self.arguments_tuple);
        <BytecodeWriter as EmitOperand<T, K, U>>::emit_operand(&self.this_, value, offset);
    }
}

impl<const BYTECODE: u8, Args0: Copy> BytecodeWriterEmitClosureLabel<BYTECODE, Args0> {
    #[inline]
    pub unsafe fn call<const INDEX: usize, const N: i32, T: Copy, const M: u8, U: Copy>(&self)
    where
        Ptr<tuple<Args0, Args0, Ptr<Label>>>: GetI8<T, INDEX, Args0, Args0, Ptr<Label>>,
        BytecodeWriter: EmitOperand<T, M, U>,
    {
        let offset: i32 = N;
        let value = *<Ptr<tuple<Args0, Args0, Ptr<Label>>> as GetI8<T, INDEX, Args0, Args0, Ptr<Label>>>::get(
            self.arguments_tuple,
        );
        <BytecodeWriter as EmitOperand<T, M, U>>::emit_operand(&self.this_, value, offset);
    }
}

impl BytecodeWriterEmitClosureCheckNotCharacterAfterMinusAnd {
    #[inline]
    pub unsafe fn call_character(&self) {
        let offset: i32 = 2;
        let value = *get_mut_0_tuple(self.arguments_tuple);
        self.this_.emit_operand::<{ BytecodeOperandType::Char as u8 }, _, u16>(value, offset);
    }

    #[inline]
    pub unsafe fn call_mask(&self) {
        let offset: i32 = 6;
        let value = *get_mut_2_tuple(self.arguments_tuple);
        self.this_.emit_operand::<{ BytecodeOperandType::Char as u8 }, _, u16>(value, offset);
    }

    #[inline]
    pub unsafe fn call_minus(&self) {
        let offset: i32 = 4;
        let value = *get_mut_1_tuple(self.arguments_tuple);
        self.this_.emit_operand::<{ BytecodeOperandType::Char as u8 }, _, u16>(value, offset);
    }

    #[inline]
    pub unsafe fn call_on_not_equal(&self) {
        let offset: i32 = 8;
        let value = *get_mut_3_tuple(self.arguments_tuple);
        self.this_.emit_operand_label(value, offset);
    }
}

pub type BytecodeWriterEmitClosureCheckNotCharacter =
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotCharacter as u8 }, u32, Ptr<Label>, TupleU32<Ptr<Label>>>;

pub type BytecodeWriterEmitClosureCheck4Chars =
    BytecodeWriterEmitClosure<{ Bytecode::Check4Chars as u8 }, u32, Ptr<Label>, TupleU32<Ptr<Label>>>;

pub type BytecodeWriterEmitClosureCheckNot4Chars =
    BytecodeWriterEmitClosure<{ Bytecode::CheckNot4Chars as u8 }, u32, Ptr<Label>, TupleU32<Ptr<Label>>>;

pub type BytecodeWriterEmitClosureCheckCharacter =
    BytecodeWriterEmitClosure<{ Bytecode::CheckCharacter as u8 }, u32, Ptr<Label>, TupleU32<Ptr<Label>>>;

pub type BytecodeWriterEmitClosureCheckBitInTable = BytecodeWriterEmitClosure<
    { Bytecode::CheckBitInTable as u8 },
    Ptr<Label>,
    Handle_2<ByteArray>,
    TupleLabelByteArray,
>;

pub trait EmitOperand<T, const OPERAND_TYPE: u8, U>: Sized {
    unsafe fn emit_operand(&self, value: T, offset: i32);
}

pub trait GetI8<T, const IP: usize, _Tp0, _Tp1, _Tp2>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

pub trait Get<T, const IP: usize, _Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

pub trait GetStr<_Tp0>: Sized {
    unsafe fn get(__t: Self) -> Ptr<_Tp0>;
}

pub trait GetI32_3<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

pub trait GetI32<T, const IP: usize>: Sized {
    unsafe fn get(__t: Ptr<TupleI32I32U32>) -> Ptr<T>;
}

pub trait GetI32_2<T, const IP: usize>: Sized {
    unsafe fn get(__t: Ptr<TupleI32I32Label_2>) -> Ptr<T>;
}

impl BytecodeWriter {
    // DCHECK_GE(value, Traits::MIN_VALUE);
    // DCHECK_LE(value, Traits::MAX_VALUE);
    pub unsafe fn get_checked_basic_operand_value_char(&self, value: u32) -> u16 { value as u16 }

    // DCHECK_GE(value, Traits::MIN_VALUE);
    // DCHECK_LE(value, Traits::MAX_VALUE);
    pub unsafe fn get_checked_basic_operand_value_register(&self, value: i32) -> u16 { value as u16 }

    // DCHECK_GE(value, Traits::MIN_VALUE);
    // DCHECK_LE(value, Traits::MAX_VALUE);
    pub unsafe fn get_checked_basic_operand_value_stack_check_flag(&self, value: StackCheckFlag) -> u8 { value as u8 }
}

impl<const N: u8> GetCheckedBasicOperandValue<i32, i32, N> for BytecodeWriter {
    #[inline(always)]
    unsafe fn get_checked_basic_operand_value(&self, value: i32) -> i32 {
        BytecodeWriter::get_checked_basic_operand_value::<i32>(self, value)
    }
}

impl<const N: u8> GetCheckedBasicOperandValue<u16, u16, N> for BytecodeWriter {
    #[inline(always)]
    unsafe fn get_checked_basic_operand_value(&self, value: u16) -> u16 {
        BytecodeWriter::get_checked_basic_operand_value::<u16>(self, value)
    }
}

impl<const N: u8> GetCheckedBasicOperandValue<i16, i16, N> for BytecodeWriter {
    #[inline(always)]
    unsafe fn get_checked_basic_operand_value(&self, value: i16) -> i16 {
        BytecodeWriter::get_checked_basic_operand_value::<i16>(self, value)
    }
}

impl<const N: u8> GetCheckedBasicOperandValue<u32, u32, N> for BytecodeWriter {
    #[inline(always)]
    unsafe fn get_checked_basic_operand_value(&self, value: u32) -> u32 {
        BytecodeWriter::get_checked_basic_operand_value::<u32>(self, value)
    }
}

rt::forward!(BytecodeWriter as GetCheckedBasicOperandValue<StandardCharacterSet, i8, { BytecodeOperandType::StandardCharacterSet as u8 }>: get_checked_basic_operand_value(&self, value: StandardCharacterSet) -> i8 = Self::get_checked_basic_operand_value::<StandardCharacterSet>);
rt::forward!(BytecodeWriter as GetCheckedBasicOperandValue<u32, u16, { BytecodeOperandType::Char as u8 }>: get_checked_basic_operand_value(&self, value: u32) -> u16 = Self::get_checked_basic_operand_value_char);

impl<const N: u8> GetCheckedBasicOperandValue<i32, i16, N> for BytecodeWriter {
    #[inline(always)]
    unsafe fn get_checked_basic_operand_value(&self, value: i32) -> i16 {
        BytecodeWriter::get_checked_basic_operand_value_i32(self, value)
    }
}

rt::forward!(BytecodeWriter as GetCheckedBasicOperandValue<i32, u16, { BytecodeOperandType::Register as u8 }>: get_checked_basic_operand_value(&self, value: i32) -> u16 = Self::get_checked_basic_operand_value_register);

pub trait GetCheckedBasicOperandValue<T, U, const OPERAND_TYPE: u8>: Sized {
    unsafe fn get_checked_basic_operand_value(&self, value: T) -> U;
}

impl BytecodeWriter {
    pub unsafe fn emit_operand_jump_target(&self, value: u32, offset: i32) {
        self.jump_edges.emplace_i32_i32(Ptr::to(&mut self.pc.wrapping_add(offset)), Ptr::to(&mut (value as i32)));
        self.emit_with_value(self.get_checked_basic_operand_value(value), offset);
    }

    pub unsafe fn emit_operand_stack_check_flag(&self, value: StackCheckFlag, offset: i32) {
        self.emit_with_value_u8(self.get_checked_basic_operand_value_stack_check_flag(value), offset);
    }
}

impl<const N: u8, T: Copy> EmitOperand<i32, N, T> for BytecodeWriter
where
    Self: GetCheckedBasicOperandValue<i32, T, N>,
{
    #[inline(always)]
    unsafe fn emit_operand(&self, value: i32, offset: i32) {
        BytecodeWriter::emit_operand::<N, i32, T>(self, value, offset)
    }
}

impl<const N: u8, T: Copy> EmitOperand<u32, N, T> for BytecodeWriter
where
    Self: GetCheckedBasicOperandValue<u32, T, N>,
{
    #[inline(always)]
    unsafe fn emit_operand(&self, value: u32, offset: i32) {
        BytecodeWriter::emit_operand::<N, u32, T>(self, value, offset)
    }
}

impl<const N: u8> EmitOperand<u16, N, ()> for BytecodeWriter {
    #[inline(always)]
    unsafe fn emit_operand(&self, value: u16, offset: i32) {
        BytecodeWriter::emit_operand::<N, u16, u16>(self, value, offset)
    }
}

impl<const N: u8> EmitOperand<i16, N, ()> for BytecodeWriter {
    #[inline(always)]
    unsafe fn emit_operand(&self, value: i16, offset: i32) {
        BytecodeWriter::emit_operand::<N, i16, i16>(self, value, offset)
    }
}

rt::forward!(BytecodeWriter as EmitOperand<StandardCharacterSet, { BytecodeOperandType::StandardCharacterSet as u8 }, ()>: emit_operand(&self, value: StandardCharacterSet, offset: i32) = Self::emit_operand::<{ BytecodeOperandType::StandardCharacterSet as u8 }, StandardCharacterSet, i8>);
rt::forward!(BytecodeWriter as EmitOperand<StackCheckFlag, { BytecodeOperandType::StackCheckFlag as u8 }, ()>: emit_operand(&self, value: StackCheckFlag, offset: i32) = Self::emit_operand_stack_check_flag);

impl BytecodeWriter {
    pub unsafe fn patch_jump(&self, target: i32, absolute_offset: i32) {
        // DCHECK(jump_edges.contains(absolute_offset));
        self.overwrite_value(target as u32, absolute_offset);
        *self.jump_edges.index_copy(absolute_offset.p()).m() = target;
    }

    pub unsafe fn emit_operand_label(&self, label: Ptr<Label>, offset: i32) {
        rt::dcheck!(!label.is_null());
        let current_pc = self.pc.wrapping_add(offset);
        let mut pos: i32 = 0;
        if label.is_bound() {
            pos = label.pos();
            self.jump_edges.emplace(current_pc.p(), pos.p());
        } else {
            if label.is_linked() {
                pos = label.pos();
            }
            label.link_to(current_pc, LabelDistance::Far);
        }
        self.emit_with_value(pos as u32, offset);
    }
}

rt::forward!(BytecodeWriter as EmitOperand<Ptr<Label>, { BytecodeOperandType::JumpTarget as u8 }, ()>: emit_operand(&self, label: Ptr<Label>, offset: i32) = Self::emit_operand_label);

impl BytecodeWriter {
    pub unsafe fn emit_operand_byte_array(&self, table: Handle_2<ByteArray>, offset: i32) {
        let mut i: i32 = 0;
        while i < RegExpMacroAssembler::TABLE_SIZE {
            let mut byte: u8 = 0;
            for j in 0..BITS_PER_BYTE {
                if table.get(i + j) != 0 {
                    byte |= (1i32 << j) as u8;
                }
            }
            self.emit_with_value_u8(byte, offset.wrapping_add(i / BITS_PER_BYTE));
            i += BITS_PER_BYTE;
        }
    }
}

rt::forward!(BytecodeWriter as EmitOperand<Handle_2<ByteArray>, { BytecodeOperandType::BitTable as u8 }, ()>: emit_operand(&self, table: Handle_2<ByteArray>, offset: i32) = Self::emit_operand_byte_array);

impl BytecodeWriter {
    pub unsafe fn emit_operand_str(&self, src: Ptr<u8>, offset: i32) {
        // The emitted table operand is 16 bytes long.
        const { assert!(RegExpMacroAssembler::TABLE_SIZE / BITS_PER_BYTE == 16) };
        let cursor = src.cast::<u32>();
        for i in 0..WORD_COUNT {
            self.emit_with_value(*cursor.offset(i as isize), offset.wrapping_add(i * INT32_SIZE));
        }
    }
}

pub const WORD_COUNT: i32 = RegExpMacroAssembler::TABLE_SIZE / (BITS_PER_BYTE * INT32_SIZE);

impl BytecodeGenerator {
    pub unsafe fn emit_4<const BYTECODE: u8, Args0: Copy, T: Copy, const N: u8, const M: i32, U: Copy, const K: i32>(
        &self,
        args: Args0,
        args_2: Ptr<Label>,
    ) where
        T: New<Args0, Ptr<Label>, Ptr<Args0>, Ptr<Ptr<Label>>>,
        Ptr<T>: Get<Args0, 0, Args0, Ptr<Label>> + Get<Ptr<Label>, 1, Args0, Ptr<Label>>,
        BytecodeWriter: EmitOperand<Args0, N, U>,
    {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label =
            BytecodeGeneratorEmitClosure_2::<BYTECODE, Args0, Ptr<Label>> { this_: self.p(), _of: PhantomData };
        BytecodeWriter::emit::<BYTECODE, Args0, Ptr<Label>, T, N, { BytecodeOperandType::JumpTarget as u8 }, M, U, K, ()>(
            &rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter),
            fix_label.call(args),
            fix_label.call_label(args_2),
        );
    }

    pub unsafe fn emit<const BYTECODE: u8, Args0: Copy, T: Copy, const N: u8, const M: i32, U: Copy>(&self, args: Args0)
    where
        T: NewWithScopesClosure<Args0, Ptr<Args0>>,
        Ptr<T>: GetStr<Args0>,
        BytecodeWriter: EmitOperand<Args0, N, U>,
        BytecodeGeneratorEmitClosure<BYTECODE, Args0>: Call<Args0>,
    {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label = BytecodeGeneratorEmitClosure::<BYTECODE, Args0> { this_: self.p(), _of: PhantomData };
        rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter).emit_3::<BYTECODE, Args0, T, N, M, U>(
            <BytecodeGeneratorEmitClosure<BYTECODE, Args0> as Call<Args0>>::call(&fix_label, args),
        );
    }

    pub unsafe fn emit_i32<const BYTECODE: u8, Args1: Copy, T: Copy, const N: u8, U: Copy>(
        &self,
        args: i32,
        args_2: Args1,
    ) where
        T: New<i32, Args1, Ptr<i32>, Ptr<Args1>>,
        Ptr<T>: Get<i32, 0, i32, Args1> + Get<Args1, 1, i32, Args1>,
        BytecodeWriter: EmitOperand<Args1, N, U>,
    {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label = BytecodeGeneratorEmitClosure_2::<BYTECODE, i32, Args1> { this_: self.p(), _of: PhantomData };
        BytecodeWriter::emit::<BYTECODE, i32, Args1, T, { BytecodeOperandType::Register as u8 }, N, 2, u16, 4, U>(
            &rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter),
            fix_label.call(args),
            fix_label.call(args_2),
        );
    }

    pub unsafe fn emit_label<
        const BYTECODE: u8,
        Args0: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
        T: Copy,
        const L: i32,
        U: Copy,
        const N2: i32,
    >(
        &self,
        args: Args0,
        args_2: Args0,
        args_3: Ptr<Label>,
    ) where
        BytecodeWriter: EmitOperand<Args0, N, T> + EmitOperand<Args0, M, U>,
    {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label = BytecodeGeneratorEmitClosureLabel::<BYTECODE, Args0> { this_: self.p(), _of: PhantomData };
        rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter)
            .emit_label::<BYTECODE, Args0, N, M, K, T, L, U, N2>(
                fix_label.call(args),
                fix_label.call(args_2),
                fix_label.call_label(args_3),
            );
    }

    pub unsafe fn emit_2<const BYTECODE: u8>(&self) {
        // Converts nullptr labels into our internal backtrack label.
        rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter).emit_2::<BYTECODE>();
    }

    pub unsafe fn emit_3<
        const BYTECODE: u8,
        Args2: Copy,
        const N: u8,
        const M: i32,
        T: Copy,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        &self,
        args: i32,
        args_2: i32,
        args_3: Args2,
        args_4: i32,
        args_5: Ptr<Label>,
        args_6: Ptr<Label>,
    ) where
        BytecodeWriter: EmitOperand<Args2, N, T>,
    {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label = BytecodeGeneratorEmitClosure_3::<BYTECODE, Args2> { this_: self.p(), _of: PhantomData };
        rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter).emit_4::<BYTECODE, Args2, N, M, T, K, L, N2>(
            fix_label.call(args),
            fix_label.call(args_2),
            fix_label.call(args_3),
            fix_label.call(args_4),
            fix_label.call_label(args_5),
            fix_label.call_label(args_6),
        );
    }

    pub unsafe fn emit_u32<const BYTECODE: u8, const N: u8, T: Copy>(
        &self,
        args: i32,
        args_2: i32,
        args_3: u32,
        args_4: u32,
        args_5: i32,
        args_6: Ptr<Label>,
        args_7: Ptr<Label>,
    ) where
        BytecodeWriter: GetCheckedBasicOperandValue<u32, T, N>,
    {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label = BytecodeGeneratorEmitClosureU32::<BYTECODE> { this_: self.p() };
        rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter).emit_u32::<BYTECODE, N, T>(
            fix_label.call(args),
            fix_label.call(args_2),
            fix_label.call(args_3),
            fix_label.call(args_4),
            fix_label.call(args_5),
            fix_label.call_label(args_6),
            fix_label.call_label(args_7),
        );
    }

    pub unsafe fn emit_label_check_bit_in_table(&self, args: Ptr<Label>, args_2: Handle_2<ByteArray>) {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label =
            BytecodeGeneratorEmitClosure_2::<{ Bytecode::CheckBitInTable as u8 }, Ptr<Label>, Handle_2<ByteArray>> {
                this_: self.p(),
                _of: PhantomData,
            };
        rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter).emit::<{ Bytecode::CheckBitInTable as u8 }, _, _, TupleLabelByteArray, { BytecodeOperandType::JumpTarget as u8 }, { BytecodeOperandType::BitTable as u8 }, 4, (), 8, ()>(fix_label.call_label(args), fix_label.call(args_2));
    }

    pub unsafe fn emit_u16(&self, args: u16, args_2: u16, args_3: u16, args_4: Ptr<Label>) {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label = BytecodeGeneratorEmitClosureU16 { this_: self.p() };
        rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter).emit_u16(
            fix_label.call_u16(args),
            fix_label.call_u16(args_2),
            fix_label.call_u16(args_3),
            fix_label.call_label(args_4),
        );
    }

    pub unsafe fn emit_u32_skip_until_one_of_masked(
        &self,
        args: i32,
        args_2: i32,
        args_3: u32,
        args_4: u32,
        args_5: i32,
        args_6: u32,
        args_7: u32,
        args_8: u32,
        args_9: u32,
        args_10: Ptr<Label>,
        args_11: Ptr<Label>,
        args_12: Ptr<Label>,
    ) {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label = BytecodeGeneratorEmitClosureU32SkipUntilOneOfMasked { this_: self.p() };
        rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter).emit_u32_skip_until_one_of_masked(
            fix_label.call(args),
            fix_label.call(args_2),
            fix_label.call(args_3),
            fix_label.call(args_4),
            fix_label.call(args_5),
            fix_label.call(args_6),
            fix_label.call(args_7),
            fix_label.call(args_8),
            fix_label.call(args_9),
            fix_label.call_label(args_10),
            fix_label.call_label(args_11),
            fix_label.call_label(args_12),
        );
    }

    pub unsafe fn emit_byte_array(
        &self,
        args: i32,
        args_2: i32,
        args_3: Handle_2<ByteArray>,
        args_4: i32,
        args_5: Ptr<Label>,
        args_6: i32,
        args_7: u32,
        args_8: u32,
        args_9: i32,
        args_10: i32,
        args_11: i32,
        args_12: u32,
        args_13: u32,
        args_14: Ptr<Label>,
        args_15: u32,
        args_16: u32,
        args_17: Ptr<Label>,
        args_18: u32,
        args_19: u32,
        args_20: Ptr<Label>,
    ) {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label = BytecodeGeneratorEmitClosureByteArray { this_: self.p() };
        rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter).emit_byte_array(
            fix_label.call(args),
            fix_label.call(args_2),
            fix_label.call(args_3),
            fix_label.call(args_4),
            fix_label.call_label(args_5),
            fix_label.call(args_6),
            fix_label.call(args_7),
            fix_label.call(args_8),
            fix_label.call(args_9),
            fix_label.call(args_10),
            fix_label.call(args_11),
            fix_label.call(args_12),
            fix_label.call(args_13),
            fix_label.call_label(args_14),
            fix_label.call(args_15),
            fix_label.call(args_16),
            fix_label.call_label(args_17),
            fix_label.call(args_18),
            fix_label.call(args_19),
            fix_label.call_label(args_20),
        );
    }
}

pub trait Call<Args0>: Sized {
    unsafe fn call(&self, arg: Args0) -> Args0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorEmitClosure_2<const BYTECODE: u8, Args0, Args1> {
    pub this_: Ptr<BytecodeGenerator>,
    pub _of: PhantomData<(Args0, Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorEmitClosureLabel<const BYTECODE: u8, Args0> {
    pub this_: Ptr<BytecodeGenerator>,
    pub _of: PhantomData<Args0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorEmitClosure_3<const BYTECODE: u8, Args2> {
    pub this_: Ptr<BytecodeGenerator>,
    pub _of: PhantomData<Args2>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorEmitClosure<const BYTECODE: u8, Args0> {
    pub this_: Ptr<BytecodeGenerator>,
    pub _of: PhantomData<Args0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorEmitClosureU32<const BYTECODE: u8> {
    pub this_: Ptr<BytecodeGenerator>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorEmitClosureByteArray {
    pub this_: Ptr<BytecodeGenerator>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorEmitClosureU32SkipUntilOneOfMasked {
    pub this_: Ptr<BytecodeGenerator>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorEmitClosureU16 {
    pub this_: Ptr<BytecodeGenerator>,
}

impl<const BYTECODE: u8> BytecodeGeneratorEmitClosure<BYTECODE, i32> {
    #[inline]
    pub unsafe fn call(&self, arg: i32) -> i32 { arg }
}

impl<const BYTECODE: u8, Args0: Copy, Args1: Copy> BytecodeGeneratorEmitClosure_2<BYTECODE, Args0, Args1> {
    #[inline]
    pub unsafe fn call<arg_auto: Copy>(&self, arg: arg_auto) -> arg_auto { arg }

    #[inline]
    pub unsafe fn call_label(&self, arg: Ptr<Label>) -> Ptr<Label> {
        let l = arg;
        if !l.is_null() { l } else { self.this_.backtrack.p() }
    }
}

impl<const BYTECODE: u8, Args2: Copy> BytecodeGeneratorEmitClosure_3<BYTECODE, Args2> {
    #[inline]
    pub unsafe fn call<arg_auto: Copy>(&self, arg: arg_auto) -> arg_auto { arg }

    #[inline]
    pub unsafe fn call_label(&self, arg: Ptr<Label>) -> Ptr<Label> {
        let l = arg;
        if !l.is_null() { l } else { self.this_.backtrack.p() }
    }
}

impl BytecodeGeneratorEmitClosureU32SkipUntilOneOfMasked {
    #[inline]
    pub unsafe fn call<arg_auto: Copy>(&self, arg: arg_auto) -> arg_auto { arg }

    #[inline]
    pub unsafe fn call_label(&self, arg: Ptr<Label>) -> Ptr<Label> {
        let l = arg;
        if !l.is_null() { l } else { self.this_.backtrack.p() }
    }
}

impl<const BYTECODE: u8> BytecodeGeneratorEmitClosureU32<BYTECODE> {
    #[inline]
    pub unsafe fn call<arg_auto: Copy>(&self, arg: arg_auto) -> arg_auto { arg }

    #[inline]
    pub unsafe fn call_label(&self, arg: Ptr<Label>) -> Ptr<Label> {
        let l = arg;
        if !l.is_null() { l } else { self.this_.backtrack.p() }
    }
}

impl BytecodeGeneratorEmitClosureByteArray {
    #[inline]
    pub unsafe fn call<arg_auto: Copy>(&self, arg: arg_auto) -> arg_auto { arg }

    #[inline]
    pub unsafe fn call_label(&self, arg: Ptr<Label>) -> Ptr<Label> {
        let l = arg;
        if !l.is_null() { l } else { self.this_.backtrack.p() }
    }
}

impl<const BYTECODE: u8, Args0: Copy> BytecodeGeneratorEmitClosureLabel<BYTECODE, Args0> {
    #[inline]
    pub unsafe fn call(&self, arg: Args0) -> Args0 { arg }

    #[inline]
    pub unsafe fn call_label(&self, arg: Ptr<Label>) -> Ptr<Label> {
        let l = arg;
        if !l.is_null() { l } else { self.this_.backtrack.p() }
    }
}

impl BytecodeGeneratorEmitClosureU16 {
    #[inline]
    pub unsafe fn call_u16(&self, arg: u16) -> u16 { arg }

    #[inline]
    pub unsafe fn call_label(&self, arg: Ptr<Label>) -> Ptr<Label> {
        let l = arg;
        if !l.is_null() { l } else { self.this_.backtrack.p() }
    }
}

impl<const BYTECODE: u8> BytecodeGeneratorEmitClosure<BYTECODE, Ptr<Label>> {
    #[inline]
    pub unsafe fn call(&self, arg: Ptr<Label>) -> Ptr<Label> {
        let l = arg;
        if !l.is_null() { l } else { self.this_.backtrack.p() }
    }
}

impl<const BYTECODE: u8> Call<i32> for BytecodeGeneratorEmitClosure<BYTECODE, i32> {
    #[inline(always)]
    unsafe fn call(&self, arg: i32) -> i32 { BytecodeGeneratorEmitClosure::<BYTECODE, i32>::call(self, arg) }
}

impl<const BYTECODE: u8> Call<Ptr<Label>> for BytecodeGeneratorEmitClosure<BYTECODE, Ptr<Label>> {
    #[inline(always)]
    unsafe fn call(&self, arg: Ptr<Label>) -> Ptr<Label> {
        BytecodeGeneratorEmitClosure::<BYTECODE, Ptr<Label>>::call(self, arg)
    }
}

impl BytecodeGenerator {
    pub unsafe fn bind(&self, l: Ptr<Label>) {
        self.m().advance_current_end = Self::INVALID_PC;
        rt::dcheck!(!l.is_bound());
        if l.is_linked() {
            let mut pos = l.pos();
            while pos != 0 {
                let mut fixup = pos;
                pos = *self.base_bytecode_writer.buffer.data_mut().offset(fixup as isize).cast::<i32>();
                rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter)
                    .overwrite_value(self.base_bytecode_writer.pc as u32, fixup);
                rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter)
                    .jump_edges_mut()
                    .emplace(fixup.p(), self.base_bytecode_writer.pc.p());
            }
        }
        l.bind_to(self.base_bytecode_writer.pc);
    }

    pub unsafe fn pop_register(&self, register_index: i32) {
        self.emit::<{ Bytecode::PopRegister as u8 }, _, tuple_1_2, { BytecodeOperandType::Register as u8 }, 2, u16>(
            register_index,
        );
    }

    pub unsafe fn push_register(&self, register_index: i32, check_stack_limit: StackCheckFlag) {
        self.emit_i32::<{ Bytecode::PushRegister as u8 }, _, TupleI32StackCheckFlag, _, _>(
            register_index,
            check_stack_limit,
        );
    }

    pub unsafe fn write_current_position_to_register(&self, register_index: i32, cp_offset: i32) {
        self.emit_i32::<{ Bytecode::WriteCurrentPositionToRegister as u8 }, _, TupleI32I32, { BytecodeOperandType::Offset as u8 }, i16>(register_index, cp_offset);
    }

    pub unsafe fn clear_registers(&self, reg_from: i32, reg_to: i32) {
        rt::dcheck!(reg_from <= reg_to);
        self.emit_i32::<{ Bytecode::ClearRegisters as u8 }, _, TupleI32I32, { BytecodeOperandType::Register as u8 }, u16>(reg_from, reg_to);
    }

    pub unsafe fn read_current_position_from_register(&self, register_index: i32) {
        self.emit::<{ Bytecode::ReadCurrentPositionFromRegister as u8 }, _, tuple_1_2, { BytecodeOperandType::Register as u8 }, 2, u16>(register_index);
    }

    pub unsafe fn write_stack_pointer_to_register(&self, register_index: i32) {
        self.emit::<{ Bytecode::WriteStackPointerToRegister as u8 }, _, tuple_1_2, { BytecodeOperandType::Register as u8 }, 2, u16>(register_index);
    }

    pub unsafe fn read_stack_pointer_from_register(&self, register_index: i32) {
        self.emit::<{ Bytecode::ReadStackPointerFromRegister as u8 }, _, tuple_1_2, { BytecodeOperandType::Register as u8 }, 2, u16>(register_index);
    }

    pub unsafe fn set_current_position_from_end(&self, by: i32) {
        self.emit::<{ Bytecode::SetCurrentPositionFromEnd as u8 }, _, tuple_1_2, { BytecodeOperandType::Offset as u8 }, 2, i16>(by);
    }

    pub unsafe fn set_register(&self, register_index: i32, to: i32) {
        self.emit_i32::<{ Bytecode::SetRegister as u8 }, _, TupleI32I32, { BytecodeOperandType::Int32 as u8 }, i32>(
            register_index,
            to,
        );
    }

    /// r[reg] += by.
    pub unsafe fn advance_register(&self, register_index: i32, by: i32) {
        self.emit_i32::<{ Bytecode::AdvanceRegister as u8 }, _, TupleI32I32, { BytecodeOperandType::Offset as u8 }, i16>(register_index, by);
    }

    pub unsafe fn pop_current_position(&self) { self.emit_2::<{ Bytecode::PopCurrentPosition as u8 }>(); }

    pub unsafe fn push_current_position(&self) { self.emit_2::<{ Bytecode::PushCurrentPosition as u8 }>(); }

    pub unsafe fn backtrack(&self) {
        let error_code =
            if self.can_fallback() { IrregexpResult::RE_FALLBACK_TO_EXPERIMENTAL } else { IrregexpResult::RE_FAILURE }
                as i32;
        self.emit::<{ Bytecode::Backtrack as u8 }, _, tuple_1_2, { BytecodeOperandType::Int16 as u8 }, 2, i16>(
            error_code,
        );
    }

    pub unsafe fn go_to(&self, label: Ptr<Label>) {
        if self.advance_current_end == self.base_bytecode_writer.pc {
            // Fuse the preceding advance_current_position into AdvanceCpAndGoto.
            rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter).reset_pc(self.advance_current_start);
            self.emit_4::<{ Bytecode::AdvanceCpAndGoto as u8 }, _, TupleI32Label, { BytecodeOperandType::Offset as u8 }, 2, i16, 4>(self.advance_current_offset, label);
            self.m().advance_current_end = Self::INVALID_PC;
        } else {
            self.emit::<{ Bytecode::GoTo as u8 }, _, tuple_1<Ptr<Label>>, _, 4, _>(label);
        }
    }

    pub unsafe fn push_backtrack(&self, label: Ptr<Label>) {
        self.emit::<{ Bytecode::PushBacktrack as u8 }, _, tuple_1<Ptr<Label>>, _, 4, _>(label);
    }

    pub unsafe fn succeed(&self) -> bool {
        self.emit_2::<{ Bytecode::Succeed as u8 }>();
        // Restart matching for global regexp not supported.
        false
    }

    pub unsafe fn fail(&self) { self.emit_2::<{ Bytecode::Fail as u8 }>(); }

    /// Signed cp change.
    pub unsafe fn advance_current_position(&self, by: i32) {
        self.m().advance_current_start = self.base_bytecode_writer.pc;
        self.m().advance_current_offset = by;
        self.emit::<{ Bytecode::AdvanceCurrentPosition as u8 }, _, tuple_1_2, { BytecodeOperandType::Offset as u8 }, 2, i16>(by);
        self.m().advance_current_end = self.base_bytecode_writer.pc;
    }

    pub unsafe fn check_fixed_length_loop(&self, on_tos_equals_current_position: Ptr<Label>) {
        self.emit::<{ Bytecode::CheckFixedLengthLoop as u8 }, _, tuple_1<Ptr<Label>>, _, 4, _>(
            on_tos_equals_current_position,
        );
    }

    pub unsafe fn check_position(&self, cp_offset: i32, on_outside_input: Ptr<Label>) {
        self.emit_4::<{ Bytecode::CheckPosition as u8 }, _, TupleI32Label, { BytecodeOperandType::Offset as u8 }, 2, i16, 4>(cp_offset, on_outside_input);
    }

    pub unsafe fn check_special_class_ranges(&self, type_: StandardCharacterSet, on_no_match: Ptr<Label>) {
        rt::dcheck!(RegExpMacroAssembler::can_optimize_special_class_ranges(self, type_));
        self.emit_4::<{ Bytecode::CheckSpecialClassRanges as u8 }, _, TupleStandardCharacterSetLabel, _, 1, _, 4>(
            type_,
            on_no_match,
        );
    }

    pub unsafe fn load_current_character_impl(
        &self,
        cp_offset: i32,
        on_failure: Ptr<Label>,
        check_bounds: bool,
        characters: i32,
        bounds_check_offset: i32,
    ) {
        check!(
            is_in_range(cp_offset, RegExpMacroAssembler::MIN_CP_OFFSET, RegExpMacroAssembler::MAX_CP_OFFSET),
            c"base::IsInRange(cp_offset, kMinCPOffset, kMaxCPOffset)"
        );
        if check_bounds {
            rt::dcheck!(cp_offset <= bounds_check_offset);
            if characters == 4 {
                self.emit_label::<{ Bytecode::Load4CurrentChars as u8 }, _, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandType::BoundsCheckOffset as u8 }, 2, i16, 4, i32, 8>(cp_offset, bounds_check_offset, on_failure);
            } else if characters == 2 {
                self.emit_label::<{ Bytecode::Load2CurrentChars as u8 }, _, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandType::BoundsCheckOffset as u8 }, 2, i16, 4, i32, 8>(cp_offset, bounds_check_offset, on_failure);
            } else {
                rt::dcheck!(1 == characters);
                self.emit_label::<{ Bytecode::LoadCurrentCharacter as u8 }, _, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandType::BoundsCheckOffset as u8 }, 2, i16, 4, i32, 8>(cp_offset, bounds_check_offset, on_failure);
            }
        } else if characters == 4 {
            self.emit::<{ Bytecode::Load4CurrentCharsUnchecked as u8 }, _, tuple_1_2, { BytecodeOperandType::Offset as u8 }, 2, i16>(cp_offset);
        } else if characters == 2 {
            self.emit::<{ Bytecode::Load2CurrentCharsUnchecked as u8 }, _, tuple_1_2, { BytecodeOperandType::Offset as u8 }, 2, i16>(cp_offset);
        } else {
            rt::dcheck!(1 == characters);
            self.emit::<{ Bytecode::LoadCurrentCharacterUnchecked as u8 }, _, tuple_1_2, { BytecodeOperandType::Offset as u8 }, 2, i16>(cp_offset);
        }
    }

    pub unsafe fn check_character_lt(&self, limit: u16, on_less: Ptr<Label>) {
        self.emit_4::<{ Bytecode::CheckCharacterLT as u8 }, _, TupleU16Label, { BytecodeOperandType::Char as u8 }, 2, _, 4>(limit, on_less);
    }

    pub unsafe fn check_character_gt(&self, limit: u16, on_greater: Ptr<Label>) {
        self.emit_4::<{ Bytecode::CheckCharacterGT as u8 }, _, TupleU16Label, { BytecodeOperandType::Char as u8 }, 2, _, 4>(limit, on_greater);
    }

    pub unsafe fn check_character(&self, c: u32, on_equal: Ptr<Label>) {
        if c > MAX_SINGLE_CHAR_VALUE as u32 {
            self.emit_4::<{ Bytecode::Check4Chars as u8 }, _, TupleU32<Ptr<Label>>, { BytecodeOperandType::Uint32 as u8 }, 4, u32, 8>(c, on_equal);
        } else {
            self.emit_4::<{ Bytecode::CheckCharacter as u8 }, _, TupleU32<Ptr<Label>>, { BytecodeOperandType::Char as u8 }, 2, u16, 4>(c, on_equal);
        }
    }

    pub unsafe fn check_at_start(&self, cp_offset: i32, on_at_start: Ptr<Label>) {
        self.emit_4::<{ Bytecode::CheckAtStart as u8 }, _, TupleI32Label, { BytecodeOperandType::Offset as u8 }, 2, i16, 4>(cp_offset, on_at_start);
    }

    pub unsafe fn check_not_at_start(&self, cp_offset: i32, on_not_at_start: Ptr<Label>) {
        self.emit_4::<{ Bytecode::CheckNotAtStart as u8 }, _, TupleI32Label, { BytecodeOperandType::Offset as u8 }, 2, i16, 4>(cp_offset, on_not_at_start);
    }

    pub unsafe fn check_not_character(&self, c: u32, on_not_equal: Ptr<Label>) {
        if c > MAX_SINGLE_CHAR_VALUE as u32 {
            self.emit_4::<{ Bytecode::CheckNot4Chars as u8 }, _, TupleU32<Ptr<Label>>, { BytecodeOperandType::Uint32 as u8 }, 4, u32, 8>(c, on_not_equal);
        } else {
            self.emit_4::<{ Bytecode::CheckNotCharacter as u8 }, _, TupleU32<Ptr<Label>>, { BytecodeOperandType::Char as u8 }, 2, u16, 4>(c, on_not_equal);
        }
    }

    pub unsafe fn check_character_after_and(&self, c: u32, mask: u32, on_equal: Ptr<Label>) {
        // TODO(pthier): This is super hacky. We could still check for 4 characters
        // (with the last 2 being 0 after masking them), but not emit AndCheck4Chars.
        // This is rather confusing and should be changed.
        if c > MAX_SINGLE_CHAR_VALUE as u32 {
            self.emit_label::<{ Bytecode::AndCheck4Chars as u8 }, _, { BytecodeOperandType::Uint32 as u8 }, { BytecodeOperandType::Uint32 as u8 }, 4, u32, 8, u32, 12>(c, mask, on_equal);
        } else {
            self.emit_label::<{ Bytecode::CheckCharacterAfterAnd as u8 }, _, { BytecodeOperandType::Char as u8 }, { BytecodeOperandType::Uint32 as u8 }, 2, u16, 4, u32, 8>(c, mask, on_equal);
        }
    }

    pub unsafe fn check_not_character_after_and(&self, c: u32, mask: u32, on_not_equal: Ptr<Label>) {
        // TODO(pthier): This is super hacky. We could still check for 4 characters
        // (with the last 2 being 0 after masking them), but not emit AndCheck4Chars.
        // This is rather confusing and should be changed.
        if c > MAX_SINGLE_CHAR_VALUE as u32 {
            self.emit_label::<{ Bytecode::AndCheckNot4Chars as u8 }, _, { BytecodeOperandType::Uint32 as u8 }, { BytecodeOperandType::Uint32 as u8 }, 4, u32, 8, u32, 12>(c, mask, on_not_equal);
        } else {
            self.emit_label::<{ Bytecode::CheckNotCharacterAfterAnd as u8 }, _, { BytecodeOperandType::Char as u8 }, { BytecodeOperandType::Uint32 as u8 }, 2, u16, 4, u32, 8>(c, mask, on_not_equal);
        }
    }

    pub unsafe fn check_not_character_after_minus_and(&self, c: u16, minus: u16, mask: u16, on_not_equal: Ptr<Label>) {
        self.emit_u16(c, minus, mask, on_not_equal);
    }

    pub unsafe fn check_character_in_range(&self, from: u16, to: u16, on_in_range: Ptr<Label>) {
        self.emit_label::<{ Bytecode::CheckCharacterInRange as u8 }, _, { BytecodeOperandType::Char as u8 }, { BytecodeOperandType::Char as u8 }, 2, _, 4, _, 8>(from, to, on_in_range);
    }

    pub unsafe fn check_character_not_in_range(&self, from: u16, to: u16, on_not_in_range: Ptr<Label>) {
        self.emit_label::<{ Bytecode::CheckCharacterNotInRange as u8 }, _, { BytecodeOperandType::Char as u8 }, { BytecodeOperandType::Char as u8 }, 2, _, 4, _, 8>(from, to, on_not_in_range);
    }

    pub unsafe fn check_bit_in_table(&self, table: Handle_2<ByteArray>, on_bit_set: Ptr<Label>) {
        self.emit_label_check_bit_in_table(on_bit_set, table);
    }

    pub unsafe fn skip_until_bit_in_table(
        &self,
        cp_offset: i32,
        table: Handle_2<ByteArray>,
        nibble_table: Handle_2<ByteArray>,
        advance_by: i32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        self.emit_3::<{ Bytecode::SkipUntilBitInTable as u8 }, _, _, 8, _, 24, 28, 32>(
            cp_offset,
            advance_by,
            table,
            bounds_check_offset,
            on_match,
            on_no_match,
        );
    }

    pub unsafe fn skip_until_char_and(
        &self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        mask: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        self.emit_u32::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }, u32>(
            cp_offset,
            advance_by,
            character,
            mask,
            bounds_check_offset,
            on_match,
            on_no_match,
        );
    }

    pub unsafe fn skip_until_char(
        &self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        self.emit_3::<{ Bytecode::SkipUntilChar as u8 }, _, { BytecodeOperandType::Char as u8 }, 6, u16, 8, 12, 16>(
            cp_offset,
            advance_by,
            character,
            bounds_check_offset,
            on_match,
            on_no_match,
        );
    }

    pub unsafe fn skip_until_char_or_char(
        &self,
        cp_offset: i32,
        advance_by: i32,
        char1: u32,
        char2: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        self.emit_u32::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }, u16>(
            cp_offset,
            advance_by,
            char1,
            char2,
            bounds_check_offset,
            on_match,
            on_no_match,
        );
    }

    pub unsafe fn skip_until_gt_or_not_bit_in_table(
        &self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        table: Handle_2<ByteArray>,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        // Only generated by peephole optimization.
        unreachable!()
    }

    pub unsafe fn skip_until_one_of_masked(
        &self,
        cp_offset: i32,
        advance_by: i32,
        both_chars: u32,
        both_mask: u32,
        max_offset: i32,
        chars1: u32,
        mask1: u32,
        chars2: u32,
        mask2: u32,
        on_match1: Ptr<Label>,
        on_match2: Ptr<Label>,
        on_failure: Ptr<Label>,
    ) {
        self.emit_u32_skip_until_one_of_masked(
            cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1,
            on_match2, on_failure,
        );
    }

    pub unsafe fn skip_until_one_of_masked3(&self, args: Ptr<SkipUntilOneOfMasked3Args>) {
        // The nibble table is a native-only SIMD acceleration and has no bytecode
        // operand; it is reconstructed from the boolean table when the interpreter
        // tier compiles this bytecode.
        self.emit_byte_array(
            args.bc0_cp_offset,
            args.bc0_advance_by,
            args.bc0_table,
            args.bc1_bounds_check_offset,
            args.bc1_on_failure,
            args.bc1_cp_offset,
            args.bc2_characters,
            args.bc2_mask,
            args.bc3_by,
            args.bc4_bounds_check_offset,
            args.bc4_cp_offset,
            args.bc5_characters,
            args.bc5_mask,
            args.bc5_on_equal,
            args.bc6_characters,
            args.bc6_mask,
            args.bc6_on_equal,
            args.bc7_characters,
            args.bc7_mask,
            args.fallthrough_jump_target,
        );
    }

    pub unsafe fn check_not_back_reference(&self, start_reg: i32, read_backward: bool, on_not_equal: Ptr<Label>) {
        if read_backward {
            self.emit_4::<{ Bytecode::CheckNotBackRefBackward as u8 }, _, TupleI32Label, { BytecodeOperandType::Register as u8 }, 2, u16, 4>(start_reg, on_not_equal);
        } else {
            self.emit_4::<{ Bytecode::CheckNotBackRef as u8 }, _, TupleI32Label, { BytecodeOperandType::Register as u8 }, 2, u16, 4>(start_reg, on_not_equal);
        }
    }

    pub unsafe fn check_not_back_reference_ignore_case(
        &self,
        start_reg: i32,
        read_backward: bool,
        unicode: bool,
        on_not_equal: Ptr<Label>,
    ) {
        if read_backward {
            if unicode {
                self.emit_4::<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }, _, TupleI32Label, { BytecodeOperandType::Register as u8 }, 2, u16, 4>(start_reg, on_not_equal);
            } else {
                self.emit_4::<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }, _, TupleI32Label, { BytecodeOperandType::Register as u8 }, 2, u16, 4>(start_reg, on_not_equal);
            }
        } else if unicode {
            self.emit_4::<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }, _, TupleI32Label, { BytecodeOperandType::Register as u8 }, 2, u16, 4>(start_reg, on_not_equal);
        } else {
            self.emit_4::<{ Bytecode::CheckNotBackRefNoCase as u8 }, _, TupleI32Label, { BytecodeOperandType::Register as u8 }, 2, u16, 4>(start_reg, on_not_equal);
        }
    }

    pub unsafe fn if_register_lt(&self, register_index: i32, comparand: i32, on_less_than: Ptr<Label>) {
        self.emit_label::<{ Bytecode::IfRegisterLT as u8 }, _, { BytecodeOperandType::Register as u8 }, { BytecodeOperandType::Int32 as u8 }, 2, u16, 4, i32, 8>(register_index, comparand, on_less_than);
    }

    pub unsafe fn if_register_ge(&self, register_index: i32, comparand: i32, on_greater_or_equal: Ptr<Label>) {
        self.emit_label::<{ Bytecode::IfRegisterGE as u8 }, _, { BytecodeOperandType::Register as u8 }, { BytecodeOperandType::Int32 as u8 }, 2, u16, 4, i32, 8>(register_index, comparand, on_greater_or_equal);
    }

    pub unsafe fn if_register_eq_pos(&self, register_index: i32, on_equal: Ptr<Label>) {
        self.emit_4::<{ Bytecode::IfRegisterEqPos as u8 }, _, TupleI32Label, { BytecodeOperandType::Register as u8 }, 2, u16, 4>(register_index, on_equal);
    }

    pub unsafe fn get_code(
        &self,
        re_data: DirectHandle<RegExpData>,
        flags: Flags<i32, i32, i32>,
    ) -> DirectHandle<HeapObject> {
        self.bind(self.backtrack.p());
        self.backtrack();
        let array: DirectHandle<TrustedByteArray>;
        if V8_FLAGS.regexp_peephole_optimization.to_value() {
            array = BytecodePeepholeOptimization::optimize_bytecode(
                self.isolate,
                self.zone(),
                re_data,
                self.p().cast::<u8>().add(size_of::<RegExpMacroAssembler>()).cast(),
            );
        } else {
            array = <DirectHandle<TrustedByteArray>>::from_handle(
                self.isolate
                    .factory()
                    .new_trusted_byte_array(self.base_bytecode_writer.pc as u32, AllocationType::Trusted),
            );
            rt::base_after!(self.p(), RegExpMacroAssembler, BytecodeWriter).copy_buffer_to(array.begin());
        }
        <DirectHandle<HeapObject>>::from_direct_handle_trusted_byte_array(array)
    }
}

impl BytecodeWriter {
    pub unsafe fn copy_buffer_to(&self, a: Ptr<u8>) {
        mem_copy(a.cast(), self.buffer.data().cast(), self.length() as usize);
    }
}
