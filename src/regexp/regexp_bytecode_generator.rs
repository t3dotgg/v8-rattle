// Copyright 2008-2009 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-bytecode-generator-inl.h, src/regexp/regexp-bytecode-generator.cc, src/regexp/regexp-bytecode-generator.h

use crate::include::v8_internal::{KB, MB};
use crate::lib::bit::bit_ceil;
use crate::lib::map::{MapI32I32PairZoneAllocator, __map_const_iterator, ne_tree_const_iterator};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeConstIteratorI32ValueTypeI32, TreeNodeI32I32};
use crate::lib::tuple::{
    Get, Get_13, Get_2, Get_21, Get_22, Get_3, Get_5, TupleI32ByteArrayI32, TupleI32U32I32_2, TupleI32U32I32_3,
    TupleImpl1_2, TupleU16U16Label, get, make_tuple, make_tuple_10, make_tuple_12, make_tuple_14, make_tuple_5,
    make_tuple_6, make_tuple_7, make_tuple_8, tuple_2, tuple_3, tuple_5, tuple_9,
};
use crate::src::base::bounds::is_in_range;
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::macros::round_up;
use crate::src::base::vector::ConstVector;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{AllocationType, BITS_PER_BYTE, INT32_SIZE};
use crate::src::copies::lib::tuple;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::fixed_primitive_array::{
    ByteArray, PrimitiveArrayBase, PrimitiveArrayBaseTrustedByteArray, TrustedByteArray,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_regexp::RegExpData;
use crate::src::regexp::regexp::IrregexpResult;
use crate::src::regexp::regexp_ast::{CharacterRange, StandardCharacterSet};
use crate::src::regexp::regexp_bytecode_peephole::BytecodePeepholeOptimization;
use crate::src::regexp::regexp_bytecodes::{
    Bytecode, BytecodeOperandType, BytecodeOperandsBase, BytecodeOperandsBaseChar,
    BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd, BytecodeOperandsBaseJumpTarget,
    BytecodeOperandsBaseSkipUntilOneOfMasked, BytecodeOperandsBaseSkipUntilOneOfMasked3, BytecodeOperandsBase_2,
    BytecodeOperandsBase_3, BytecodeOperandsBase_4, Bytecodes, OperandTypeTraitsChar,
};
use crate::src::regexp::regexp_macro_assembler::{
    IrregexpImplementation, RegExpMacroAssembler, RegExpMacroAssemblerGlobalMode, RegExpMacroAssemblerMode,
    SkipUntilOneOfMasked3Args, StackCheckFlag,
};
use crate::src::utils::memcopy::mem_copy;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneMapLess, ZoneVector};
use crate::src::zone::zone_list::ZoneList;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriter {
    pub vptr: *const rt::Table,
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
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const BYTECODE_WRITER_VTABLE.0.0.slots as *const rt::Table;
        ZoneMapLess::<i32, i32>::destroy(&raw mut (*this).jump_edges);
    }

    /// Bytecode buffer access.
    /// TODO(jgruber): Remove access to details, at least the non-const accessors.
    #[inline]
    pub unsafe fn pc(this: *const Self) -> i32 { (*this).pc }

    #[inline]
    pub unsafe fn buffer(this: *mut Self) -> *mut ZoneVector<u8> { &raw mut (*this).buffer }

    #[inline]
    pub unsafe fn buffer_const(this: *const Self) -> *const ZoneVector<u8> { &raw const (*this).buffer }

    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).pc as u32 }

    #[inline]
    pub unsafe fn jump_edges(this: *mut Self) -> *mut ZoneMapLess<i32, i32> { &raw mut (*this).jump_edges }

    #[inline]
    pub unsafe fn jump_edges_const(this: *const Self) -> *const ZoneMapLess<i32, i32> { &raw const (*this).jump_edges }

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
    unsafe fn destroy(this: *mut BytecodeWriter) { BytecodeWriter::destroy(this) }
}

pub static BYTECODE_WRITER_VTABLE: rt::Const<(rt::VTable<BytecodeWriterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeWriterVtable {
        destroy: BytecodeWriter::destroy,
        delete: |p0| unsafe {
            BytecodeWriter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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
    pub isolate: *mut Isolate,
}

impl BytecodeGenerator {
    #[inline]
    pub unsafe fn check_character_in_range_array(
        this: *mut Self,
        ranges: *const ZoneList<CharacterRange>,
        on_in_range: *mut Label,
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
        this: *mut Self,
        ranges: *const ZoneList<CharacterRange>,
        on_not_in_range: *mut Label,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn record_comment(this: *mut Self, comment: basic_string_view<i8, CharTraitsI8>) {}

    #[inline]
    pub unsafe fn masm(this: *mut Self) -> *mut MacroAssembler { std::ptr::null_mut::<MacroAssembler>() }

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
    pub emit_table_switch_table: unsafe fn(*mut BytecodeGenerator, *mut Label, ConstVector<*mut Label>),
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
    pub record_comment: unsafe fn(*mut BytecodeGenerator, basic_string_view<i8, CharTraitsI8>),
    pub masm: unsafe fn(*mut BytecodeGenerator) -> *mut MacroAssembler,
    pub implementation: unsafe fn(*mut BytecodeGenerator) -> u32,
    pub set_backtrack_limit: unsafe fn(*mut BytecodeGenerator, u32),
    pub set_can_fallback: unsafe fn(*mut BytecodeGenerator, bool),
    pub set_fail_label: unsafe fn(*mut BytecodeGenerator, *mut Label),
    pub prologue_pushes_fail_label: unsafe fn(*const BytecodeGenerator) -> bool,
    pub set_global_mode: unsafe fn(*mut BytecodeGenerator, u32),
}

impl rt::Destroy for BytecodeGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator) { BytecodeGenerator::destroy(this) }
}

pub static BYTECODE_GENERATOR_VTABLE: rt::Const<(
    rt::VTable<BytecodeGeneratorVtable>,
    rt::VTable<BytecodeWriterVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeGeneratorVtable {
            destroy: BytecodeGenerator::destroy,
            delete: |p0| unsafe {
                BytecodeGenerator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_code: |p0, p1, p2| unsafe { BytecodeGenerator::get_code(p0, rt::same_bytes(p1), rt::same_bytes(p2)) },
            aborted_code_generation: |p0| unsafe {
                RegExpMacroAssembler::aborted_code_generation(p0 as *mut RegExpMacroAssembler)
            },
            advance_current_position: BytecodeGenerator::advance_current_position,
            advance_register: BytecodeGenerator::advance_register,
            backtrack: BytecodeGenerator::backtrack,
            bind: BytecodeGenerator::bind,
            check_character: BytecodeGenerator::check_character,
            check_character_after_and: BytecodeGenerator::check_character_after_and,
            check_character_gt: BytecodeGenerator::check_character_gt,
            check_character_lt: BytecodeGenerator::check_character_lt,
            check_fixed_length_loop: BytecodeGenerator::check_fixed_length_loop,
            check_at_start: BytecodeGenerator::check_at_start,
            check_not_at_start: BytecodeGenerator::check_not_at_start,
            check_not_back_reference: BytecodeGenerator::check_not_back_reference,
            check_not_back_reference_ignore_case: BytecodeGenerator::check_not_back_reference_ignore_case,
            check_not_character: BytecodeGenerator::check_not_character,
            check_not_character_after_and: BytecodeGenerator::check_not_character_after_and,
            check_not_character_after_minus_and: BytecodeGenerator::check_not_character_after_minus_and,
            check_character_in_range: BytecodeGenerator::check_character_in_range,
            check_character_not_in_range: BytecodeGenerator::check_character_not_in_range,
            check_character_in_range_array: BytecodeGenerator::check_character_in_range_array,
            check_character_not_in_range_array: BytecodeGenerator::check_character_not_in_range_array,
            check_bit_in_table: |p0, p1, p2| unsafe {
                BytecodeGenerator::check_bit_in_table(p0, rt::same_bytes(p1), p2)
            },
            skip_until_bit_in_table: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                BytecodeGenerator::skip_until_bit_in_table(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                    p7,
                )
            },
            skip_until_bit_in_table_use_simd: |p0, p1| unsafe {
                RegExpMacroAssembler::skip_until_bit_in_table_use_simd(p0 as *mut RegExpMacroAssembler, p1)
            },
            skip_until_char_and: BytecodeGenerator::skip_until_char_and,
            skip_until_char_and_use_simd: |p0, p1| unsafe {
                RegExpMacroAssembler::skip_until_char_and_use_simd(p0 as *mut RegExpMacroAssembler, p1)
            },
            skip_until_char_and_simd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::skip_until_char_and_simd(
                    p0 as *mut RegExpMacroAssembler,
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    p6,
                    p7,
                )
            },
            skip_until_char: BytecodeGenerator::skip_until_char,
            skip_until_char_use_simd: |p0, p1| unsafe {
                RegExpMacroAssembler::skip_until_char_use_simd(p0 as *mut RegExpMacroAssembler, p1)
            },
            skip_until_char_simd: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                RegExpMacroAssembler::skip_until_char_simd(p0 as *mut RegExpMacroAssembler, p1, p2, p3, p4, p5, p6)
            },
            skip_until_char_or_char: BytecodeGenerator::skip_until_char_or_char,
            skip_until_char_or_char_use_simd: |p0, p1| unsafe {
                RegExpMacroAssembler::skip_until_char_or_char_use_simd(p0 as *mut RegExpMacroAssembler, p1)
            },
            skip_until_char_or_char_simd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::skip_until_char_or_char_simd(
                    p0 as *mut RegExpMacroAssembler,
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    p6,
                    p7,
                )
            },
            skip_until_gt_or_not_bit_in_table: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                BytecodeGenerator::skip_until_gt_or_not_bit_in_table(p0, p1, p2, p3, rt::same_bytes(p4), p5, p6, p7)
            },
            skip_until_one_of_masked: BytecodeGenerator::skip_until_one_of_masked,
            skip_until_one_of_masked3_use_simd: |p0, p1| unsafe {
                RegExpMacroAssembler::skip_until_one_of_masked3_use_simd(p0 as *mut RegExpMacroAssembler, p1)
            },
            skip_until_one_of_masked3: BytecodeGenerator::skip_until_one_of_masked3,
            can_table_switch_on_bits: |p0| unsafe {
                RegExpMacroAssembler::can_table_switch_on_bits(p0 as *mut RegExpMacroAssembler)
            },
            table_switch_on_bits: |p0, p1, p2, p3| unsafe {
                RegExpMacroAssembler::table_switch_on_bits(p0 as *mut RegExpMacroAssembler, p1, p2, p3)
            },
            emit_table_switch_table: |p0, p1, p2| unsafe {
                RegExpMacroAssembler::emit_table_switch_table(p0 as *mut RegExpMacroAssembler, p1, p2)
            },
            check_position: BytecodeGenerator::check_position,
            check_special_class_ranges: BytecodeGenerator::check_special_class_ranges,
            bind_jump_target: |p0, p1| unsafe {
                RegExpMacroAssembler::bind_jump_target(p0 as *mut RegExpMacroAssembler, p1)
            },
            fail: BytecodeGenerator::fail,
            go_to: BytecodeGenerator::go_to,
            if_register_ge: BytecodeGenerator::if_register_ge,
            if_register_lt: BytecodeGenerator::if_register_lt,
            if_register_eq_pos: BytecodeGenerator::if_register_eq_pos,
            load_current_character_impl: BytecodeGenerator::load_current_character_impl,
            pop_current_position: BytecodeGenerator::pop_current_position,
            pop_register: BytecodeGenerator::pop_register,
            push_backtrack: BytecodeGenerator::push_backtrack,
            push_current_position: BytecodeGenerator::push_current_position,
            push_register: |p0, p1, p2| unsafe {
                BytecodeGenerator::push_register(p0, p1, StackCheckFlag::stack_check_flag(p2))
            },
            read_current_position_from_register: BytecodeGenerator::read_current_position_from_register,
            read_stack_pointer_from_register: BytecodeGenerator::read_stack_pointer_from_register,
            set_current_position_from_end: BytecodeGenerator::set_current_position_from_end,
            set_register: BytecodeGenerator::set_register,
            succeed: BytecodeGenerator::succeed,
            write_current_position_to_register: BytecodeGenerator::write_current_position_to_register,
            clear_registers: BytecodeGenerator::clear_registers,
            write_stack_pointer_to_register: BytecodeGenerator::write_stack_pointer_to_register,
            record_comment: BytecodeGenerator::record_comment,
            masm: BytecodeGenerator::masm,
            implementation: |p0| unsafe { BytecodeGenerator::implementation(p0) as u32 },
            set_backtrack_limit: |p0, p1| unsafe {
                RegExpMacroAssembler::set_backtrack_limit(p0 as *mut RegExpMacroAssembler, p1)
            },
            set_can_fallback: |p0, p1| unsafe {
                RegExpMacroAssembler::set_can_fallback(p0 as *mut RegExpMacroAssembler, p1)
            },
            set_fail_label: |p0, p1| unsafe {
                RegExpMacroAssembler::set_fail_label(p0 as *mut RegExpMacroAssembler, p1)
            },
            prologue_pushes_fail_label: |p0| unsafe {
                RegExpMacroAssembler::prologue_pushes_fail_label(p0 as *const RegExpMacroAssembler)
            },
            set_global_mode: |p0, p1| unsafe {
                RegExpMacroAssembler::set_global_mode(
                    p0 as *mut RegExpMacroAssembler,
                    RegExpMacroAssemblerGlobalMode::global_mode(p1),
                )
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BytecodeGenerator, base_bytecode_writer) as isize),
        type_info: std::ptr::null(),
        slots: BytecodeWriterVtable {
            destroy: |p0| unsafe {
                BytecodeGenerator::destroy(
                    (p0 as *mut u8).sub(offset_of!(BytecodeGenerator, base_bytecode_writer)) as *mut BytecodeGenerator
                )
            },
            delete: |p0| unsafe {
                BytecodeGenerator::destroy(
                    (p0 as *mut u8).sub(offset_of!(BytecodeGenerator, base_bytecode_writer)) as *mut BytecodeGenerator
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(BytecodeGenerator, base_bytecode_writer)) as *mut rt::c_void
                );
            },
        },
    },
));

impl BytecodeWriter {
    // Include the non-inl header before the rest of the headers.

    /// Code and bitmap emission.
    #[inline]
    pub unsafe fn emit_with_value<T: Copy>(this: *mut Self, value: T, offset: i32) {
        let new_pc_within_bc = (*this).pc.wrapping_add(offset);
        *(ZoneVector::<u8>::data(&raw mut (*this).buffer).offset(new_pc_within_bc as isize) as *mut T) = value;
    }

    /// Templated code emission.
    pub unsafe fn emit<
        Args0: Copy,
        Args1: Copy,
        const BYTECODE: u8,
        const N: u8,
        const M: u8,
        const K: i32,
        const L: i32,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) where
        Self: EmitOperand<Args0, N> + EmitOperand<Args1, M>,
    {
        let mut arguments_tuple =
            make_tuple::<Args0, Args1, tuple_2<Args0, Args1>, *mut Args0, *mut Args1>(args, args_2);
        Self::emit_bytecode(this, Bytecode::bytecode(BYTECODE));
        BytecodeOperandsBase::<BYTECODE, N, M>::for_each_operand_with_index::<Args0, Args1, K, L>(
            &mut BytecodeWriterEmitClosure::<BYTECODE, Args0, Args1> {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::finalize(this, Bytecode::bytecode(BYTECODE));
    }

    pub unsafe fn emit_3<Args0: Copy, const BYTECODE: u8, const N: u8, const M: i32>(this: *mut Self, args: Args0)
    where
        Self: EmitOperand<Args0, N>,
    {
        let mut arguments_tuple = make_tuple_14::<Args0>(args);
        Self::emit_bytecode(this, Bytecode::bytecode(BYTECODE));
        BytecodeOperandsBase_2::<BYTECODE, N>::for_each_operand_with_index::<Args0, M>(
            &mut BytecodeWriterEmitClosure_2::<BYTECODE, Args0> {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::finalize(this, Bytecode::bytecode(BYTECODE));
    }

    pub unsafe fn emit_label<
        Args0: Copy,
        const BYTECODE: u8,
        const N: u8,
        const M: u8,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: *mut Label,
    ) where
        Self: EmitOperand<Args0, N> + EmitOperand<Args0, M>,
    {
        let mut arguments_tuple = make_tuple_12::<Args0, Args0, *mut Label>(args, args_2, args_3);
        Self::emit_bytecode(this, Bytecode::bytecode(BYTECODE));
        BytecodeOperandsBaseJumpTarget::<BYTECODE, N, M>::for_each_operand_with_index::<Args0, K, L, N2>(
            &mut BytecodeWriterEmitClosureLabel::<BYTECODE, Args0> {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::finalize(this, Bytecode::bytecode(BYTECODE));
    }

    pub unsafe fn emit_2<const BYTECODE: u8>(this: *mut Self) {
        let mut arguments_tuple = tuple::make_tuple();
        Self::emit_bytecode(this, Bytecode::bytecode(BYTECODE));
        BytecodeOperandsBase_4::<BYTECODE>::for_each_operand_with_index(&mut BytecodeWriterEmitClosure_4::<BYTECODE> {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::finalize(this, Bytecode::bytecode(BYTECODE));
    }

    pub unsafe fn emit_4<
        Args2: Copy,
        const BYTECODE: u8,
        const N: u8,
        const M: i32,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: Args2,
        args_4: i32,
        args_5: *mut Label,
        args_6: *mut Label,
    ) where
        Self: EmitOperand<Args2, N>,
    {
        let mut arguments_tuple = make_tuple_5::<i32, Args2, *mut Label>(args, args_2, args_3, args_4, args_5, args_6);
        Self::emit_bytecode(this, Bytecode::bytecode(BYTECODE));
        BytecodeOperandsBase_3::<BYTECODE, N>::for_each_operand_with_index::<Args2, M, K, L, N2>(
            &mut BytecodeWriterEmitClosure_3::<BYTECODE, Args2> {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::finalize(this, Bytecode::bytecode(BYTECODE));
    }

    pub unsafe fn emit_u32<const BYTECODE: u8, const N: u8>(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: u32,
        args_4: u32,
        args_5: i32,
        args_6: *mut Label,
        args_7: *mut Label,
    ) where
        Self: EmitOperand<u32, N>,
    {
        let mut arguments_tuple =
            make_tuple_8::<i32, u32, u32, *mut Label>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::emit_bytecode(this, Bytecode::bytecode(BYTECODE));
        BytecodeOperandsBaseChar::<BYTECODE, N>::for_each_operand_with_index(&mut BytecodeWriterEmitClosureU32::<
            BYTECODE,
        > {
            arguments_tuple: &raw mut arguments_tuple,
            this_: this,
        });
        Self::finalize(this, Bytecode::bytecode(BYTECODE));
    }

    pub unsafe fn get_checked_basic_operand_value<T: Copy>(this: *mut Self, value: T) -> T { value }

    pub unsafe fn get_checked_basic_operand_value_i32(this: *mut Self, value: i32) -> i16 { value as i16 }

    pub unsafe fn emit_operand<T: Copy>(this: *mut Self, value: T, offset: i32) {
        Self::emit_with_value::<T>(this, Self::get_checked_basic_operand_value::<T>(this, value), offset);
    }

    pub unsafe fn emit_operand_i32(this: *mut Self, value: i32, offset: i32) {
        Self::emit_with_value::<i16>(this, Self::get_checked_basic_operand_value_i32(this, value), offset);
    }

    #[inline]
    pub unsafe fn emit_with_value_u8(this: *mut Self, value: u8, offset: i32) {
        let new_pc_within_bc = (*this).pc.wrapping_add(offset);
        *ZoneVector::<u8>::data(&raw mut (*this).buffer).offset(new_pc_within_bc as isize) = value;
    }

    /// Helpers for peephole optimization.
    pub unsafe fn overwrite_value(this: *mut Self, value: u32, absolute_offset: i32) {
        // TODO(jgruber): Consider specializing this function; there should be very
        // few uses (updating jump offsets).
        *(ZoneVector::<u8>::data(&raw mut (*this).buffer).offset(absolute_offset as isize) as *mut u32) = value;
    }

    #[inline]
    pub unsafe fn emit_bytecode(this: *mut Self, bc: Bytecode) {
        Self::ensure_capacity(this, Bytecodes::size(bc) as usize);
        Self::emit_with_value_u8(this, Bytecodes::to_byte(bc), 0);
    }

    /// TODO(jgruber): Reasonable protected/private organisation once the dust has
    /// settled.
    #[inline]
    pub unsafe fn ensure_capacity(this: *mut Self, size_delta: usize) {
        let required_size = ((*this).pc as usize).wrapping_add(size_delta);
        let mut size = ZoneVector::<u8>::size(&raw const (*this).buffer);
        if size >= required_size {
            return;
        }
        if required_size < Self::INITIAL_BUFFER_SIZE_IN_BYTES as usize {
            size = Self::INITIAL_BUFFER_SIZE_IN_BYTES as usize;
        } else if required_size <= Self::MAX_BUFFER_GROWTH_IN_BYTES {
            // We use a doubling strategy until hitting the limit.
            size = bit_ceil::<usize>(required_size);
        } else {
            // .. and MAX_BUFFER_GROWTH_IN_BYTES chunks afterwards.
            size = round_up::<1048576>(required_size);
        }
        Self::expand_buffer(this, size);
    }

    /// Update bookkeeping at bytecode boundaries.
    #[inline]
    pub unsafe fn reset_pc(this: *mut Self, new_pc: i32) {
        // Resetting is only allowed at the beginning of a bytecode.
        (*this).pc = new_pc;
    }
}

/// Used to decide whether we use the `Char` or `4Chars` variant of a bytecode.
pub const MAX_SINGLE_CHAR_VALUE: i32 = OperandTypeTraitsChar::MAX_VALUE as i32;

impl BytecodeWriter {
    // TODO(jgruber): Move all Writer methods before Generator methods.

    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).vptr = &raw const BYTECODE_WRITER_VTABLE.0.0.slots as *const rt::Table;
        (*this).buffer = ZoneVector::<u8>::new(zone);
        (*this).pc = 0;
        ZoneMapLess::<i32, i32>::construct(&raw mut (*this).jump_edges, zone);
    }

    pub unsafe fn expand_buffer(this: *mut Self, new_size: usize) {
        // TODO(jgruber): It's not necessary to default-initialize new elements.
        ZoneVector::<u8>::resize_u8(&raw mut (*this).buffer, new_size);
    }

    /// MUST start and end at a bytecode boundary.
    pub unsafe fn emit_raw_bytecode_stream(this: *mut Self, data: *const u8, len: i32) {
        Self::ensure_capacity(this, len as usize);
        // Must start at a bytecode boundary.
        // We cannot check whether we also end at a boundary since we don't know what
        // data contains. Let's at least verify alignment.
        // TODO(jgruber): We could use BytecodeIterator to verify in DEBUG.
        mem_copy(
            ZoneVector::<u8>::data(&raw mut (*this).buffer).offset((*this).pc as isize) as *mut rt::c_void,
            data as *const rt::c_void,
            len as usize,
        );
        // End at a bytecode boundary, update bookkeeping.
        (*this).pc = (*this).pc.wrapping_add(len);
    }

    pub unsafe fn emit_raw_bytecode_stream_bytecode_writer(
        this: *mut Self,
        src_writer: *const Self,
        src_offset: i32,
        length: i32,
    ) {
        let start_pc = (*this).pc;
        Self::emit_raw_bytecode_stream(
            this,
            ZoneVector::<u8>::data_const(Self::buffer_const(src_writer)).offset(src_offset as isize),
            length,
        );
        // Copy jumps in range.
        let src_edges = Self::jump_edges_const(src_writer);
        let mut jump_iter = MapI32I32PairZoneAllocator::lower_bound_const(
            src_edges as *const MapI32I32PairZoneAllocator,
            &raw const src_offset,
        );
        // Iterate over all jumps that start in the copied range.
        while ne_tree_const_iterator::<i32, i32, TreeNodeI32I32>(
            jump_iter,
            MapI32I32PairZoneAllocator::end_const(src_edges as *const MapI32I32PairZoneAllocator),
        ) && (*__map_const_iterator::<TreeConstIteratorI32ValueTypeI32>::arrow(&raw const jump_iter)).first
            < src_offset.wrapping_add(length)
        {
            let old_source =
                (*__map_const_iterator::<TreeConstIteratorI32ValueTypeI32>::arrow(&raw const jump_iter)).first;
            let mut old_target =
                (*__map_const_iterator::<TreeConstIteratorI32ValueTypeI32>::arrow(&raw const jump_iter)).second;
            let mut new_source = start_pc.wrapping_add(old_source.wrapping_sub(src_offset));
            MapI32I32PairZoneAllocator::emplace::<*mut i32, *mut i32, *mut i32, *mut i32, (), ()>(
                &raw mut (*this).jump_edges.base,
                &raw mut new_source,
                &raw mut old_target,
            );
            __map_const_iterator::<TreeConstIteratorI32ValueTypeI32>::post_inc(&raw mut jump_iter, 0);
        }
    }

    pub unsafe fn finalize(this: *mut Self, bc: Bytecode) {
        let size = Bytecodes::size(bc) as i32;
        (*this).pc = (*this).pc.wrapping_add(size);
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
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, mode: RegExpMacroAssemblerMode) {
        RegExpMacroAssembler::construct(this as *mut RegExpMacroAssembler, isolate, zone, mode);
        BytecodeWriter::construct(&raw mut (*this).base_bytecode_writer, zone);
        (*this).base_regexp_macro_assembler.vptr = &raw const BYTECODE_GENERATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_bytecode_writer.vptr = &raw const BYTECODE_GENERATOR_VTABLE.0.1.slots as *const rt::Table;
        (*this).backtrack = Label::new();
        (*this).advance_current_start = 0;
        (*this).advance_current_offset = 0;
        (*this).advance_current_end = Self::INVALID_PC;
        (*this).isolate = isolate;
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_regexp_macro_assembler.vptr = &raw const BYTECODE_GENERATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_bytecode_writer.vptr = &raw const BYTECODE_GENERATOR_VTABLE.0.1.slots as *const rt::Table;
        if (*this).backtrack.is_linked() {
            Label::unuse(&raw mut (*this).backtrack);
        }
        BytecodeWriter::destroy(&raw mut (*this).base_bytecode_writer);
        RegExpMacroAssembler::destroy(this as *mut RegExpMacroAssembler);
    }

    pub unsafe fn implementation(this: *mut Self) -> IrregexpImplementation {
        IrregexpImplementation::BytecodeImplementation
    }
}

impl BytecodeWriter {
    pub unsafe fn emit_u16(this: *mut Self, args: u16, args_2: u16, args_3: u16, args_4: *mut Label) {
        let mut arguments_tuple = make_tuple_10::<*mut Label>(args, args_2, args_3, args_4);
        Self::emit_bytecode(this, Bytecode::CheckNotCharacterAfterMinusAnd);
        BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd::for_each_operand_with_index(
            &mut BytecodeWriterEmitClosureCheckNotCharacterAfterMinusAnd {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::finalize(this, Bytecode::CheckNotCharacterAfterMinusAnd);
    }

    pub unsafe fn emit_u32_skip_until_one_of_masked(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: u32,
        args_4: u32,
        args_5: i32,
        args_6: u32,
        args_7: u32,
        args_8: u32,
        args_9: u32,
        args_10: *mut Label,
        args_11: *mut Label,
        args_12: *mut Label,
    ) {
        let mut arguments_tuple = make_tuple_7::<i32, *mut Label>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
        );
        Self::emit_bytecode(this, Bytecode::SkipUntilOneOfMasked);
        BytecodeOperandsBaseSkipUntilOneOfMasked::for_each_operand_with_index(
            &mut BytecodeWriterEmitClosureSkipUntilOneOfMasked {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::finalize(this, Bytecode::SkipUntilOneOfMasked);
    }

    pub unsafe fn emit_byte_array(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: Handle<ByteArray>,
        args_4: i32,
        args_5: *mut Label,
        args_6: i32,
        args_7: u32,
        args_8: u32,
        args_9: i32,
        args_10: i32,
        args_11: i32,
        args_12: u32,
        args_13: u32,
        args_14: *mut Label,
        args_15: u32,
        args_16: u32,
        args_17: *mut Label,
        args_18: u32,
        args_19: u32,
        args_20: *mut Label,
    ) {
        let mut arguments_tuple = make_tuple_6::<i32, Handle<ByteArray>, *mut Label>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12, args_13,
            args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        );
        Self::emit_bytecode(this, Bytecode::SkipUntilOneOfMasked3);
        BytecodeOperandsBaseSkipUntilOneOfMasked3::for_each_operand_with_index(
            &mut BytecodeWriterEmitClosureSkipUntilOneOfMasked3 {
                arguments_tuple: &raw mut arguments_tuple,
                this_: this,
            },
        );
        Self::finalize(this, Bytecode::SkipUntilOneOfMasked3);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosure_2<const BYTECODE: u8, Args0> {
    pub arguments_tuple: *mut crate::lib::tuple::tuple<Args0>,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosure<const BYTECODE: u8, Args0, Args1> {
    pub arguments_tuple: *mut tuple_2<Args0, Args1>,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosureLabel<const BYTECODE: u8, Args0> {
    pub arguments_tuple: *mut tuple_3<Args0, Args0, *mut Label>,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosure_3<const BYTECODE: u8, Args2> {
    pub arguments_tuple: *mut tuple_9<
        i32,
        i32,
        Args2,
        i32,
        *mut Label,
        *mut Label,
        TupleImpl1_2<i32, i32, Args2, i32, *mut Label, *mut Label>,
    >,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosureCheckNotCharacterAfterMinusAnd {
    pub arguments_tuple: *mut TupleU16U16Label,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosureSkipUntilOneOfMasked3 {
    pub arguments_tuple: *mut TupleI32ByteArrayI32,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosureU32<const BYTECODE: u8> {
    pub arguments_tuple: *mut TupleI32U32I32_3,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosure_4<const BYTECODE: u8> {
    pub arguments_tuple: *mut tuple_5,
    pub this_: *mut BytecodeWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWriterEmitClosureSkipUntilOneOfMasked {
    pub arguments_tuple: *mut TupleI32U32I32_2,
    pub this_: *mut BytecodeWriter,
}

impl<const BYTECODE: u8, Args0: Copy> BytecodeWriterEmitClosure_2<BYTECODE, Args0> {
    #[inline]
    pub unsafe fn call<const N: i32, const M: u8>(this: *const Self)
    where
        BytecodeWriter: EmitOperand<Args0, M>,
    {
        let offset: i32 = N;
        let value = *get::<Args0>((*this).arguments_tuple);
        <BytecodeWriter as EmitOperand<Args0, M>>::emit_operand((*this).this_, value, offset);
    }
}

impl<const BYTECODE: u8, Args0: Copy, Args1: Copy> BytecodeWriterEmitClosure<BYTECODE, Args0, Args1> {
    #[inline]
    pub unsafe fn call<const N: i32, T: Copy, const INDEX: usize, const M: u8>(this: *const Self)
    where
        *mut tuple_2<Args0, Args1>: Get_2<*mut T, INDEX, Args0, Args1>,
        BytecodeWriter: EmitOperand<T, M>,
    {
        let offset: i32 = N;
        let value = *<*mut tuple_2<Args0, Args1> as Get_2<*mut T, INDEX, Args0, Args1>>::get((*this).arguments_tuple);
        <BytecodeWriter as EmitOperand<T, M>>::emit_operand((*this).this_, value, offset);
    }
}

impl<const BYTECODE: u8, Args2: Copy> BytecodeWriterEmitClosure_3<BYTECODE, Args2> {
    #[inline]
    pub unsafe fn call<const N: i32, T: Copy, const INDEX: usize, const M: u8>(this: *const Self)
    where
        *mut tuple_9<
            i32,
            i32,
            Args2,
            i32,
            *mut Label,
            *mut Label,
            TupleImpl1_2<i32, i32, Args2, i32, *mut Label, *mut Label>,
        >: Get_22<T, INDEX>,
        BytecodeWriter: EmitOperand<T, M>,
    {
        let offset: i32 = N;
        let value = *<*mut tuple_9<
            i32,
            i32,
            Args2,
            i32,
            *mut Label,
            *mut Label,
            TupleImpl1_2<i32, i32, Args2, i32, *mut Label, *mut Label>,
        > as Get_22<T, INDEX>>::get((*this).arguments_tuple);
        <BytecodeWriter as EmitOperand<T, M>>::emit_operand((*this).this_, value, offset);
    }
}

impl BytecodeWriterEmitClosureSkipUntilOneOfMasked {
    #[inline]
    pub unsafe fn call<const N: i32, T: Copy, const INDEX: usize, const M: u8>(this: *const Self)
    where
        *mut TupleI32U32I32_2: Get_5<T, INDEX>,
        BytecodeWriter: EmitOperand<T, M>,
    {
        let offset: i32 = N;
        let value = *<*mut TupleI32U32I32_2 as Get_5<T, INDEX>>::get((*this).arguments_tuple);
        <BytecodeWriter as EmitOperand<T, M>>::emit_operand((*this).this_, value, offset);
    }
}

impl<const BYTECODE: u8> BytecodeWriterEmitClosureU32<BYTECODE> {
    #[inline]
    pub unsafe fn call<const N: i32, T: Copy, const INDEX: usize, const M: u8>(this: *const Self)
    where
        *mut TupleI32U32I32_3: Get_21<T, INDEX>,
        BytecodeWriter: EmitOperand<T, M>,
    {
        let offset: i32 = N;
        let value = *<*mut TupleI32U32I32_3 as Get_21<T, INDEX>>::get((*this).arguments_tuple);
        <BytecodeWriter as EmitOperand<T, M>>::emit_operand((*this).this_, value, offset);
    }
}

impl BytecodeWriterEmitClosureSkipUntilOneOfMasked3 {
    #[inline]
    pub unsafe fn call<const N: i32, T: Copy, const INDEX: usize, const M: u8>(this: *const Self)
    where
        *mut TupleI32ByteArrayI32: Get_13<T, INDEX>,
        BytecodeWriter: EmitOperand<T, M>,
    {
        let offset: i32 = N;
        let value = *<*mut TupleI32ByteArrayI32 as Get_13<T, INDEX>>::get((*this).arguments_tuple);
        <BytecodeWriter as EmitOperand<T, M>>::emit_operand((*this).this_, value, offset);
    }
}

impl<const BYTECODE: u8, Args0: Copy> BytecodeWriterEmitClosureLabel<BYTECODE, Args0> {
    #[inline]
    pub unsafe fn call<const N: i32, T: Copy, const INDEX: usize, const M: u8>(this: *const Self)
    where
        *mut tuple_3<Args0, Args0, *mut Label>: Get<*mut T, INDEX, Args0, Args0, *mut Label>,
        BytecodeWriter: EmitOperand<T, M>,
    {
        let offset: i32 = N;
        let value = *<*mut tuple_3<Args0, Args0, *mut Label> as Get<*mut T, INDEX, Args0, Args0, *mut Label>>::get(
            (*this).arguments_tuple,
        );
        <BytecodeWriter as EmitOperand<T, M>>::emit_operand((*this).this_, value, offset);
    }
}

impl BytecodeWriterEmitClosureCheckNotCharacterAfterMinusAnd {
    #[inline]
    pub unsafe fn call<const N: i32, T: Copy, const INDEX: usize, const M: u8>(this: *const Self)
    where
        *mut TupleU16U16Label: Get_3<*mut T, INDEX, u16, u16, u16, *mut Label>,
        BytecodeWriter: EmitOperand<T, M>,
    {
        let offset: i32 = N;
        let value =
            *<*mut TupleU16U16Label as Get_3<*mut T, INDEX, u16, u16, u16, *mut Label>>::get((*this).arguments_tuple);
        <BytecodeWriter as EmitOperand<T, M>>::emit_operand((*this).this_, value, offset);
    }
}

pub type BytecodeWriterEmitClosureWriteCurrentPositionToRegister =
    BytecodeWriterEmitClosure<{ Bytecode::WriteCurrentPositionToRegister as u8 }, i32, i32>;

pub type BytecodeWriterEmitClosureSetRegister = BytecodeWriterEmitClosure<{ Bytecode::SetRegister as u8 }, i32, i32>;

pub type BytecodeWriterEmitClosureClearRegisters =
    BytecodeWriterEmitClosure<{ Bytecode::ClearRegisters as u8 }, i32, i32>;

pub type BytecodeWriterEmitClosureAdvanceRegister =
    BytecodeWriterEmitClosure<{ Bytecode::AdvanceRegister as u8 }, i32, i32>;

pub type BytecodeWriterEmitClosureCheckCharacterLT =
    BytecodeWriterEmitClosure<{ Bytecode::CheckCharacterLT as u8 }, u16, *mut Label>;

pub type BytecodeWriterEmitClosureCheckCharacterGT =
    BytecodeWriterEmitClosure<{ Bytecode::CheckCharacterGT as u8 }, u16, *mut Label>;

pub type BytecodeWriterEmitClosureCheckNotCharacter =
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotCharacter as u8 }, u32, *mut Label>;

pub type BytecodeWriterEmitClosureCheck4Chars =
    BytecodeWriterEmitClosure<{ Bytecode::Check4Chars as u8 }, u32, *mut Label>;

pub type BytecodeWriterEmitClosureCheckNot4Chars =
    BytecodeWriterEmitClosure<{ Bytecode::CheckNot4Chars as u8 }, u32, *mut Label>;

pub type BytecodeWriterEmitClosureCheckCharacter =
    BytecodeWriterEmitClosure<{ Bytecode::CheckCharacter as u8 }, u32, *mut Label>;

pub type BytecodeWriterEmitClosureSkipUntilBitInTable =
    BytecodeWriterEmitClosure_3<{ Bytecode::SkipUntilBitInTable as u8 }, Handle<ByteArray>>;

pub type BytecodeWriterEmitClosureCheckNotBackRefNoCaseUnicodeBackward =
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }, i32, *mut Label>;

pub type BytecodeWriterEmitClosureCheckNotBackRefNoCase =
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotBackRefNoCase as u8 }, i32, *mut Label>;

pub type BytecodeWriterEmitClosureCheckAtStart =
    BytecodeWriterEmitClosure<{ Bytecode::CheckAtStart as u8 }, i32, *mut Label>;

pub type BytecodeWriterEmitClosureCheckNotBackRefNoCaseBackward =
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }, i32, *mut Label>;

pub type BytecodeWriterEmitClosureCheckPosition =
    BytecodeWriterEmitClosure<{ Bytecode::CheckPosition as u8 }, i32, *mut Label>;

pub type BytecodeWriterEmitClosureIfRegisterEqPos =
    BytecodeWriterEmitClosure<{ Bytecode::IfRegisterEqPos as u8 }, i32, *mut Label>;

pub type BytecodeWriterEmitClosureAdvanceCpAndGoto =
    BytecodeWriterEmitClosure<{ Bytecode::AdvanceCpAndGoto as u8 }, i32, *mut Label>;

pub type BytecodeWriterEmitClosureCheckNotBackRefNoCaseUnicode =
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }, i32, *mut Label>;

pub type BytecodeWriterEmitClosureCheckNotAtStart =
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotAtStart as u8 }, i32, *mut Label>;

pub type BytecodeWriterEmitClosureCheckNotBackRefBackward =
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotBackRefBackward as u8 }, i32, *mut Label>;

pub type BytecodeWriterEmitClosureCheckNotBackRef =
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotBackRef as u8 }, i32, *mut Label>;

pub type BytecodeWriterEmitClosureCheckSpecialClassRanges =
    BytecodeWriterEmitClosure<{ Bytecode::CheckSpecialClassRanges as u8 }, StandardCharacterSet, *mut Label>;

pub type BytecodeWriterEmitClosureCheckBitInTable =
    BytecodeWriterEmitClosure<{ Bytecode::CheckBitInTable as u8 }, *mut Label, Handle<ByteArray>>;

pub type BytecodeWriterEmitClosurePushRegister =
    BytecodeWriterEmitClosure<{ Bytecode::PushRegister as u8 }, i32, StackCheckFlag>;

impl BytecodeWriter {
    pub unsafe fn get_checked_basic_operand_value_char(this: *mut Self, value: u32) -> u16 { value as u16 }

    pub unsafe fn get_checked_basic_operand_value_register(this: *mut Self, value: i32) -> u16 { value as u16 }

    pub unsafe fn get_checked_basic_operand_value_stack_check_flag(this: *mut Self, value: StackCheckFlag) -> u8 {
        value as u8
    }
}

pub trait EmitOperand<T, const OPERAND_TYPE: u8>: Sized {
    unsafe fn emit_operand(this: *mut BytecodeWriter, value: T, offset: i32);
}

impl BytecodeWriter {
    pub unsafe fn emit_operand_char(this: *mut Self, value: u32, offset: i32) {
        Self::emit_with_value::<u16>(this, Self::get_checked_basic_operand_value_char(this, value), offset);
    }

    pub unsafe fn emit_operand_jump_target(this: *mut Self, value: u32, offset: i32) {
        MapI32I32PairZoneAllocator::emplace::<*mut i32, *mut i32, i32, i32, (), ()>(
            &raw mut (*this).jump_edges.base,
            &mut (*this).pc.wrapping_add(offset),
            &mut (value as i32),
        );
        Self::emit_with_value::<u32>(this, Self::get_checked_basic_operand_value::<u32>(this, value), offset);
    }

    pub unsafe fn emit_operand_register(this: *mut Self, value: i32, offset: i32) {
        Self::emit_with_value::<u16>(this, Self::get_checked_basic_operand_value_register(this, value), offset);
    }

    pub unsafe fn emit_operand_stack_check_flag(this: *mut Self, value: StackCheckFlag, offset: i32) {
        Self::emit_with_value_u8(this, Self::get_checked_basic_operand_value_stack_check_flag(this, value), offset);
    }
}

impl EmitOperand<i32, { BytecodeOperandType::BoundsCheckOffset as u8 }> for BytecodeWriter {
    #[inline(always)]
    unsafe fn emit_operand(this: *mut Self, value: i32, offset: i32) {
        BytecodeWriter::emit_operand::<i32>(this, value, offset)
    }
}

impl<const N: u8> EmitOperand<u16, N> for BytecodeWriter {
    #[inline(always)]
    unsafe fn emit_operand(this: *mut Self, value: u16, offset: i32) {
        BytecodeWriter::emit_operand::<u16>(this, value, offset)
    }
}

impl<const N: u8> EmitOperand<i16, N> for BytecodeWriter {
    #[inline(always)]
    unsafe fn emit_operand(this: *mut Self, value: i16, offset: i32) {
        BytecodeWriter::emit_operand::<i16>(this, value, offset)
    }
}

impl EmitOperand<i32, { BytecodeOperandType::Int32 as u8 }> for BytecodeWriter {
    #[inline(always)]
    unsafe fn emit_operand(this: *mut Self, value: i32, offset: i32) {
        BytecodeWriter::emit_operand::<i32>(this, value, offset)
    }
}

impl EmitOperand<StandardCharacterSet, { BytecodeOperandType::StandardCharacterSet as u8 }> for BytecodeWriter {
    #[inline(always)]
    unsafe fn emit_operand(this: *mut Self, value: StandardCharacterSet, offset: i32) {
        BytecodeWriter::emit_operand::<StandardCharacterSet>(this, value, offset)
    }
}

impl EmitOperand<u32, { BytecodeOperandType::Uint32 as u8 }> for BytecodeWriter {
    #[inline(always)]
    unsafe fn emit_operand(this: *mut Self, value: u32, offset: i32) {
        BytecodeWriter::emit_operand::<u32>(this, value, offset)
    }
}

impl EmitOperand<u32, { BytecodeOperandType::Char as u8 }> for BytecodeWriter {
    #[inline(always)]
    unsafe fn emit_operand(this: *mut Self, value: u32, offset: i32) {
        BytecodeWriter::emit_operand_char(this, value, offset)
    }
}

impl EmitOperand<i32, { BytecodeOperandType::Int16 as u8 }> for BytecodeWriter {
    #[inline(always)]
    unsafe fn emit_operand(this: *mut Self, value: i32, offset: i32) {
        BytecodeWriter::emit_operand_i32(this, value, offset)
    }
}

impl EmitOperand<i32, { BytecodeOperandType::Offset as u8 }> for BytecodeWriter {
    #[inline(always)]
    unsafe fn emit_operand(this: *mut Self, value: i32, offset: i32) {
        BytecodeWriter::emit_operand_i32(this, value, offset)
    }
}

impl EmitOperand<i32, { BytecodeOperandType::Register as u8 }> for BytecodeWriter {
    #[inline(always)]
    unsafe fn emit_operand(this: *mut Self, value: i32, offset: i32) {
        BytecodeWriter::emit_operand_register(this, value, offset)
    }
}

impl EmitOperand<StackCheckFlag, { BytecodeOperandType::StackCheckFlag as u8 }> for BytecodeWriter {
    #[inline(always)]
    unsafe fn emit_operand(this: *mut Self, value: StackCheckFlag, offset: i32) {
        BytecodeWriter::emit_operand_stack_check_flag(this, value, offset)
    }
}

impl BytecodeWriter {
    pub unsafe fn patch_jump(this: *mut Self, target: i32, absolute_offset: i32) {
        Self::overwrite_value(this, target as u32, absolute_offset);
        *MapI32I32PairZoneAllocator::index(&raw mut (*this).jump_edges.base, &raw const absolute_offset) = target;
    }

    pub unsafe fn emit_operand_label(this: *mut Self, label: *mut Label, offset: i32) {
        let current_pc = (*this).pc.wrapping_add(offset);
        let mut pos: i32 = 0;
        if (*label).is_bound() {
            pos = (*label).pos();
            MapI32I32PairZoneAllocator::emplace::<*const i32, *mut i32, *const i32, *mut i32, (), ()>(
                &raw mut (*this).jump_edges.base,
                &raw const current_pc,
                &raw mut pos,
            );
        } else {
            if (*label).is_linked() {
                pos = (*label).pos();
            }
            Label::link_to(label, current_pc, LabelDistance::Far);
        }
        Self::emit_with_value::<u32>(this, pos as u32, offset);
    }
}

impl EmitOperand<*mut Label, { BytecodeOperandType::JumpTarget as u8 }> for BytecodeWriter {
    #[inline(always)]
    unsafe fn emit_operand(this: *mut Self, label: *mut Label, offset: i32) {
        BytecodeWriter::emit_operand_label(this, label, offset)
    }
}

impl BytecodeWriter {
    pub unsafe fn emit_operand_byte_array(this: *mut Self, table: Handle<ByteArray>, offset: i32) {
        let mut i: i32 = 0;
        while i < RegExpMacroAssembler::TABLE_SIZE {
            let mut byte: u8 = 0;
            for j in 0..BITS_PER_BYTE {
                if <PrimitiveArrayBase<ByteArray, u8>>::get(
                    table.arrow().arrow() as *const PrimitiveArrayBase<ByteArray, u8>,
                    i + j,
                ) != 0
                {
                    byte |= (1i32 << j) as u8;
                }
            }
            Self::emit_with_value_u8(this, byte, offset.wrapping_add(i / BITS_PER_BYTE));
            i += BITS_PER_BYTE;
        }
    }
}

impl EmitOperand<Handle<ByteArray>, { BytecodeOperandType::BitTable as u8 }> for BytecodeWriter {
    #[inline(always)]
    unsafe fn emit_operand(this: *mut Self, table: Handle<ByteArray>, offset: i32) {
        BytecodeWriter::emit_operand_byte_array(this, table, offset)
    }
}

impl BytecodeWriter {
    pub unsafe fn emit_operand_str(this: *mut Self, src: *const u8, offset: i32) {
        // The emitted table operand is 16 bytes long.
        const { assert!(RegExpMacroAssembler::TABLE_SIZE / BITS_PER_BYTE == 16) };
        let cursor = src as *const u32;
        for i in 0..WORD_COUNT {
            Self::emit_with_value::<u32>(this, *cursor.offset(i as isize), offset.wrapping_add(i * INT32_SIZE));
        }
    }
}

pub const WORD_COUNT: i32 = RegExpMacroAssembler::TABLE_SIZE / (BITS_PER_BYTE * INT32_SIZE);

impl BytecodeGenerator {
    pub unsafe fn emit_4<Args0: Copy, const BYTECODE: u8, const N: u8, const M: i32, const K: i32>(
        this: *mut Self,
        args: Args0,
        args_2: *mut Label,
    ) where
        BytecodeWriter: EmitOperand<Args0, N>,
    {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label =
            BytecodeGeneratorEmitClosure::<BYTECODE, Args0, *mut Label> { this_: this, _of: std::marker::PhantomData };
        BytecodeWriter::emit::<Args0, *mut Label, BYTECODE, N, { BytecodeOperandType::JumpTarget as u8 }, M, K>(
            &raw mut (*this).base_bytecode_writer,
            BytecodeGeneratorEmitClosure::<BYTECODE, Args0, *mut Label>::call::<Args0>(&raw const fix_label, args),
            BytecodeGeneratorEmitClosure::<BYTECODE, Args0, *mut Label>::call_label(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn emit<Args0: Copy, const BYTECODE: u8, const N: u8, const M: i32>(this: *mut Self, args: Args0)
    where
        BytecodeWriter: EmitOperand<Args0, N>,
        BytecodeGeneratorEmitClosure_3<BYTECODE, Args0>: Call<Args0>,
    {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label =
            BytecodeGeneratorEmitClosure_3::<BYTECODE, Args0> { this_: this, _of: std::marker::PhantomData };
        BytecodeWriter::emit_3::<Args0, BYTECODE, N, M>(
            &raw mut (*this).base_bytecode_writer,
            <BytecodeGeneratorEmitClosure_3<BYTECODE, Args0> as Call<Args0>>::call(&raw const fix_label, args),
        );
    }

    pub unsafe fn emit_i32<Args1: Copy, const BYTECODE: u8, const N: u8>(this: *mut Self, args: i32, args_2: Args1)
    where
        BytecodeWriter: EmitOperand<Args1, N>,
    {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label =
            BytecodeGeneratorEmitClosure::<BYTECODE, i32, Args1> { this_: this, _of: std::marker::PhantomData };
        BytecodeWriter::emit::<i32, Args1, BYTECODE, { BytecodeOperandType::Register as u8 }, N, 2, 4>(
            &raw mut (*this).base_bytecode_writer,
            BytecodeGeneratorEmitClosure::<BYTECODE, i32, Args1>::call::<i32>(&raw const fix_label, args),
            BytecodeGeneratorEmitClosure::<BYTECODE, i32, Args1>::call::<Args1>(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn emit_label<
        Args0: Copy,
        const BYTECODE: u8,
        const N: u8,
        const M: u8,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: *mut Label,
    ) where
        BytecodeWriter: EmitOperand<Args0, N> + EmitOperand<Args0, M>,
    {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label =
            BytecodeGeneratorEmitClosureLabel::<BYTECODE, Args0> { this_: this, _of: std::marker::PhantomData };
        BytecodeWriter::emit_label::<Args0, BYTECODE, N, M, K, L, N2>(
            &raw mut (*this).base_bytecode_writer,
            BytecodeGeneratorEmitClosureLabel::<BYTECODE, Args0>::call(&raw const fix_label, args),
            BytecodeGeneratorEmitClosureLabel::<BYTECODE, Args0>::call(&raw const fix_label, args_2),
            BytecodeGeneratorEmitClosureLabel::<BYTECODE, Args0>::call_label(&raw const fix_label, args_3),
        );
    }

    pub unsafe fn emit_2<const BYTECODE: u8>(this: *mut Self) {
        // Converts nullptr labels into our internal backtrack label.
        BytecodeWriter::emit_2::<BYTECODE>(&raw mut (*this).base_bytecode_writer);
    }

    pub unsafe fn emit_3<
        Args2: Copy,
        const BYTECODE: u8,
        const N: u8,
        const M: i32,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: Args2,
        args_4: i32,
        args_5: *mut Label,
        args_6: *mut Label,
    ) where
        BytecodeWriter: EmitOperand<Args2, N>,
    {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label =
            BytecodeGeneratorEmitClosure_2::<BYTECODE, Args2> { this_: this, _of: std::marker::PhantomData };
        BytecodeWriter::emit_4::<Args2, BYTECODE, N, M, K, L, N2>(
            &raw mut (*this).base_bytecode_writer,
            BytecodeGeneratorEmitClosure_2::<BYTECODE, Args2>::call::<i32>(&raw const fix_label, args),
            BytecodeGeneratorEmitClosure_2::<BYTECODE, Args2>::call::<i32>(&raw const fix_label, args_2),
            BytecodeGeneratorEmitClosure_2::<BYTECODE, Args2>::call::<Args2>(&raw const fix_label, args_3),
            BytecodeGeneratorEmitClosure_2::<BYTECODE, Args2>::call::<i32>(&raw const fix_label, args_4),
            BytecodeGeneratorEmitClosure_2::<BYTECODE, Args2>::call_label(&raw const fix_label, args_5),
            BytecodeGeneratorEmitClosure_2::<BYTECODE, Args2>::call_label(&raw const fix_label, args_6),
        );
    }

    pub unsafe fn emit_u32<const BYTECODE: u8, const N: u8>(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: u32,
        args_4: u32,
        args_5: i32,
        args_6: *mut Label,
        args_7: *mut Label,
    ) where
        BytecodeWriter: EmitOperand<u32, N>,
    {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label = BytecodeGeneratorEmitClosureU32::<BYTECODE> { this_: this };
        BytecodeWriter::emit_u32::<BYTECODE, N>(
            &raw mut (*this).base_bytecode_writer,
            BytecodeGeneratorEmitClosureU32::<BYTECODE>::call::<i32>(&raw const fix_label, args),
            BytecodeGeneratorEmitClosureU32::<BYTECODE>::call::<i32>(&raw const fix_label, args_2),
            BytecodeGeneratorEmitClosureU32::<BYTECODE>::call::<u32>(&raw const fix_label, args_3),
            BytecodeGeneratorEmitClosureU32::<BYTECODE>::call::<u32>(&raw const fix_label, args_4),
            BytecodeGeneratorEmitClosureU32::<BYTECODE>::call::<i32>(&raw const fix_label, args_5),
            BytecodeGeneratorEmitClosureU32::<BYTECODE>::call_label(&raw const fix_label, args_6),
            BytecodeGeneratorEmitClosureU32::<BYTECODE>::call_label(&raw const fix_label, args_7),
        );
    }

    pub unsafe fn emit_label_check_bit_in_table(this: *mut Self, args: *mut Label, args_2: Handle<ByteArray>) {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label = BytecodeGeneratorEmitClosureCheckBitInTable { this_: this, _of: std::marker::PhantomData };
        BytecodeWriter::emit::<
            *mut Label,
            Handle<ByteArray>,
            { Bytecode::CheckBitInTable as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
            { BytecodeOperandType::BitTable as u8 },
            4,
            8,
        >(
            &raw mut (*this).base_bytecode_writer,
            BytecodeGeneratorEmitClosureCheckBitInTable::call_label(&raw const fix_label, args),
            BytecodeGeneratorEmitClosureCheckBitInTable::call::<Handle<ByteArray>>(&raw const fix_label, args_2),
        );
    }

    pub unsafe fn emit_u16(this: *mut Self, args: u16, args_2: u16, args_3: u16, args_4: *mut Label) {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label = BytecodeGeneratorEmitClosureCheckNotCharacterAfterMinusAnd { this_: this };
        BytecodeWriter::emit_u16(
            &raw mut (*this).base_bytecode_writer,
            BytecodeGeneratorEmitClosureCheckNotCharacterAfterMinusAnd::call_u16(&raw const fix_label, args),
            BytecodeGeneratorEmitClosureCheckNotCharacterAfterMinusAnd::call_u16(&raw const fix_label, args_2),
            BytecodeGeneratorEmitClosureCheckNotCharacterAfterMinusAnd::call_u16(&raw const fix_label, args_3),
            BytecodeGeneratorEmitClosureCheckNotCharacterAfterMinusAnd::call_label(&raw const fix_label, args_4),
        );
    }

    pub unsafe fn emit_u32_skip_until_one_of_masked(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: u32,
        args_4: u32,
        args_5: i32,
        args_6: u32,
        args_7: u32,
        args_8: u32,
        args_9: u32,
        args_10: *mut Label,
        args_11: *mut Label,
        args_12: *mut Label,
    ) {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label = BytecodeGeneratorEmitClosureSkipUntilOneOfMasked { this_: this };
        BytecodeWriter::emit_u32_skip_until_one_of_masked(
            &raw mut (*this).base_bytecode_writer,
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked::call::<i32>(&raw const fix_label, args),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked::call::<i32>(&raw const fix_label, args_2),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked::call::<u32>(&raw const fix_label, args_3),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked::call::<u32>(&raw const fix_label, args_4),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked::call::<i32>(&raw const fix_label, args_5),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked::call::<u32>(&raw const fix_label, args_6),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked::call::<u32>(&raw const fix_label, args_7),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked::call::<u32>(&raw const fix_label, args_8),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked::call::<u32>(&raw const fix_label, args_9),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked::call_label(&raw const fix_label, args_10),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked::call_label(&raw const fix_label, args_11),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked::call_label(&raw const fix_label, args_12),
        );
    }

    pub unsafe fn emit_byte_array(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: Handle<ByteArray>,
        args_4: i32,
        args_5: *mut Label,
        args_6: i32,
        args_7: u32,
        args_8: u32,
        args_9: i32,
        args_10: i32,
        args_11: i32,
        args_12: u32,
        args_13: u32,
        args_14: *mut Label,
        args_15: u32,
        args_16: u32,
        args_17: *mut Label,
        args_18: u32,
        args_19: u32,
        args_20: *mut Label,
    ) {
        // Converts nullptr labels into our internal backtrack label.
        let fix_label = BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3 { this_: this };
        BytecodeWriter::emit_byte_array(
            &raw mut (*this).base_bytecode_writer,
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call::<i32>(&raw const fix_label, args),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call::<i32>(&raw const fix_label, args_2),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call::<Handle<ByteArray>>(&raw const fix_label, args_3),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call::<i32>(&raw const fix_label, args_4),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call_label(&raw const fix_label, args_5),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call::<i32>(&raw const fix_label, args_6),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call::<u32>(&raw const fix_label, args_7),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call::<u32>(&raw const fix_label, args_8),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call::<i32>(&raw const fix_label, args_9),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call::<i32>(&raw const fix_label, args_10),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call::<i32>(&raw const fix_label, args_11),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call::<u32>(&raw const fix_label, args_12),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call::<u32>(&raw const fix_label, args_13),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call_label(&raw const fix_label, args_14),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call::<u32>(&raw const fix_label, args_15),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call::<u32>(&raw const fix_label, args_16),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call_label(&raw const fix_label, args_17),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call::<u32>(&raw const fix_label, args_18),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call::<u32>(&raw const fix_label, args_19),
            BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3::call_label(&raw const fix_label, args_20),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorEmitClosure<const BYTECODE: u8, Args0, Args1> {
    pub this_: *mut BytecodeGenerator,
    pub _of: std::marker::PhantomData<(Args0, Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorEmitClosureLabel<const BYTECODE: u8, Args0> {
    pub this_: *mut BytecodeGenerator,
    pub _of: std::marker::PhantomData<Args0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorEmitClosure_2<const BYTECODE: u8, Args2> {
    pub this_: *mut BytecodeGenerator,
    pub _of: std::marker::PhantomData<Args2>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorEmitClosure_3<const BYTECODE: u8, Args0> {
    pub this_: *mut BytecodeGenerator,
    pub _of: std::marker::PhantomData<Args0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorEmitClosureU32<const BYTECODE: u8> {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3 {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorEmitClosureSkipUntilOneOfMasked {
    pub this_: *mut BytecodeGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorEmitClosureCheckNotCharacterAfterMinusAnd {
    pub this_: *mut BytecodeGenerator,
}

impl<const BYTECODE: u8> BytecodeGeneratorEmitClosure_3<BYTECODE, i32> {
    #[inline]
    pub unsafe fn call(this: *const Self, arg: i32) -> i32 { arg }
}

impl<const BYTECODE: u8, Args0: Copy, Args1: Copy> BytecodeGeneratorEmitClosure<BYTECODE, Args0, Args1> {
    #[inline]
    pub unsafe fn call<arg_auto: Copy>(this: *const Self, arg: arg_auto) -> arg_auto { arg }

    #[inline]
    pub unsafe fn call_label(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack }
    }
}

impl<const BYTECODE: u8, Args2: Copy> BytecodeGeneratorEmitClosure_2<BYTECODE, Args2> {
    #[inline]
    pub unsafe fn call<arg_auto: Copy>(this: *const Self, arg: arg_auto) -> arg_auto { arg }

    #[inline]
    pub unsafe fn call_label(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack }
    }
}

impl BytecodeGeneratorEmitClosureSkipUntilOneOfMasked {
    #[inline]
    pub unsafe fn call<arg_auto: Copy>(this: *const Self, arg: arg_auto) -> arg_auto { arg }

    #[inline]
    pub unsafe fn call_label(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack }
    }
}

impl<const BYTECODE: u8> BytecodeGeneratorEmitClosureU32<BYTECODE> {
    #[inline]
    pub unsafe fn call<arg_auto: Copy>(this: *const Self, arg: arg_auto) -> arg_auto { arg }

    #[inline]
    pub unsafe fn call_label(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack }
    }
}

impl BytecodeGeneratorEmitClosureSkipUntilOneOfMasked3 {
    #[inline]
    pub unsafe fn call<arg_auto: Copy>(this: *const Self, arg: arg_auto) -> arg_auto { arg }

    #[inline]
    pub unsafe fn call_label(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack }
    }
}

impl<const BYTECODE: u8, Args0: Copy> BytecodeGeneratorEmitClosureLabel<BYTECODE, Args0> {
    #[inline]
    pub unsafe fn call(this: *const Self, arg: Args0) -> Args0 { arg }

    #[inline]
    pub unsafe fn call_label(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack }
    }
}

impl BytecodeGeneratorEmitClosureCheckNotCharacterAfterMinusAnd {
    #[inline]
    pub unsafe fn call_u16(this: *const Self, arg: u16) -> u16 { arg }

    #[inline]
    pub unsafe fn call_label(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack }
    }
}

impl<const BYTECODE: u8> BytecodeGeneratorEmitClosure_3<BYTECODE, *mut Label> {
    #[inline]
    pub unsafe fn call_label(this: *const Self, arg: *mut Label) -> *mut Label {
        let l = arg;
        if !l.is_null() { l } else { &raw mut (*(*this).this_).backtrack }
    }
}

pub type BytecodeGeneratorEmitClosureCheckCharacterLT =
    BytecodeGeneratorEmitClosure<{ Bytecode::CheckCharacterLT as u8 }, u16, *mut Label>;

pub type BytecodeGeneratorEmitClosureSkipUntilBitInTable =
    BytecodeGeneratorEmitClosure_2<{ Bytecode::SkipUntilBitInTable as u8 }, Handle<ByteArray>>;

pub type BytecodeGeneratorEmitClosureSetRegister =
    BytecodeGeneratorEmitClosure<{ Bytecode::SetRegister as u8 }, i32, i32>;

pub type BytecodeGeneratorEmitClosureIfRegisterEqPos =
    BytecodeGeneratorEmitClosure<{ Bytecode::IfRegisterEqPos as u8 }, i32, *mut Label>;

pub type BytecodeGeneratorEmitClosureCheckNotBackRefNoCaseUnicodeBackward =
    BytecodeGeneratorEmitClosure<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }, i32, *mut Label>;

pub type BytecodeGeneratorEmitClosureAdvanceCpAndGoto =
    BytecodeGeneratorEmitClosure<{ Bytecode::AdvanceCpAndGoto as u8 }, i32, *mut Label>;

pub type BytecodeGeneratorEmitClosureCheckNotBackRefNoCase =
    BytecodeGeneratorEmitClosure<{ Bytecode::CheckNotBackRefNoCase as u8 }, i32, *mut Label>;

pub type BytecodeGeneratorEmitClosureWriteCurrentPositionToRegister =
    BytecodeGeneratorEmitClosure<{ Bytecode::WriteCurrentPositionToRegister as u8 }, i32, i32>;

pub type BytecodeGeneratorEmitClosureCheckCharacterGT =
    BytecodeGeneratorEmitClosure<{ Bytecode::CheckCharacterGT as u8 }, u16, *mut Label>;

pub type BytecodeGeneratorEmitClosureClearRegisters =
    BytecodeGeneratorEmitClosure<{ Bytecode::ClearRegisters as u8 }, i32, i32>;

pub type BytecodeGeneratorEmitClosureCheckPosition =
    BytecodeGeneratorEmitClosure<{ Bytecode::CheckPosition as u8 }, i32, *mut Label>;

pub type BytecodeGeneratorEmitClosureCheckCharacter =
    BytecodeGeneratorEmitClosure<{ Bytecode::CheckCharacter as u8 }, u32, *mut Label>;

pub type BytecodeGeneratorEmitClosureAdvanceRegister =
    BytecodeGeneratorEmitClosure<{ Bytecode::AdvanceRegister as u8 }, i32, i32>;

pub type BytecodeGeneratorEmitClosureCheckNot4Chars =
    BytecodeGeneratorEmitClosure<{ Bytecode::CheckNot4Chars as u8 }, u32, *mut Label>;

pub type BytecodeGeneratorEmitClosureCheckNotBackRef =
    BytecodeGeneratorEmitClosure<{ Bytecode::CheckNotBackRef as u8 }, i32, *mut Label>;

pub type BytecodeGeneratorEmitClosureCheckAtStart =
    BytecodeGeneratorEmitClosure<{ Bytecode::CheckAtStart as u8 }, i32, *mut Label>;

pub type BytecodeGeneratorEmitClosurePushRegister =
    BytecodeGeneratorEmitClosure<{ Bytecode::PushRegister as u8 }, i32, StackCheckFlag>;

pub type BytecodeGeneratorEmitClosureCheckNotCharacter =
    BytecodeGeneratorEmitClosure<{ Bytecode::CheckNotCharacter as u8 }, u32, *mut Label>;

pub type BytecodeGeneratorEmitClosureCheckNotBackRefBackward =
    BytecodeGeneratorEmitClosure<{ Bytecode::CheckNotBackRefBackward as u8 }, i32, *mut Label>;

pub type BytecodeGeneratorEmitClosureCheckSpecialClassRanges =
    BytecodeGeneratorEmitClosure<{ Bytecode::CheckSpecialClassRanges as u8 }, StandardCharacterSet, *mut Label>;

pub type BytecodeGeneratorEmitClosureCheckNotBackRefNoCaseUnicode =
    BytecodeGeneratorEmitClosure<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }, i32, *mut Label>;

pub type BytecodeGeneratorEmitClosureCheck4Chars =
    BytecodeGeneratorEmitClosure<{ Bytecode::Check4Chars as u8 }, u32, *mut Label>;

pub type BytecodeGeneratorEmitClosureCheckNotAtStart =
    BytecodeGeneratorEmitClosure<{ Bytecode::CheckNotAtStart as u8 }, i32, *mut Label>;

pub type BytecodeGeneratorEmitClosureCheckNotBackRefNoCaseBackward =
    BytecodeGeneratorEmitClosure<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }, i32, *mut Label>;

pub type BytecodeGeneratorEmitClosureCheckBitInTable =
    BytecodeGeneratorEmitClosure<{ Bytecode::CheckBitInTable as u8 }, *mut Label, Handle<ByteArray>>;

pub trait Call<Args0>: Sized {
    unsafe fn call(this: *const Self, arg: Args0) -> Args0;
}

impl<const BYTECODE: u8> Call<i32> for BytecodeGeneratorEmitClosure_3<BYTECODE, i32> {
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: i32) -> i32 {
        BytecodeGeneratorEmitClosure_3::<BYTECODE, i32>::call(this, arg)
    }
}

impl<const BYTECODE: u8> Call<*mut Label> for BytecodeGeneratorEmitClosure_3<BYTECODE, *mut Label> {
    #[inline(always)]
    unsafe fn call(this: *const Self, arg: *mut Label) -> *mut Label {
        BytecodeGeneratorEmitClosure_3::<BYTECODE, *mut Label>::call_label(this, arg)
    }
}

impl BytecodeGenerator {
    pub unsafe fn bind(this: *mut Self, l: *mut Label) {
        (*this).advance_current_end = Self::INVALID_PC;
        if (*l).is_linked() {
            let mut pos = (*l).pos();
            while pos != 0 {
                let mut fixup = pos;
                pos = *(ZoneVector::<u8>::data(&raw mut (*this).base_bytecode_writer.buffer).offset(fixup as isize)
                    as *mut i32);
                BytecodeWriter::overwrite_value(
                    &raw mut (*this).base_bytecode_writer,
                    (*this).base_bytecode_writer.pc as u32,
                    fixup,
                );
                MapI32I32PairZoneAllocator::emplace::<*mut i32, *mut i32, *mut i32, *mut i32, (), ()>(
                    BytecodeWriter::jump_edges(&raw mut (*this).base_bytecode_writer)
                        as *mut MapI32I32PairZoneAllocator,
                    &raw mut fixup,
                    &raw mut (*this).base_bytecode_writer.pc,
                );
            }
        }
        Label::bind_to(l, (*this).base_bytecode_writer.pc);
    }

    pub unsafe fn pop_register(this: *mut Self, register_index: i32) {
        Self::emit::<i32, { Bytecode::PopRegister as u8 }, { BytecodeOperandType::Register as u8 }, 2>(
            this,
            register_index,
        );
    }

    pub unsafe fn push_register(this: *mut Self, register_index: i32, check_stack_limit: StackCheckFlag) {
        Self::emit_i32::<StackCheckFlag, { Bytecode::PushRegister as u8 }, { BytecodeOperandType::StackCheckFlag as u8 }>(
            this,
            register_index,
            check_stack_limit,
        );
    }

    pub unsafe fn write_current_position_to_register(this: *mut Self, register_index: i32, cp_offset: i32) {
        Self::emit_i32::<i32, { Bytecode::WriteCurrentPositionToRegister as u8 }, { BytecodeOperandType::Offset as u8 }>(
            this,
            register_index,
            cp_offset,
        );
    }

    pub unsafe fn clear_registers(this: *mut Self, reg_from: i32, reg_to: i32) {
        Self::emit_i32::<i32, { Bytecode::ClearRegisters as u8 }, { BytecodeOperandType::Register as u8 }>(
            this, reg_from, reg_to,
        );
    }

    pub unsafe fn read_current_position_from_register(this: *mut Self, register_index: i32) {
        Self::emit::<
            i32,
            { Bytecode::ReadCurrentPositionFromRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            2,
        >(this, register_index);
    }

    pub unsafe fn write_stack_pointer_to_register(this: *mut Self, register_index: i32) {
        Self::emit::<i32, { Bytecode::WriteStackPointerToRegister as u8 }, { BytecodeOperandType::Register as u8 }, 2>(
            this,
            register_index,
        );
    }

    pub unsafe fn read_stack_pointer_from_register(this: *mut Self, register_index: i32) {
        Self::emit::<i32, { Bytecode::ReadStackPointerFromRegister as u8 }, { BytecodeOperandType::Register as u8 }, 2>(
            this,
            register_index,
        );
    }

    pub unsafe fn set_current_position_from_end(this: *mut Self, by: i32) {
        Self::emit::<i32, { Bytecode::SetCurrentPositionFromEnd as u8 }, { BytecodeOperandType::Offset as u8 }, 2>(
            this, by,
        );
    }

    pub unsafe fn set_register(this: *mut Self, register_index: i32, to: i32) {
        Self::emit_i32::<i32, { Bytecode::SetRegister as u8 }, { BytecodeOperandType::Int32 as u8 }>(
            this,
            register_index,
            to,
        );
    }

    /// r[reg] += by.
    pub unsafe fn advance_register(this: *mut Self, register_index: i32, by: i32) {
        Self::emit_i32::<i32, { Bytecode::AdvanceRegister as u8 }, { BytecodeOperandType::Offset as u8 }>(
            this,
            register_index,
            by,
        );
    }

    pub unsafe fn pop_current_position(this: *mut Self) {
        Self::emit_2::<{ Bytecode::PopCurrentPosition as u8 }>(this);
    }

    pub unsafe fn push_current_position(this: *mut Self) {
        Self::emit_2::<{ Bytecode::PushCurrentPosition as u8 }>(this);
    }

    pub unsafe fn backtrack(this: *mut Self) {
        let error_code = if RegExpMacroAssembler::can_fallback(this as *const RegExpMacroAssembler) {
            IrregexpResult::RE_FALLBACK_TO_EXPERIMENTAL
        } else {
            IrregexpResult::RE_FAILURE
        } as i32;
        Self::emit::<i32, { Bytecode::Backtrack as u8 }, { BytecodeOperandType::Int16 as u8 }, 2>(this, error_code);
    }

    pub unsafe fn go_to(this: *mut Self, label: *mut Label) {
        if (*this).advance_current_end == (*this).base_bytecode_writer.pc {
            // Fuse the preceding advance_current_position into AdvanceCpAndGoto.
            BytecodeWriter::reset_pc(&raw mut (*this).base_bytecode_writer, (*this).advance_current_start);
            Self::emit_4::<i32, { Bytecode::AdvanceCpAndGoto as u8 }, { BytecodeOperandType::Offset as u8 }, 2, 4>(
                this,
                (*this).advance_current_offset,
                label,
            );
            (*this).advance_current_end = Self::INVALID_PC;
        } else {
            Self::emit::<*mut Label, { Bytecode::GoTo as u8 }, { BytecodeOperandType::JumpTarget as u8 }, 4>(
                this, label,
            );
        }
    }

    pub unsafe fn push_backtrack(this: *mut Self, label: *mut Label) {
        Self::emit::<*mut Label, { Bytecode::PushBacktrack as u8 }, { BytecodeOperandType::JumpTarget as u8 }, 4>(
            this, label,
        );
    }

    pub unsafe fn succeed(this: *mut Self) -> bool {
        Self::emit_2::<{ Bytecode::Succeed as u8 }>(this);
        // Restart matching for global regexp not supported.
        false
    }

    pub unsafe fn fail(this: *mut Self) { Self::emit_2::<{ Bytecode::Fail as u8 }>(this); }

    /// Signed cp change.
    pub unsafe fn advance_current_position(this: *mut Self, by: i32) {
        (*this).advance_current_start = (*this).base_bytecode_writer.pc;
        (*this).advance_current_offset = by;
        Self::emit::<i32, { Bytecode::AdvanceCurrentPosition as u8 }, { BytecodeOperandType::Offset as u8 }, 2>(
            this, by,
        );
        (*this).advance_current_end = (*this).base_bytecode_writer.pc;
    }

    pub unsafe fn check_fixed_length_loop(this: *mut Self, on_tos_equals_current_position: *mut Label) {
        Self::emit::<*mut Label, { Bytecode::CheckFixedLengthLoop as u8 }, { BytecodeOperandType::JumpTarget as u8 }, 4>(
            this,
            on_tos_equals_current_position,
        );
    }

    pub unsafe fn check_position(this: *mut Self, cp_offset: i32, on_outside_input: *mut Label) {
        Self::emit_4::<i32, { Bytecode::CheckPosition as u8 }, { BytecodeOperandType::Offset as u8 }, 2, 4>(
            this,
            cp_offset,
            on_outside_input,
        );
    }

    pub unsafe fn check_special_class_ranges(this: *mut Self, type_: StandardCharacterSet, on_no_match: *mut Label) {
        Self::emit_4::<
            StandardCharacterSet,
            { Bytecode::CheckSpecialClassRanges as u8 },
            { BytecodeOperandType::StandardCharacterSet as u8 },
            1,
            4,
        >(this, type_, on_no_match);
    }

    pub unsafe fn load_current_character_impl(
        this: *mut Self,
        cp_offset: i32,
        on_failure: *mut Label,
        check_bounds: bool,
        characters: i32,
        bounds_check_offset: i32,
    ) {
        check!(
            is_in_range(cp_offset, RegExpMacroAssembler::MIN_CP_OFFSET, RegExpMacroAssembler::MAX_CP_OFFSET),
            c"base::IsInRange(cp_offset, kMinCPOffset, kMaxCPOffset)"
        );
        if check_bounds {
            if characters == 4 {
                Self::emit_label::<
                    i32,
                    { Bytecode::Load4CurrentChars as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::BoundsCheckOffset as u8 },
                    2,
                    4,
                    8,
                >(this, cp_offset, bounds_check_offset, on_failure);
            } else if characters == 2 {
                Self::emit_label::<
                    i32,
                    { Bytecode::Load2CurrentChars as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::BoundsCheckOffset as u8 },
                    2,
                    4,
                    8,
                >(this, cp_offset, bounds_check_offset, on_failure);
            } else {
                Self::emit_label::<
                    i32,
                    { Bytecode::LoadCurrentCharacter as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::BoundsCheckOffset as u8 },
                    2,
                    4,
                    8,
                >(this, cp_offset, bounds_check_offset, on_failure);
            }
        } else if characters == 4 {
            Self::emit::<i32, { Bytecode::Load4CurrentCharsUnchecked as u8 }, { BytecodeOperandType::Offset as u8 }, 2>(
                this, cp_offset,
            );
        } else if characters == 2 {
            Self::emit::<i32, { Bytecode::Load2CurrentCharsUnchecked as u8 }, { BytecodeOperandType::Offset as u8 }, 2>(
                this, cp_offset,
            );
        } else {
            Self::emit::<
                i32,
                { Bytecode::LoadCurrentCharacterUnchecked as u8 },
                { BytecodeOperandType::Offset as u8 },
                2,
            >(this, cp_offset);
        }
    }

    pub unsafe fn check_character_lt(this: *mut Self, limit: u16, on_less: *mut Label) {
        Self::emit_4::<u16, { Bytecode::CheckCharacterLT as u8 }, { BytecodeOperandType::Char as u8 }, 2, 4>(
            this, limit, on_less,
        );
    }

    pub unsafe fn check_character_gt(this: *mut Self, limit: u16, on_greater: *mut Label) {
        Self::emit_4::<u16, { Bytecode::CheckCharacterGT as u8 }, { BytecodeOperandType::Char as u8 }, 2, 4>(
            this, limit, on_greater,
        );
    }

    pub unsafe fn check_character(this: *mut Self, c: u32, on_equal: *mut Label) {
        if c > MAX_SINGLE_CHAR_VALUE as u32 {
            Self::emit_4::<u32, { Bytecode::Check4Chars as u8 }, { BytecodeOperandType::Uint32 as u8 }, 4, 8>(
                this, c, on_equal,
            );
        } else {
            Self::emit_4::<u32, { Bytecode::CheckCharacter as u8 }, { BytecodeOperandType::Char as u8 }, 2, 4>(
                this, c, on_equal,
            );
        }
    }

    pub unsafe fn check_at_start(this: *mut Self, cp_offset: i32, on_at_start: *mut Label) {
        Self::emit_4::<i32, { Bytecode::CheckAtStart as u8 }, { BytecodeOperandType::Offset as u8 }, 2, 4>(
            this,
            cp_offset,
            on_at_start,
        );
    }

    pub unsafe fn check_not_at_start(this: *mut Self, cp_offset: i32, on_not_at_start: *mut Label) {
        Self::emit_4::<i32, { Bytecode::CheckNotAtStart as u8 }, { BytecodeOperandType::Offset as u8 }, 2, 4>(
            this,
            cp_offset,
            on_not_at_start,
        );
    }

    pub unsafe fn check_not_character(this: *mut Self, c: u32, on_not_equal: *mut Label) {
        if c > MAX_SINGLE_CHAR_VALUE as u32 {
            Self::emit_4::<u32, { Bytecode::CheckNot4Chars as u8 }, { BytecodeOperandType::Uint32 as u8 }, 4, 8>(
                this,
                c,
                on_not_equal,
            );
        } else {
            Self::emit_4::<u32, { Bytecode::CheckNotCharacter as u8 }, { BytecodeOperandType::Char as u8 }, 2, 4>(
                this,
                c,
                on_not_equal,
            );
        }
    }

    pub unsafe fn check_character_after_and(this: *mut Self, c: u32, mask: u32, on_equal: *mut Label) {
        // TODO(pthier): This is super hacky. We could still check for 4 characters
        // (with the last 2 being 0 after masking them), but not emit AndCheck4Chars.
        // This is rather confusing and should be changed.
        if c > MAX_SINGLE_CHAR_VALUE as u32 {
            Self::emit_label::<
                u32,
                { Bytecode::AndCheck4Chars as u8 },
                { BytecodeOperandType::Uint32 as u8 },
                { BytecodeOperandType::Uint32 as u8 },
                4,
                8,
                12,
            >(this, c, mask, on_equal);
        } else {
            Self::emit_label::<
                u32,
                { Bytecode::CheckCharacterAfterAnd as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::Uint32 as u8 },
                2,
                4,
                8,
            >(this, c, mask, on_equal);
        }
    }

    pub unsafe fn check_not_character_after_and(this: *mut Self, c: u32, mask: u32, on_not_equal: *mut Label) {
        // TODO(pthier): This is super hacky. We could still check for 4 characters
        // (with the last 2 being 0 after masking them), but not emit AndCheck4Chars.
        // This is rather confusing and should be changed.
        if c > MAX_SINGLE_CHAR_VALUE as u32 {
            Self::emit_label::<
                u32,
                { Bytecode::AndCheckNot4Chars as u8 },
                { BytecodeOperandType::Uint32 as u8 },
                { BytecodeOperandType::Uint32 as u8 },
                4,
                8,
                12,
            >(this, c, mask, on_not_equal);
        } else {
            Self::emit_label::<
                u32,
                { Bytecode::CheckNotCharacterAfterAnd as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::Uint32 as u8 },
                2,
                4,
                8,
            >(this, c, mask, on_not_equal);
        }
    }

    pub unsafe fn check_not_character_after_minus_and(
        this: *mut Self,
        c: u16,
        minus: u16,
        mask: u16,
        on_not_equal: *mut Label,
    ) {
        Self::emit_u16(this, c, minus, mask, on_not_equal);
    }

    pub unsafe fn check_character_in_range(this: *mut Self, from: u16, to: u16, on_in_range: *mut Label) {
        Self::emit_label::<
            u16,
            { Bytecode::CheckCharacterInRange as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Char as u8 },
            2,
            4,
            8,
        >(this, from, to, on_in_range);
    }

    pub unsafe fn check_character_not_in_range(this: *mut Self, from: u16, to: u16, on_not_in_range: *mut Label) {
        Self::emit_label::<
            u16,
            { Bytecode::CheckCharacterNotInRange as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Char as u8 },
            2,
            4,
            8,
        >(this, from, to, on_not_in_range);
    }

    pub unsafe fn check_bit_in_table(this: *mut Self, table: Handle<ByteArray>, on_bit_set: *mut Label) {
        Self::emit_label_check_bit_in_table(this, on_bit_set, table);
    }

    pub unsafe fn skip_until_bit_in_table(
        this: *mut Self,
        cp_offset: i32,
        table: Handle<ByteArray>,
        nibble_table: Handle<ByteArray>,
        advance_by: i32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        Self::emit_3::<
            Handle<ByteArray>,
            { Bytecode::SkipUntilBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
            8,
            24,
            28,
            32,
        >(this, cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match);
    }

    pub unsafe fn skip_until_char_and(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        mask: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        Self::emit_u32::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>(
            this,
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
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        Self::emit_3::<u32, { Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }, 6, 8, 12, 16>(
            this,
            cp_offset,
            advance_by,
            character,
            bounds_check_offset,
            on_match,
            on_no_match,
        );
    }

    pub unsafe fn skip_until_char_or_char(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        char1: u32,
        char2: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        Self::emit_u32::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>(
            this,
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
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        table: Handle<ByteArray>,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        // Only generated by peephole optimization.
        unreachable!()
    }

    pub unsafe fn skip_until_one_of_masked(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        both_chars: u32,
        both_mask: u32,
        max_offset: i32,
        chars1: u32,
        mask1: u32,
        chars2: u32,
        mask2: u32,
        on_match1: *mut Label,
        on_match2: *mut Label,
        on_failure: *mut Label,
    ) {
        Self::emit_u32_skip_until_one_of_masked(
            this, cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1,
            on_match2, on_failure,
        );
    }

    pub unsafe fn skip_until_one_of_masked3(this: *mut Self, args: *const SkipUntilOneOfMasked3Args) {
        // The nibble table is a native-only SIMD acceleration and has no bytecode
        // operand; it is reconstructed from the boolean table when the interpreter
        // tier compiles this bytecode.
        Self::emit_byte_array(
            this,
            (*args).bc0_cp_offset,
            (*args).bc0_advance_by,
            (*args).bc0_table,
            (*args).bc1_bounds_check_offset,
            (*args).bc1_on_failure,
            (*args).bc1_cp_offset,
            (*args).bc2_characters,
            (*args).bc2_mask,
            (*args).bc3_by,
            (*args).bc4_bounds_check_offset,
            (*args).bc4_cp_offset,
            (*args).bc5_characters,
            (*args).bc5_mask,
            (*args).bc5_on_equal,
            (*args).bc6_characters,
            (*args).bc6_mask,
            (*args).bc6_on_equal,
            (*args).bc7_characters,
            (*args).bc7_mask,
            (*args).fallthrough_jump_target,
        );
    }

    pub unsafe fn check_not_back_reference(
        this: *mut Self,
        start_reg: i32,
        read_backward: bool,
        on_not_equal: *mut Label,
    ) {
        if read_backward {
            Self::emit_4::<
                i32,
                { Bytecode::CheckNotBackRefBackward as u8 },
                { BytecodeOperandType::Register as u8 },
                2,
                4,
            >(this, start_reg, on_not_equal);
        } else {
            Self::emit_4::<i32, { Bytecode::CheckNotBackRef as u8 }, { BytecodeOperandType::Register as u8 }, 2, 4>(
                this,
                start_reg,
                on_not_equal,
            );
        }
    }

    pub unsafe fn check_not_back_reference_ignore_case(
        this: *mut Self,
        start_reg: i32,
        read_backward: bool,
        unicode: bool,
        on_not_equal: *mut Label,
    ) {
        if read_backward {
            if unicode {
                Self::emit_4::<
                    i32,
                    { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
                    { BytecodeOperandType::Register as u8 },
                    2,
                    4,
                >(this, start_reg, on_not_equal);
            } else {
                Self::emit_4::<
                    i32,
                    { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
                    { BytecodeOperandType::Register as u8 },
                    2,
                    4,
                >(this, start_reg, on_not_equal);
            }
        } else if unicode {
            Self::emit_4::<
                i32,
                { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
                { BytecodeOperandType::Register as u8 },
                2,
                4,
            >(this, start_reg, on_not_equal);
        } else {
            Self::emit_4::<i32, { Bytecode::CheckNotBackRefNoCase as u8 }, { BytecodeOperandType::Register as u8 }, 2, 4>(
                this,
                start_reg,
                on_not_equal,
            );
        }
    }

    pub unsafe fn if_register_lt(this: *mut Self, register_index: i32, comparand: i32, on_less_than: *mut Label) {
        Self::emit_label::<
            i32,
            { Bytecode::IfRegisterLT as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Int32 as u8 },
            2,
            4,
            8,
        >(this, register_index, comparand, on_less_than);
    }

    pub unsafe fn if_register_ge(
        this: *mut Self,
        register_index: i32,
        comparand: i32,
        on_greater_or_equal: *mut Label,
    ) {
        Self::emit_label::<
            i32,
            { Bytecode::IfRegisterGE as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Int32 as u8 },
            2,
            4,
            8,
        >(this, register_index, comparand, on_greater_or_equal);
    }

    pub unsafe fn if_register_eq_pos(this: *mut Self, register_index: i32, on_equal: *mut Label) {
        Self::emit_4::<i32, { Bytecode::IfRegisterEqPos as u8 }, { BytecodeOperandType::Register as u8 }, 2, 4>(
            this,
            register_index,
            on_equal,
        );
    }

    pub unsafe fn get_code(
        this: *mut Self,
        re_data: DirectHandle<RegExpData>,
        flags: FlagsPropertyHandlerFlags,
    ) -> DirectHandle<HeapObject> {
        Self::bind(this, &raw mut (*this).backtrack);
        Self::backtrack(this);
        let array: DirectHandle<TrustedByteArray>;
        if (*V8_FLAGS.p()).regexp_peephole_optimization.to_bool() {
            array = BytecodePeepholeOptimization::optimize_bytecode(
                (*this).isolate,
                RegExpMacroAssembler::zone(this as *const RegExpMacroAssembler),
                re_data,
                &raw mut (*this).base_bytecode_writer,
            );
        } else {
            array = DirectHandle::<TrustedByteArray>::from_handle(FactoryBase::<Factory>::new_trusted_byte_array(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                (*this).base_bytecode_writer.pc as u32,
                AllocationType::Trusted,
            ));
            BytecodeWriter::copy_buffer_to(
                &raw const (*this).base_bytecode_writer,
                PrimitiveArrayBaseTrustedByteArray::begin(
                    array.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
                ),
            );
        }
        DirectHandle::<HeapObject>::from_direct_handle_trusted_byte_array(array)
    }
}

impl BytecodeWriter {
    pub unsafe fn copy_buffer_to(this: *const Self, a: *mut u8) {
        mem_copy(
            a as *mut rt::c_void,
            ZoneVector::<u8>::data_const(&raw const (*this).buffer) as *const rt::c_void,
            Self::length(this) as usize,
        );
    }
}
