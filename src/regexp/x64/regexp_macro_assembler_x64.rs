// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/x64/regexp-macro-assembler-x64.cc, src/regexp/x64/regexp-macro-assembler-x64.h

use std::ptr;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, KB};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_18_VALUE, source_location};
use crate::lib::string_view::string_view;
use crate::src::base::flags::Flags;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::unreachable;
use crate::src::base::memory::memory;
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::base::vector::Vector;
use crate::src::codegen::assembler::{CpuFeatureScope, new_assembler_buffer};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::macro_assembler::{
    AllowExternalCallThatCantCauseGC, FrameScope, NoRootArrayScope, SetIsolateDataSlots,
};
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::x64::assembler_x64::{Assembler, Condition, Immediate, Operand, ScaleFactor};
use crate::src::codegen::x64::macro_assembler_x64::{MacroAssembler, field_operand, field_operand_register};
use crate::src::codegen::x64::register_x64::{
    C_ARG_REGS, R10, R11, R12, R8, R9, RAX, RBP, RBX, RCX, RDI, RDX, RSI, RSP, Register, SCRATCH_REGISTER, XMM0, XMM1,
    XMM10, XMM11, XMM2, XMM3, XMM4, XMM5, XMM6, XMM7, XMM8, XMM9, XMMRegister, YMM0, YMM1, YMM2, YMM3, YMM4, YMM5,
    YMMRegister, reassign_register,
};
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BITS_PER_BYTE, INT_SIZE, STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES,
    SYSTEM_POINTER_SIZE,
};
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::heap::factory::CodeBuilder;
use crate::src::objects::casting::{cast, sbx_cast, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_regexp::RegExpData;
use crate::src::objects::objects::{CastTraitsInstructionStream, Object};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::regexp::regexp::RegExpCallOrigin;
use crate::src::regexp::regexp_ast::{CharacterRange, StandardCharacterSet, standard_character_set};
use crate::src::regexp::regexp_macro_assembler::{
    IrregexpImplementation, MaskedCharacter, NativeRegExpMacroAssembler, NativeRegExpMacroAssemblerResult,
    RegExpMacroAssembler, RegExpMacroAssemblerGlobalMode, RegExpMacroAssemblerMode, SkipUntilOneOfMasked3Args,
    StackCheckFlag,
};
use crate::src::regexp::regexp_stack::Stack;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::IntVector;
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::base::bits::is_power_of_two_i32, src::regexp::regexp_compiler::MAX_LOOKAHEAD_FOR_BOYER_MOORE};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssemblerX64 {
    pub base: NativeRegExpMacroAssembler,
    pub masm: MacroAssembler,
    /// On x64, there is no reason to keep the ROOT_REGISTER uninitialized; we
    /// could easily use it by 1. initializing it and 2. storing/restoring it
    /// as callee-save on entry/exit.
    /// But: on other platforms, specifically ia32, it would be tricky to enable
    /// the ROOT_REGISTER since it's currently used for other purposes. Thus, for
    /// consistency, we also keep it uninitialized here.
    pub no_root_array_scope: NoRootArrayScope,
    pub code_relative_fixup_positions: IntVector,
    /// One greater than maximal register index actually used.
    pub num_registers: i32,
    /// Number of registers to output at the end (the saved registers
    /// are always 0..num_saved_registers-1)
    pub num_saved_registers: i32,
    /// Labels used internally.
    pub entry_label: Label,
    pub start_label: Label,
    pub success_label: Label,
    pub backtrack_label: Label,
    pub exit_label: Label,
    pub check_preempt_label: Label,
    pub stack_overflow_label: Label,
    pub fallback_label: Label,
}

rt::derives!(RegExpMacroAssemblerX64, base: NativeRegExpMacroAssembler);
const _: () = assert!(RegExpMacroAssemblerX64::FRAME_TYPE_OFFSET == CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET);

impl RegExpMacroAssemblerX64 {
    #[inline]
    pub unsafe fn skip_until_masked_pair_use_simd(&self) -> bool { Self::can_skip_until_masked_pair() }

    #[inline]
    pub unsafe fn prologue_pushes_fail_label(&self) -> bool { true }

    #[inline]
    pub unsafe fn record_comment(&self, comment: string_view) {
        self.masm.record_comment(
            comment,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_18_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn masm(&self) -> Ptr<MacroAssembler> { self.masm.p() }

    pub unsafe fn check_stack_guard_state_plain(p0: *mut usize, p1: usize, p2: usize, p3: usize) -> i32 {
        Self::check_stack_guard_state(Ptr::new(p0), p1, p2, p3)
    }

    /// Offsets from rbp of function parameters and stored registers.
    pub const FRAME_POINTER_OFFSET: i32 = 0;

    /// Above the frame pointer - function parameters and return address.
    pub const RETURN_ADDRESS_OFFSET: i32 = Self::FRAME_POINTER_OFFSET + SYSTEM_POINTER_SIZE;

    pub const FRAME_ALIGN: i32 = Self::RETURN_ADDRESS_OFFSET + SYSTEM_POINTER_SIZE;

    /// Below the frame pointer - the stack frame type marker and locals.
    pub const FRAME_TYPE_OFFSET: i32 = Self::FRAME_POINTER_OFFSET - SYSTEM_POINTER_SIZE;

    /// In AMD64 ABI Calling Convention, the first six integer parameters
    /// are passed as registers, and caller must allocate space on the stack
    /// if it wants them stored. We push the parameters after the frame pointer.
    pub const INPUT_STRING_OFFSET: i32 = Self::FRAME_TYPE_OFFSET - SYSTEM_POINTER_SIZE;

    pub const START_INDEX_OFFSET: i32 = Self::INPUT_STRING_OFFSET - SYSTEM_POINTER_SIZE;

    pub const INPUT_START_OFFSET: i32 = Self::START_INDEX_OFFSET - SYSTEM_POINTER_SIZE;

    pub const INPUT_END_OFFSET: i32 = Self::INPUT_START_OFFSET - SYSTEM_POINTER_SIZE;

    pub const REGISTER_OUTPUT_OFFSET: i32 = Self::INPUT_END_OFFSET - SYSTEM_POINTER_SIZE;

    /// For the case of global regular expression, we have room to store at least
    /// one set of capture results.  For the case of non-global regexp, we ignore
    /// this value.
    pub const NUM_OUTPUT_REGISTERS_OFFSET: i32 = Self::REGISTER_OUTPUT_OFFSET - SYSTEM_POINTER_SIZE;

    pub const DIRECT_CALL_OFFSET: i32 = Self::FRAME_ALIGN;

    pub const ISOLATE_OFFSET: i32 = Self::DIRECT_CALL_OFFSET + SYSTEM_POINTER_SIZE;

    pub const BACKUP_RBX_OFFSET: i32 = Self::NUM_OUTPUT_REGISTERS_OFFSET - SYSTEM_POINTER_SIZE;

    pub const BACKUP_R12_OFFSET: i32 = Self::BACKUP_RBX_OFFSET - SYSTEM_POINTER_SIZE;

    pub const LAST_CALLEE_SAVE_REGISTER: i32 = Self::BACKUP_R12_OFFSET;

    /// When adding local variables remember to push space for them in
    /// the frame in get_code.
    pub const SUCCESSFUL_CAPTURES_OFFSET: i32 = Self::LAST_CALLEE_SAVE_REGISTER - SYSTEM_POINTER_SIZE;

    pub const STRING_START_MINUS_ONE_OFFSET: i32 = Self::SUCCESSFUL_CAPTURES_OFFSET - SYSTEM_POINTER_SIZE;

    pub const BACKTRACK_COUNT_OFFSET: i32 = Self::STRING_START_MINUS_ONE_OFFSET - SYSTEM_POINTER_SIZE;

    /// Stores the initial value of the regexp stack pointer in a
    /// position-independent representation (in case the regexp stack grows and
    /// thus moves).
    pub const REGEXP_STACK_BASE_POINTER_OFFSET: i32 = Self::BACKTRACK_COUNT_OFFSET - SYSTEM_POINTER_SIZE;

    /// First register address. Following registers are below it on the stack.
    pub const REGISTER_ZERO_OFFSET: i32 = Self::REGEXP_STACK_BASE_POINTER_OFFSET - SYSTEM_POINTER_SIZE;

    /// Initial size of code buffer.
    pub const REGEXP_CODE_SIZE: i32 = 1024;

    /// The register containing the current character after load_current_character.
    #[inline]
    pub unsafe fn current_character() -> Register { RDX }

    /// The register containing the backtrack stack top. Provides a meaningful
    /// name to the register.
    #[inline]
    pub unsafe fn backtrack_stackpointer() -> Register { RBX }

    /// The registers containing a self pointer to this code's InstructionStream
    /// object.
    #[inline]
    pub unsafe fn code_object_pointer() -> Register { R8 }

    /// Register holding the address of the regexp stack's thread-local block,
    /// from which the stack limit, memory top and saved stack pointer are
    /// loaded at Stack::k*Offset.
    #[inline]
    pub unsafe fn regexp_stack() -> Register { R12 }

    #[inline]
    pub unsafe fn char_size_scale_factor(&self) -> ScaleFactor {
        match self.mode() {
            RegExpMacroAssembler::LATIN1 => return ScaleFactor::Times1,
            RegExpMacroAssembler::UC16 => return ScaleFactor::Times2,
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn mark_position_for_code_relative_fixup(&self) {
        self.code_relative_fixup_positions.push_back(Ptr::to(&mut self.masm.pc_offset()));
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.masm.isolate() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssemblerX64Vtable {
    pub destroy: unsafe fn(*mut RegExpMacroAssemblerX64),
    pub delete: unsafe fn(*mut RegExpMacroAssemblerX64),
    pub get_code: unsafe fn(*mut RegExpMacroAssemblerX64, usize, u32) -> DirectHandle<HeapObject>,
    pub aborted_code_generation: unsafe fn(*mut RegExpMacroAssemblerX64),
    pub advance_current_position: unsafe fn(*mut RegExpMacroAssemblerX64, i32),
    pub advance_register: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32),
    pub backtrack: unsafe fn(*mut RegExpMacroAssemblerX64),
    pub bind: unsafe fn(*mut RegExpMacroAssemblerX64, *mut Label),
    pub check_character: unsafe fn(*mut RegExpMacroAssemblerX64, u32, *mut Label),
    pub check_character_after_and: unsafe fn(*mut RegExpMacroAssemblerX64, u32, u32, *mut Label),
    pub check_character_gt: unsafe fn(*mut RegExpMacroAssemblerX64, u16, *mut Label),
    pub check_character_lt: unsafe fn(*mut RegExpMacroAssemblerX64, u16, *mut Label),
    pub check_fixed_length_loop: unsafe fn(*mut RegExpMacroAssemblerX64, *mut Label),
    pub check_at_start: unsafe fn(*mut RegExpMacroAssemblerX64, i32, *mut Label),
    pub check_not_at_start: unsafe fn(*mut RegExpMacroAssemblerX64, i32, *mut Label),
    pub check_not_back_reference: unsafe fn(*mut RegExpMacroAssemblerX64, i32, bool, *mut Label),
    pub check_not_back_reference_ignore_case: unsafe fn(*mut RegExpMacroAssemblerX64, i32, bool, bool, *mut Label),
    pub check_not_character: unsafe fn(*mut RegExpMacroAssemblerX64, u32, *mut Label),
    pub check_not_character_after_and: unsafe fn(*mut RegExpMacroAssemblerX64, u32, u32, *mut Label),
    pub check_not_character_after_minus_and: unsafe fn(*mut RegExpMacroAssemblerX64, u16, u16, u16, *mut Label),
    pub check_character_in_range: unsafe fn(*mut RegExpMacroAssemblerX64, u16, u16, *mut Label),
    pub check_character_not_in_range: unsafe fn(*mut RegExpMacroAssemblerX64, u16, u16, *mut Label),
    pub check_character_in_range_array:
        unsafe fn(*mut RegExpMacroAssemblerX64, *const ZoneList<CharacterRange>, *mut Label) -> bool,
    pub check_character_not_in_range_array:
        unsafe fn(*mut RegExpMacroAssemblerX64, *const ZoneList<CharacterRange>, *mut Label) -> bool,
    pub check_bit_in_table: unsafe fn(*mut RegExpMacroAssemblerX64, usize, *mut Label),
    pub skip_until_bit_in_table:
        unsafe fn(*mut RegExpMacroAssemblerX64, i32, usize, usize, i32, i32, *mut Label, *mut Label),
    pub skip_until_bit_in_table_use_simd: unsafe fn(*mut RegExpMacroAssemblerX64, i32) -> bool,
    pub skip_until_char_and: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char_and_use_simd: unsafe fn(*mut RegExpMacroAssemblerX64, i32) -> bool,
    pub skip_until_char_and_simd:
        unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char_use_simd: unsafe fn(*mut RegExpMacroAssemblerX64, i32) -> bool,
    pub skip_until_char_simd: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char_or_char:
        unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub skip_until_char_or_char_use_simd: unsafe fn(*mut RegExpMacroAssemblerX64, i32) -> bool,
    pub skip_until_char_or_char_simd:
        unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub skip_until_gt_or_not_bit_in_table:
        unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, u32, usize, i32, *mut Label, *mut Label),
    pub skip_until_masked_pair_use_simd: unsafe fn(*mut RegExpMacroAssemblerX64) -> bool,
    pub skip_until_masked_pair: unsafe fn(
        *mut RegExpMacroAssemblerX64,
        *const MaskedCharacter,
        *const MaskedCharacter,
        i32,
        *mut Label,
        *mut Label,
    ),
    pub skip_until_one_of_masked: unsafe fn(
        *mut RegExpMacroAssemblerX64,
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
    pub skip_until_one_of_masked3_use_simd:
        unsafe fn(*mut RegExpMacroAssemblerX64, *const SkipUntilOneOfMasked3Args) -> bool,
    pub skip_until_one_of_masked3: unsafe fn(*mut RegExpMacroAssemblerX64, *const SkipUntilOneOfMasked3Args),
    pub can_table_switch_on_bits: unsafe fn(*mut RegExpMacroAssemblerX64) -> bool,
    pub table_switch_on_bits: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, *mut Label),
    pub emit_table_switch_table: unsafe fn(*mut RegExpMacroAssemblerX64, *mut Label, Vector<Ptr<Label>>),
    pub check_position: unsafe fn(*mut RegExpMacroAssemblerX64, i32, *mut Label),
    pub check_special_class_ranges: unsafe fn(*mut RegExpMacroAssemblerX64, StandardCharacterSet, *mut Label),
    pub bind_jump_target: unsafe fn(*mut RegExpMacroAssemblerX64, *mut Label),
    pub fail: unsafe fn(*mut RegExpMacroAssemblerX64),
    pub go_to: unsafe fn(*mut RegExpMacroAssemblerX64, *mut Label),
    pub if_register_ge: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, *mut Label),
    pub if_register_lt: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, *mut Label),
    pub if_register_eq_pos: unsafe fn(*mut RegExpMacroAssemblerX64, i32, *mut Label),
    pub load_current_character_impl: unsafe fn(*mut RegExpMacroAssemblerX64, i32, *mut Label, bool, i32, i32),
    pub pop_current_position: unsafe fn(*mut RegExpMacroAssemblerX64),
    pub pop_register: unsafe fn(*mut RegExpMacroAssemblerX64, i32),
    pub push_backtrack: unsafe fn(*mut RegExpMacroAssemblerX64, *mut Label),
    pub push_current_position: unsafe fn(*mut RegExpMacroAssemblerX64),
    pub push_register: unsafe fn(*mut RegExpMacroAssemblerX64, i32, u8),
    pub read_current_position_from_register: unsafe fn(*mut RegExpMacroAssemblerX64, i32),
    pub read_stack_pointer_from_register: unsafe fn(*mut RegExpMacroAssemblerX64, i32),
    pub set_current_position_from_end: unsafe fn(*mut RegExpMacroAssemblerX64, i32),
    pub set_register: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32),
    pub succeed: unsafe fn(*mut RegExpMacroAssemblerX64) -> bool,
    pub write_current_position_to_register: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32),
    pub clear_registers: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32),
    pub write_stack_pointer_to_register: unsafe fn(*mut RegExpMacroAssemblerX64, i32),
    pub record_comment: unsafe fn(*mut RegExpMacroAssemblerX64, string_view),
    pub masm: unsafe fn(*mut RegExpMacroAssemblerX64) -> *mut MacroAssembler,
    pub implementation: unsafe fn(*mut RegExpMacroAssemblerX64) -> u32,
    pub set_backtrack_limit: unsafe fn(*mut RegExpMacroAssemblerX64, u32),
    pub set_can_fallback: unsafe fn(*mut RegExpMacroAssemblerX64, bool),
    pub set_fail_label: unsafe fn(*mut RegExpMacroAssemblerX64, *mut Label),
    pub prologue_pushes_fail_label: unsafe fn(*const RegExpMacroAssemblerX64) -> bool,
    pub set_reads_initial_character: unsafe fn(*mut RegExpMacroAssemblerX64, bool),
    pub set_always_written_registers: unsafe fn(*mut RegExpMacroAssemblerX64, i32),
    pub set_global_mode: unsafe fn(*mut RegExpMacroAssemblerX64, u32),
    pub load_current_character_unchecked: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32),
}

impl rt::Destroy for RegExpMacroAssemblerX64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpMacroAssemblerX64) { RegExpMacroAssemblerX64::destroy(&*this) }
}

pub static REGEXP_MACRO_ASSEMBLER_X64_VTABLE: rt::Const<(rt::VTable<RegExpMacroAssemblerX64Vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpMacroAssemblerX64Vtable {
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
            skip_until_bit_in_table_use_simd: |p0, p1| unsafe { (*p0).skip_until_bit_in_table_use_simd(p1) },
            skip_until_char_and: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char_and(
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    Ptr::new(p6),
                    Ptr::new(p7),
                )
            },
            skip_until_char_and_use_simd: |p0, p1| unsafe { (*p0).skip_until_char_and_use_simd(p1) },
            skip_until_char_and_simd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                (*p0).skip_until_char_and_simd(p1, p2, p3, p4, p5, Ptr::new(p6), Ptr::new(p7))
            },
            skip_until_char: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char(p1, p2, p3, p4, Ptr::new(p5), Ptr::new(p6))
            },
            skip_until_char_use_simd: |p0, p1| unsafe { (*p0).skip_until_char_use_simd(p1) },
            skip_until_char_simd: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                (*p0).skip_until_char_simd(p1, p2, p3, p4, Ptr::new(p5), Ptr::new(p6))
            },
            skip_until_char_or_char: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_char_or_char(
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    Ptr::new(p6),
                    Ptr::new(p7),
                )
            },
            skip_until_char_or_char_use_simd: |p0, p1| unsafe { (*p0).skip_until_char_or_char_use_simd(p1) },
            skip_until_char_or_char_simd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                (*p0).skip_until_char_or_char_simd(p1, p2, p3, p4, p5, Ptr::new(p6), Ptr::new(p7))
            },
            skip_until_gt_or_not_bit_in_table: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).skip_until_gt_or_not_bit_in_table(
                    p1,
                    p2,
                    p3,
                    rt::same_bytes(p4),
                    p5,
                    Ptr::new(p6),
                    Ptr::new(p7),
                )
            },
            skip_until_masked_pair_use_simd: |p0| unsafe { (*p0).skip_until_masked_pair_use_simd() },
            skip_until_masked_pair: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).skip_until_masked_pair(Ptr::new(p1), Ptr::new(p2), p3, Ptr::new(p4), Ptr::new(p5))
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
                (*p0).skip_until_one_of_masked3_use_simd(Ptr::new(p1))
            },
            skip_until_one_of_masked3: |p0, p1| unsafe { (*p0).skip_until_one_of_masked3(Ptr::new(p1)) },
            can_table_switch_on_bits: |p0| unsafe { (*p0).can_table_switch_on_bits() },
            table_switch_on_bits: |p0, p1, p2, p3| unsafe { (*p0).table_switch_on_bits(p1, p2, Ptr::new(p3)) },
            emit_table_switch_table: |p0, p1, p2| unsafe { (*p0).emit_table_switch_table(Ptr::new(p1), p2) },
            check_position: |p0, p1, p2| unsafe { (*p0).check_position(p1, Ptr::new(p2)) },
            check_special_class_ranges: |p0, p1, p2| unsafe { (*p0).check_special_class_ranges(p1, Ptr::new(p2)) },
            bind_jump_target: |p0, p1| unsafe { (*p0).bind_jump_target(Ptr::new(p1)) },
            fail: |p0| unsafe { (*p0).fail() },
            go_to: |p0, p1| unsafe { (*p0).go_to(Ptr::new(p1)) },
            if_register_ge: |p0, p1, p2, p3| unsafe { (*p0).if_register_ge(p1, p2, Ptr::new(p3)) },
            if_register_lt: |p0, p1, p2, p3| unsafe { (*p0).if_register_lt(p1, p2, Ptr::new(p3)) },
            if_register_eq_pos: |p0, p1, p2| unsafe { (*p0).if_register_eq_pos(p1, Ptr::new(p2)) },
            load_current_character_impl: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut NativeRegExpMacroAssembler).load_current_character_impl(
                    p1,
                    Ptr::new(p2),
                    p3,
                    p4,
                    p5,
                )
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
            prologue_pushes_fail_label: |p0| unsafe { (*p0).prologue_pushes_fail_label() },
            set_reads_initial_character: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).set_reads_initial_character(p1)
            },
            set_always_written_registers: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).set_always_written_registers(p1)
            },
            set_global_mode: |p0, p1| unsafe {
                Ptr::new(p0 as *mut RegExpMacroAssembler).set_global_mode(RegExpMacroAssemblerGlobalMode::from_raw(p1))
            },
            load_current_character_unchecked: |p0, p1, p2| unsafe { (*p0).load_current_character_unchecked(p1, p2) },
        },
    },));

impl RegExpMacroAssemblerX64 {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        mode: RegExpMacroAssemblerMode,
        registers_to_save: i32,
    ) {
        NativeRegExpMacroAssembler::construct(self, isolate, zone, mode);
        self.m().vptr = Ptr::new(rt::table!(REGEXP_MACRO_ASSEMBLER_X64_VTABLE));
        self.masm.construct(isolate, CodeObjectRequired::new(true), new_assembler_buffer(Self::REGEXP_CODE_SIZE));
        self.m().no_root_array_scope = NoRootArrayScope::new(self.masm.p());
        self.m().code_relative_fixup_positions = IntVector::new(zone);
        self.m().num_registers = registers_to_save;
        self.m().num_saved_registers = registers_to_save;
        self.m().entry_label = Label::new();
        self.m().start_label = Label::new();
        self.m().success_label = Label::new();
        self.m().backtrack_label = Label::new();
        self.m().exit_label = Label::new();
        self.m().check_preempt_label = Label::new();
        self.m().stack_overflow_label = Label::new();
        self.m().fallback_label = Label::new();
        rt::dcheck!(0 == registers_to_save % 2);
        self.masm.code_entry();
        self.masm.jmp(self.entry_label.p(), LabelDistance::Far); // We'll write the entry code when we know more.
        self.masm.bind(self.start_label.p()); // And then continue from here.
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(REGEXP_MACRO_ASSEMBLER_X64_VTABLE));
        // Unuse labels in case we throw away the assembler without calling get_code.
        self.entry_label.unuse();
        self.start_label.unuse();
        self.success_label.unuse();
        self.backtrack_label.unuse();
        self.exit_label.unuse();
        self.check_preempt_label.unuse();
        self.stack_overflow_label.unuse();
        self.fallback_label.unuse();
        self.no_root_array_scope.destroy();
        self.masm.destroy();
        NativeRegExpMacroAssembler::destroy(self);
    }

    pub unsafe fn advance_current_position(&self, by: i32) {
        if by != 0 {
            self.masm.addq::<Register, Immediate>(RDI, Immediate::new(by.wrapping_mul(self.char_size())));
        }
    }

    pub unsafe fn advance_register(&self, reg: i32, by: i32) {
        rt::dcheck!(0 <= reg);
        rt::dcheck!(self.num_registers > reg);
        if by != 0 {
            self.masm.addq::<Operand, Immediate>(self.register_location(reg), Immediate::new(by));
        }
    }

    pub unsafe fn backtrack(&self) {
        // Defer to the shared backtrack block bound in get_code: only there, with
        // the body fully emitted, is it known whether anything was ever pushed.
        // If nothing was, the only value a pop could yield is the fail label,
        // so the block reduces to Fail() and the backtrack stack (including the
        // fail label itself) is elided entirely.
        self.masm.jmp(self.backtrack_label.p(), LabelDistance::Far);
    }

    /// The real backtrack dispatch (pop a code offset and jump to it), emitted
    /// once in get_code at backtrack_label when the backtrack stack is used.
    /// backtrack() itself only jumps there, so emitting it does not by itself
    /// mark the backtrack stack as used.
    pub unsafe fn emit_backtrack(&self) {
        self.check_preemption();
        if self.has_backtrack_limit() {
            let mut next = Label::new();
            self.masm.incq::<Operand>({
                rt::local!(v = Operand::construct(RBP, Self::BACKTRACK_COUNT_OFFSET));
                *v
            });
            Assembler::cmpq::<Operand, Immediate>(
                &self.masm,
                {
                    rt::local!(v = Operand::construct(RBP, Self::BACKTRACK_COUNT_OFFSET));
                    *v
                },
                Immediate::new(self.backtrack_limit() as i32),
            );
            self.masm.j(Condition::NotEqual, next.p(), LabelDistance::Near);
            // Backtrack limit exceeded.
            if self.can_fallback() {
                self.masm.jmp(self.fallback_label.p(), LabelDistance::Far);
            } else {
                // Can't fallback, so we treat it as a failed match.
                self.fail();
            }
            self.masm.bind(next.p());
        }
        // Pop InstructionStream offset from backtrack stack, add InstructionStream
        // and jump to location.
        self.pop(RCX);
        self.masm.addq::<Register, Register>(RCX, Self::code_object_pointer());
        // TODO(sroettger): This jump needs an endbr64 instruction but the code is
        // performance sensitive. Needs more thought how to do this in a fast way.
        self.masm.jmp_register(RCX, /* notrack= */ true);
    }

    pub unsafe fn bind(&self, label: Ptr<Label>) { self.masm.bind(label); }

    pub unsafe fn check_character(&self, c: u32, on_equal: Ptr<Label>) {
        self.masm.cmpl::<Register, Immediate>(Self::current_character(), Immediate::new(c as i32));
        self.branch_or_backtrack(Condition::Equal, on_equal);
    }

    pub unsafe fn check_character_gt(&self, limit: u16, on_greater: Ptr<Label>) {
        self.masm.cmpl::<Register, Immediate>(Self::current_character(), Immediate::new(limit as i32));
        self.branch_or_backtrack(Condition::Greater, on_greater);
    }

    pub unsafe fn check_at_start(&self, cp_offset: i32, on_at_start: Ptr<Label>) {
        self.masm.leaq(RAX, {
            rt::local!(
                v = Operand::construct(
                    RDI,
                    self.char_size().wrapping_neg().wrapping_add(cp_offset.wrapping_mul(self.char_size()))
                )
            );
            *v
        });
        Assembler::cmpq::<Register, Operand>(&self.masm, RAX, {
            rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
            *v
        });
        self.branch_or_backtrack(Condition::Equal, on_at_start);
    }

    pub unsafe fn check_not_at_start(&self, cp_offset: i32, on_not_at_start: Ptr<Label>) {
        self.masm.leaq(RAX, {
            rt::local!(
                v = Operand::construct(
                    RDI,
                    self.char_size().wrapping_neg().wrapping_add(cp_offset.wrapping_mul(self.char_size()))
                )
            );
            *v
        });
        Assembler::cmpq::<Register, Operand>(&self.masm, RAX, {
            rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
            *v
        });
        self.branch_or_backtrack(Condition::NotEqual, on_not_at_start);
    }

    pub unsafe fn check_character_lt(&self, limit: u16, on_less: Ptr<Label>) {
        self.masm.cmpl::<Register, Immediate>(Self::current_character(), Immediate::new(limit as i32));
        self.branch_or_backtrack(Condition::Less, on_less);
    }

    /// A "fixed length loop" is a loop that is both greedy and with a simple
    /// body. It has a particularly simple implementation.
    pub unsafe fn check_fixed_length_loop(&self, on_equal: Ptr<Label>) {
        self.set_backtrack_stack_used();
        let mut fallthrough = Label::new();
        self.masm.cmpl::<Register, Operand>(RDI, {
            rt::local!(v = Operand::construct(Self::backtrack_stackpointer(), 0));
            *v
        });
        self.masm.j(Condition::NotEqual, fallthrough.p(), LabelDistance::Near);
        self.drop_();
        self.go_to(on_equal);
        self.masm.bind(fallthrough.p());
    }

    pub unsafe fn call_c_function_from_irregexp_code(&self, function: ExternalReference, num_arguments: i32) {
        // Irregexp code must not set fast_c_call_caller_fp and fast_c_call_caller_pc
        // since
        //
        // 1. it may itself have been called using CallCFunction and nested calls are
        //    unsupported, and
        // 2. it may itself have been called directly from C where the frame pointer
        //    might not be set (-fomit-frame-pointer), and thus frame iteration would
        //    fail.
        //
        // See also: crbug.com/v8/12670#c17.
        self.masm.call_c_function(function, num_arguments, SetIsolateDataSlots::No, Ptr::null());
    }

    /// Push (pop) caller-saved registers used by irregexp.
    pub unsafe fn push_caller_saved_registers(&self) {
        // Callee-save in Microsoft 64-bit ABI, but not in AMD64 ABI.
        self.masm.pushq(RSI);
        self.masm.pushq(RDI);
    }

    pub unsafe fn pop_caller_saved_registers(&self) {
        self.masm.popq(RDI);
        self.masm.popq(RSI);
    }

    pub unsafe fn check_not_back_reference_ignore_case(
        &self,
        start_reg: i32,
        read_backward: bool,
        unicode: bool,
        mut on_no_match: Ptr<Label>,
    ) {
        let mut fallthrough = Label::new();
        self.read_position_from_register(RDX, start_reg); // Offset of start of capture
        self.read_position_from_register(RCX, start_reg.wrapping_add(1)); // Offset of end of capture
        self.masm.subq_ps::<Register, Register>(RCX, RDX); // Length of capture.
        // -----------------------
        // rdx  = Start offset of capture.
        // rcx = Length of capture

        // At this point, the capture registers are either both set or both cleared.
        // If the capture length is zero, then the capture is either empty or cleared.
        // Fall through in both cases.
        self.masm.j(Condition::Equal, fallthrough.p(), LabelDistance::Far);
        // -----------------------
        // rdx - Start of capture
        // rcx - length of capture
        // Check that there are sufficient characters left in the input.
        if read_backward {
            self.masm.movl::<Register, Operand>(RAX, {
                rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
                *v
            });
            self.masm.addl::<Register, Register>(RAX, RCX);
            self.masm.cmpl::<Register, Register>(RDI, RAX);
            self.branch_or_backtrack(Condition::LessEqual, on_no_match);
        } else {
            self.masm.movl::<Register, Register>(RAX, RDI);
            self.masm.addl::<Register, Register>(RAX, RCX);
            self.branch_or_backtrack(Condition::Greater, on_no_match);
        }
        if self.mode() == RegExpMacroAssembler::LATIN1 {
            let mut loop_increment = Label::new();
            if on_no_match.is_null() {
                on_no_match = self.backtrack_label.p();
            }
            self.masm.leaq(R9, {
                rt::local!(v = Operand::construct_with_index(RSI, RDX, ScaleFactor::Times1, 0));
                *v
            });
            self.masm.leaq(R11, {
                rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::Times1, 0));
                *v
            });
            if read_backward {
                self.masm.subq_ps::<Register, Register>(R11, RCX); // Offset by length when matching backwards.
            }
            self.masm.addq::<Register, Register>(RCX, R9); // End of capture
            // ---------------------
            // r11 - current input character address
            // r9 - current capture character address
            // rcx - end of capture

            let mut loop_ = Label::new();
            self.masm.bind(loop_.p());
            self.masm.movzxbl::<Operand>(RDX, {
                rt::local!(v = Operand::construct(R9, 0));
                *v
            });
            self.masm.movzxbl::<Operand>(RAX, {
                rt::local!(v = Operand::construct(R11, 0));
                *v
            });
            // al - input character
            // dl - capture character
            Assembler::cmpb_register(&self.masm, RAX, RDX);
            self.masm.j(Condition::Equal, loop_increment.p(), LabelDistance::Near);
            // Mismatch, try case-insensitive match (converting letters to lower-case).
            // I.e., if or-ing with 0x20 makes values equal and in range 'a'-'z', it's
            // a match.
            self.masm.orq_register::<Immediate>(RAX, Immediate::new(0x20)); // Convert match character to lower-case.
            self.masm.orq_register::<Immediate>(RDX, Immediate::new(0x20)); // Convert capture character to lower-case.
            Assembler::cmpb_register(&self.masm, RAX, RDX);
            self.masm.j(Condition::NotEqual, on_no_match, LabelDistance::Far); // Definitely not equal.
            self.masm.subb(RAX, Immediate::new(b'a' as i32));
            Assembler::cmpb(&self.masm, RAX, Immediate::new(b'z' as i32 - b'a' as i32));
            self.masm.j(Condition::BelowEqual, loop_increment.p(), LabelDistance::Near); // In range 'a'-'z'.
            // Latin-1: Check for values in range [224,254] but not 247.
            self.masm.subb(RAX, Immediate::new(224 - b'a' as i32));
            Assembler::cmpb(&self.masm, RAX, Immediate::new(254 - 224));
            self.masm.j(Condition::Above, on_no_match, LabelDistance::Far); // Weren't Latin-1 letters.
            Assembler::cmpb(&self.masm, RAX, Immediate::new(247 - 224)); // Check for 247.
            self.masm.j(Condition::Equal, on_no_match, LabelDistance::Far);
            self.masm.bind(loop_increment.p());
            // Increment pointers into match and capture strings.
            self.masm.addq::<Register, Immediate>(R11, Immediate::new(1));
            self.masm.addq::<Register, Immediate>(R9, Immediate::new(1));
            // Compare to end of capture, and loop if not done.
            Assembler::cmpq::<Register, Register>(&self.masm, R9, RCX);
            self.masm.j(Condition::Below, loop_.p(), LabelDistance::Near);
            // Compute new value of character position after the matched part.
            Assembler::movq::<Register, Register>(&self.masm, RDI, R11);
            self.masm.subq_ps::<Register, Register>(RDI, RSI);
            if read_backward {
                // Subtract match length if we matched backward.
                self.masm.addq::<Register, Operand>(RDI, self.register_location(start_reg));
                self.masm.subq_ps::<Register, Operand>(RDI, self.register_location(start_reg.wrapping_add(1)));
            }
        } else {
            rt::dcheck!(RegExpMacroAssembler::mode(self) == RegExpMacroAssembler::UC16);
            self.push_caller_saved_registers();
            // Save the byte length; it is popped back into rcx after the call.
            self.masm.pushq(RCX);
            self.masm.prepare_call_c_function(NUM_ARGUMENTS);
            // DCHECK(rdi == C_ARG_REGS[0]);
            // DCHECK(rsi == C_ARG_REGS[1]);
            // DCHECK(rdx == C_ARG_REGS[2]);
            // DCHECK(rcx == C_ARG_REGS[3]);
            // Compute byte_offset2 (current position = rsi+rdi).
            self.masm.leaq(RAX, {
                rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::Times1, 0));
                *v
            });
            // Compute and set byte_offset1 (start of capture).
            self.masm.leaq(RDI, {
                rt::local!(v = Operand::construct_with_index(RSI, RDX, ScaleFactor::Times1, 0));
                *v
            });
            Assembler::movq::<Register, Register>(&self.masm, RDX, RCX); // Length of capture argument.
            // Set byte_offset2.
            Assembler::movq::<Register, Register>(&self.masm, RSI, RAX);
            if read_backward {
                self.masm.subq_ps::<Register, Register>(RSI, RDX);
            }
            // Isolate.
            self.masm.load_address(C_ARG_REGS.p()[3], ExternalReference::isolate_address_with_isolate(self.isolate()));
            {
                let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(self.masm.p()));
                let compare: ExternalReference = if unicode {
                    ExternalReference::re_case_insensitive_compare_unicode()
                } else {
                    ExternalReference::re_case_insensitive_compare_non_unicode()
                };
                self.call_c_function_from_irregexp_code(compare, NUM_ARGUMENTS);
            }
            // Restore original values before reacting on result value.
            self.masm.move_heap_object(
                Self::code_object_pointer(),
                self.masm.code_object(),
                RelocInfoMode::FULL_EMBEDDED_OBJECT,
            );
            self.masm.popq(RCX); // Byte length.
            self.pop_caller_saved_registers();
            // Check if function returned non-zero for success or zero for failure.
            self.masm.testq_register::<Register>(RAX, RAX);
            self.branch_or_backtrack(Condition::ZERO, on_no_match);
            // On success, advance position by length of capture.
            if read_backward {
                self.masm.subq_ps::<Register, Register>(RDI, RCX);
            } else {
                self.masm.addq::<Register, Register>(RDI, RCX);
            }
        }
        self.masm.bind(fallthrough.p());
    }
}

pub const NUM_ARGUMENTS: i32 = 4;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn check_not_back_reference(&self, start_reg: i32, read_backward: bool, on_no_match: Ptr<Label>) {
        let mut fallthrough = Label::new();
        // Find length of back-referenced capture.
        self.read_position_from_register(RDX, start_reg); // Offset of start of capture
        self.read_position_from_register(RAX, start_reg.wrapping_add(1)); // Offset of end of capture
        self.masm.subq_ps::<Register, Register>(RAX, RDX); // Length to check.
        // At this point, the capture registers are either both set or both cleared.
        // If the capture length is zero, then the capture is either empty or cleared.
        // Fall through in both cases.
        self.masm.j(Condition::Equal, fallthrough.p(), LabelDistance::Far);
        // -----------------------
        // rdx - Start of capture
        // rax - length of capture
        // Check that there are sufficient characters left in the input.
        if read_backward {
            self.masm.movl::<Register, Operand>(RCX, {
                rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
                *v
            });
            self.masm.addl::<Register, Register>(RCX, RAX);
            self.masm.cmpl::<Register, Register>(RDI, RCX);
            self.branch_or_backtrack(Condition::LessEqual, on_no_match);
        } else {
            self.masm.movl::<Register, Register>(RCX, RDI);
            self.masm.addl::<Register, Register>(RCX, RAX);
            self.branch_or_backtrack(Condition::Greater, on_no_match);
        }
        // Compute pointers to match string and capture string
        self.masm.leaq(RCX, {
            rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::Times1, 0));
            *v
        }); // Start of match.
        if read_backward {
            self.masm.subq_ps::<Register, Register>(RCX, RAX); // Offset by length when matching backwards.
        }
        self.masm.addq::<Register, Register>(RDX, RSI); // Start of capture.
        self.masm.leaq(R9, {
            rt::local!(v = Operand::construct_with_index(RDX, RAX, ScaleFactor::Times1, 0));
            *v
        }); // End of capture
        // -----------------------
        // rdx - current capture character address.
        // rcx - current input character address .
        // r9 - end of input to match (capture length after rcx).

        let mut loop_ = Label::new();
        self.masm.bind(loop_.p());
        if self.mode() == RegExpMacroAssembler::LATIN1 {
            self.masm.movzxbl::<Operand>(RAX, {
                rt::local!(v = Operand::construct(RDX, 0));
                *v
            });
            Assembler::cmpb_operand(&self.masm, RAX, {
                rt::local!(v = Operand::construct(RCX, 0));
                *v
            });
        } else {
            rt::dcheck!(RegExpMacroAssembler::mode(self) == RegExpMacroAssembler::UC16);
            self.masm.movzxwl(RAX, {
                rt::local!(v = Operand::construct(RDX, 0));
                *v
            });
            self.masm.cmpw_register_operand(RAX, {
                rt::local!(v = Operand::construct(RCX, 0));
                *v
            });
        }
        self.branch_or_backtrack(Condition::NotEqual, on_no_match);
        // Increment pointers into capture and match string.
        self.masm.addq::<Register, Immediate>(RCX, Immediate::new(self.char_size()));
        self.masm.addq::<Register, Immediate>(RDX, Immediate::new(self.char_size()));
        // Check if we have reached end of match area.
        Assembler::cmpq::<Register, Register>(&self.masm, RDX, R9);
        self.masm.j(Condition::Below, loop_.p(), LabelDistance::Near);
        // Success.
        // Set current character position to position after match.
        Assembler::movq::<Register, Register>(&self.masm, RDI, RCX);
        self.masm.subq_ps::<Register, Register>(RDI, RSI);
        if read_backward {
            // Subtract match length if we matched backward.
            self.masm.addq::<Register, Operand>(RDI, self.register_location(start_reg));
            self.masm.subq_ps::<Register, Operand>(RDI, self.register_location(start_reg.wrapping_add(1)));
        }
        self.masm.bind(fallthrough.p());
    }

    pub unsafe fn check_not_character(&self, c: u32, on_not_equal: Ptr<Label>) {
        self.masm.cmpl::<Register, Immediate>(Self::current_character(), Immediate::new(c as i32));
        self.branch_or_backtrack(Condition::NotEqual, on_not_equal);
    }

    pub unsafe fn check_character_after_and(&self, c: u32, mask: u32, on_equal: Ptr<Label>) {
        if c == 0 {
            self.masm.testl::<Register, Immediate>(Self::current_character(), Immediate::new(mask as i32));
        } else {
            self.masm.move_(RAX, mask as isize);
            self.masm.andq_register::<Register>(RAX, Self::current_character());
            self.masm.cmpl::<Register, Immediate>(RAX, Immediate::new(c as i32));
        }
        self.branch_or_backtrack(Condition::Equal, on_equal);
    }

    pub unsafe fn check_not_character_after_and(&self, c: u32, mask: u32, on_not_equal: Ptr<Label>) {
        if c == 0 {
            self.masm.testl::<Register, Immediate>(Self::current_character(), Immediate::new(mask as i32));
        } else {
            self.masm.move_(RAX, mask as isize);
            self.masm.andq_register::<Register>(RAX, Self::current_character());
            self.masm.cmpl::<Register, Immediate>(RAX, Immediate::new(c as i32));
        }
        self.branch_or_backtrack(Condition::NotEqual, on_not_equal);
    }

    pub unsafe fn check_not_character_after_minus_and(&self, c: u16, minus: u16, mask: u16, on_not_equal: Ptr<Label>) {
        rt::dcheck!(String::MAX_UTF16_CODE_UNIT > minus as i32);
        self.masm.leal(RAX, {
            rt::local!(v = Operand::construct(Self::current_character(), -(minus as i32)));
            *v
        });
        self.masm.andl_register::<Immediate>(RAX, Immediate::new(mask as i32));
        self.masm.cmpl::<Register, Immediate>(RAX, Immediate::new(c as i32));
        self.branch_or_backtrack(Condition::NotEqual, on_not_equal);
    }

    pub unsafe fn check_character_in_range(&self, from: u16, to: u16, on_in_range: Ptr<Label>) {
        self.masm.leal(RAX, {
            rt::local!(v = Operand::construct(Self::current_character(), -(from as i32)));
            *v
        });
        self.masm.cmpl::<Register, Immediate>(RAX, Immediate::new(to as i32 - from as i32));
        self.branch_or_backtrack(Condition::BelowEqual, on_in_range);
    }

    pub unsafe fn check_character_not_in_range(&self, from: u16, to: u16, on_not_in_range: Ptr<Label>) {
        self.masm.leal(RAX, {
            rt::local!(v = Operand::construct(Self::current_character(), -(from as i32)));
            *v
        });
        self.masm.cmpl::<Register, Immediate>(RAX, Immediate::new(to as i32 - from as i32));
        self.branch_or_backtrack(Condition::Above, on_not_in_range);
    }

    pub unsafe fn call_is_character_in_range_array(&self, ranges: Ptr<ZoneList<CharacterRange>>) {
        self.push_caller_saved_registers();
        self.masm.prepare_call_c_function(CALL_IS_CHARACTER_IN_RANGE_ARRAY_NUM_ARGUMENTS);
        self.masm.move_register(C_ARG_REGS.p()[0], Self::current_character());
        self.masm.move_heap_object(
            C_ARG_REGS.p()[1],
            Handle_2::from_handle(self.get_or_add_range_array(ranges)),
            RelocInfoMode::FULL_EMBEDDED_OBJECT,
        );
        {
            // We have a frame (set up in get_code), but the assembler doesn't know.
            let _scope = rt::scoped(FrameScope::new(self.masm.p(), StackFrame::MANUAL));
            self.call_c_function_from_irregexp_code(
                ExternalReference::re_is_character_in_range_array(),
                CALL_IS_CHARACTER_IN_RANGE_ARRAY_NUM_ARGUMENTS,
            );
        }
        self.pop_caller_saved_registers();
        self.masm.move_heap_object(
            Self::code_object_pointer(),
            self.masm.code_object(),
            RelocInfoMode::FULL_EMBEDDED_OBJECT,
        );
    }
}

pub const CALL_IS_CHARACTER_IN_RANGE_ARRAY_NUM_ARGUMENTS: i32 = 2;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn check_character_in_range_array(
        &self,
        ranges: Ptr<ZoneList<CharacterRange>>,
        on_in_range: Ptr<Label>,
    ) -> bool {
        self.call_is_character_in_range_array(ranges);
        self.masm.testq_register::<Register>(RAX, RAX);
        self.branch_or_backtrack(Condition::NOT_ZERO, on_in_range);
        true
    }

    pub unsafe fn check_character_not_in_range_array(
        &self,
        ranges: Ptr<ZoneList<CharacterRange>>,
        on_not_in_range: Ptr<Label>,
    ) -> bool {
        self.call_is_character_in_range_array(ranges);
        self.masm.testq_register::<Register>(RAX, RAX);
        self.branch_or_backtrack(Condition::ZERO, on_not_in_range);
        true
    }

    pub unsafe fn check_bit_in_table(&self, table: Handle_2<ByteArray>, on_bit_set: Ptr<Label>) {
        self.masm.move_heap_object(RAX, Handle_2::from_handle(table), RelocInfoMode::FULL_EMBEDDED_OBJECT);
        let mut index = Self::current_character();
        if self.mode() != RegExpMacroAssembler::LATIN1
            || RegExpMacroAssembler::TABLE_MASK != String::MAX_ONE_BYTE_CHAR_CODE
        {
            Assembler::movq::<Register, Register>(&self.masm, RCX, Self::current_character());
            self.masm.andq_register::<Immediate>(RCX, Immediate::new(RegExpMacroAssembler::TABLE_MASK));
            index = RCX;
        }
        Assembler::cmpb_operand_operand_immediate(
            &self.masm,
            field_operand_register(RAX, index, ScaleFactor::Times1, ByteArray::offset_of_data_start()),
            Immediate::new(0),
        );
        self.branch_or_backtrack(Condition::NotEqual, on_bit_set);
    }

    pub unsafe fn emit_skip_until_bit_in_table_simd_helper(
        &self,
        cp_offset: i32,
        advance_by: i32,
        nibble_table_handle: Handle_2<ByteArray>,
        bounds_check_offset: i32,
        scalar_fallback: Ptr<Label>,
        on_match: FunctionRef<unsafe fn(usize, u8, u8)>,
    ) {
        // This function uses rax and r11 as scratch, and {xmm0..5} for simd.

        let mut simd_loop = Label::new();
        let mut advance_vector = Label::new();
        let mut process_next_bit = Label::new();
        // Currently this helper is only used for LATIN1.
        rt::dcheck!(RegExpMacroAssembler::mode(self) == RegExpMacroAssembler::LATIN1);
        let chars_per_vector: i32 = rt::div(VECTOR_SIZE, self.char_size());
        // Hoist the bounds check, there is one more copy before the loop backedge.
        //
        // Fallback to scalar version if there are less than kCharsPerVector chars
        // left in the subject. We subtract 1 because check_position assumes we are
        // reading 1 character plus cp_offset. So the -1 is the character that is
        // assumed to be read by default.
        self.check_position(
            bounds_check_offset.wrapping_add(chars_per_vector).wrapping_add(CHECK_POSITION_OFFSET),
            scalar_fallback,
        );
        // Hoist constants.
        let nibble_table = XMM0;
        self.masm.move_heap_object(
            R11,
            Handle_2::from_handle(nibble_table_handle),
            RelocInfoMode::FULL_EMBEDDED_OBJECT,
        );
        self.masm.movdqu::<XMMRegister, Operand>(nibble_table, field_operand(R11, ByteArray::offset_of_data_start()));
        let nibble_mask = XMM1;
        self.splat_to_xmm(nibble_mask, 0x0f0f0f0f_0f0f0f0f, R11);
        let hi_nibble_lookup_mask = XMM2;
        self.splat_to_xmm(hi_nibble_lookup_mask, 0x80402010_08040201, R11);
        self.masm.bind(simd_loop.p());
        // Load next characters into vector.
        let mut input_vec = XMM3;
        self.masm.movdqu::<XMMRegister, Operand>(input_vec, {
            rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::Times1, cp_offset));
            *v
        });
        // Extract low nibbles.
        // lo_nibbles = input & 0x0f
        let mut lo_nibbles = XMM4;
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.masm.andps_with_args::<XMMRegister>(lo_nibbles, nibble_mask, input_vec);
        } else {
            self.masm.movdqa::<XMMRegister>(lo_nibbles, nibble_mask);
            self.masm.andps_with_args::<XMMRegister>(lo_nibbles, lo_nibbles, input_vec);
        }
        // Extract high nibbles.
        // hi_nibbles = (input >> 4) & 0x0f
        self.masm.psrlw::<u8>(input_vec, 4);
        let hi_nibbles = reassign_register(input_vec.p());
        self.masm.andps_with_args::<XMMRegister>(hi_nibbles, hi_nibbles, nibble_mask);
        // Get rows of nibbles table based on low nibbles.
        // row = nibble_table[lo_nibbles]
        let mut row = XMM5;
        self.masm.pshufb_with_mask::<XMMRegister>(row, nibble_table, lo_nibbles);
        // Check if high nibble is set in row.
        // bitmask = 1 << (hi_nibbles & 0x7)
        //         = hi_nibble_lookup_mask[hi_nibbles] & 0x7
        // Note: The hi_nibbles & 0x7 part is implicitly executed, because the
        // input table contains two repeats of the 0x80402010'08040201 pattern.
        // The pshufb instruction also sets the output to zero if bit 7 is set
        // in the input, but that never happens because of the andps with the
        // nibble mask above.
        let bitmask = reassign_register(lo_nibbles.p());
        self.masm.pshufb_with_mask::<XMMRegister>(bitmask, hi_nibble_lookup_mask, hi_nibbles);
        // result = row & bitmask == bitmask
        let result = reassign_register(row.p());
        self.masm.andps_with_args::<XMMRegister>(result, result, bitmask);
        self.masm.pcmpeqb_with_args(result, result, bitmask);
        // Check if any bit is set.
        // Copy the most significant bit of each result byte to r11.
        self.masm.pmovmskb(R11, result);
        self.masm.testl::<Register, Register>(R11, R11);
        self.masm.j(Condition::ZERO, advance_vector.p(), LabelDistance::Far);
        self.masm.bind(process_next_bit.p());
        // Extract the position of the lowest set bit.
        self.masm.bsfl(RAX, R11);
        if self.mode() == RegExpMacroAssembler::UC16 {
            // Make sure that we skip an even number of bytes in 2-byte subjects.
            // Odd skips can happen if the higher byte produced a match.
            // False positives should be rare and are no problem in general, as the
            // following instructions will check for an exact match.
            self.masm.andl_register::<Immediate>(RAX, Immediate::new(0xfffe));
        }
        // We've found a match and loaded the bit position into rax. r11 MUST be
        // preserved across this call if execution continues in the fallthrough path.
        on_match.call_register(RAX, R11);
        // Clear the lowest set bit.
        if self.masm.is_enabled(CpuFeature::BMI1) {
            self.masm.blsrl(R11, R11);
        } else {
            // The fallback sequence is:
            // r11 = r11 & (r11 - 1)
            self.masm.leal(RAX, {
                rt::local!(v = Operand::construct(R11, -1));
                *v
            });
            self.masm.andl_register::<Register>(R11, RAX);
        }
        self.masm.j(Condition::NOT_ZERO, process_next_bit.p(), LabelDistance::Near);
        // The maximum lookahead for boyer moore is less than vector size, so we can
        // ignore advance_by in the vectorized version.
        rt::dcheck!(advance_by as i128 <= MAX_LOOKAHEAD_FOR_BOYER_MOORE as i128);
        rt::dcheck!((MAX_LOOKAHEAD_FOR_BOYER_MOORE as i128) < chars_per_vector as i128);
        self.masm.bind(advance_vector.p());
        self.advance_current_position(chars_per_vector);
        self.check_position(
            bounds_check_offset.wrapping_add(chars_per_vector).wrapping_add(CHECK_POSITION_OFFSET),
            scalar_fallback,
        );
        self.masm.jmp(simd_loop.p(), LabelDistance::Near);
    }
}

pub const VECTOR_SIZE: i32 = 16;

/// Hoist the bounds check, there is one more copy before the loop backedge.
///
/// Fallback to scalar version if there are less than kCharsPerVector chars
/// left in the subject. We subtract 1 because check_position assumes we are
/// reading 1 character plus cp_offset. So the -1 is the character that is
/// assumed to be read by default.
pub const CHECK_POSITION_OFFSET: i32 = -1;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn skip_until_bit_in_table(
        &self,
        cp_offset: i32,
        table: Handle_2<ByteArray>,
        nibble_table_array: Handle_2<ByteArray>,
        advance_by: i32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        let mut scalar_repeat = Label::new();
        let table_reg = R9;
        self.masm.move_heap_object(table_reg, Handle_2::from_handle(table), RelocInfoMode::FULL_EMBEDDED_OBJECT);
        let emit_scalar_check = move || {
            self.check_position(bounds_check_offset, on_no_match);
            self.load_current_character_unchecked(cp_offset, 1);
            let mut index = Self::current_character();
            if self.mode() != RegExpMacroAssembler::LATIN1
                || RegExpMacroAssembler::TABLE_MASK != String::MAX_ONE_BYTE_CHAR_CODE
            {
                index = RCX;
                Assembler::movq::<Register, Register>(&self.masm, index, Self::current_character());
                self.masm.andq_register::<Immediate>(index, Immediate::new(RegExpMacroAssembler::TABLE_MASK));
            }
            Assembler::cmpb_operand_operand_immediate(
                &self.masm,
                field_operand_register(table_reg, index, ScaleFactor::Times1, ByteArray::offset_of_data_start()),
                Immediate::new(0),
            );
            self.masm.j(Condition::NotEqual, on_match, LabelDistance::Far);
            self.advance_current_position(advance_by);
        };
        let use_simd = self.skip_until_bit_in_table_use_simd(advance_by);
        if use_simd {
            // Scalar check for the first position to avoid SIMD setup overhead if we
            // find a potential match immediately.
            emit_scalar_check();
            rt::dcheck!(!nibble_table_array.base.is_null());
            let mut scalar = Label::new();
            self.emit_skip_until_bit_in_table_simd_helper(
                cp_offset,
                advance_by,
                nibble_table_array,
                bounds_check_offset,
                scalar.p(),
                rt::function_ref!(move |index: Register, callee_saved: Register| {
                    // No need to push callee_saved since we never fall through.
                    self.masm.addq::<Register, Register>(RDI, index);
                    self.load_current_character_unchecked(cp_offset, 1);
                    self.masm.jmp(on_match, LabelDistance::Far);
                }),
            );
            self.bind(scalar.p());
        }
        // Scalar version.
        self.bind(scalar_repeat.p());
        emit_scalar_check();
        self.masm.jmp(scalar_repeat.p(), LabelDistance::Near);
    }

    pub unsafe fn skip_until_bit_in_table_use_simd(&self, advance_by: i32) -> bool {
        // To use the SIMD variant we require SSSE3 as there is no shuffle equivalent
        // in older extensions.
        // In addition we only use SIMD instead of the scalar version if we advance by
        // 1 byte in each iteration. For higher values the scalar version performs
        // better.
        // We only implemented the SIMD version in one-byte mode.
        V8_FLAGS.regexp_simd.to_value()
            && advance_by.wrapping_mul(self.char_size()) == 1
            && CpuFeatures::is_supported(CpuFeature::SSSE3)
    }
}

pub unsafe fn pcmpeq(masm: Ptr<MacroAssembler>, dest: XMMRegister, src1: XMMRegister, src2: XMMRegister, width: i32) {
    match width {
        1 => {
            masm.pcmpeqb_with_args(dest, src1, src2);
        }
        2 => {
            masm.pcmpeqw_with_args(dest, src1, src2);
        }
        4 => {
            masm.pcmpeqd_with_args(dest, src1, src2);
        }
        _ => {
            unreachable!();
        }
    }
}

impl RegExpMacroAssemblerX64 {
    pub unsafe fn skip_until_char_and_use_simd(&self, advance_by: i32) -> bool {
        V8_FLAGS.regexp_simd.to_value() && advance_by == 1
    }

    pub unsafe fn skip_until_char_and_simd(
        &self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        mask: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        let mut scalar = Label::new();
        let mut simd_loop = Label::new();
        let mut found = Label::new();
        let chars_per_vector: i32 = rt::div(SKIP_UNTIL_CHAR_AND_SIMD_VECTOR_SIZE, self.char_size());
        let check_offset = bounds_check_offset
            .wrapping_add(chars_per_vector)
            .wrapping_add(SKIP_UNTIL_CHAR_AND_SIMD_CHECK_POSITION_OFFSET);
        self.check_position(check_offset, scalar.p());
        let mask_vec = XMM0;
        let char_vec = XMM1;
        // Splat character & mask.
        self.splat_characters_to_xmm(char_vec, character & self.char_mask(), 1, R11);
        self.splat_characters_to_xmm(mask_vec, mask & self.char_mask(), 1, R11);
        self.masm.bind(simd_loop.p());
        let input_vec = XMM2;
        self.masm.movdqu::<XMMRegister, Operand>(input_vec, {
            rt::local!(
                v = Operand::construct_with_index(
                    RSI,
                    RDI,
                    ScaleFactor::Times1,
                    cp_offset.wrapping_mul(self.char_size())
                )
            );
            *v
        });
        self.masm.pand(input_vec, mask_vec);
        pcmpeq(self.masm(), input_vec, input_vec, char_vec, self.char_size());
        self.masm.pmovmskb(RAX, input_vec);
        self.masm.testl::<Register, Register>(RAX, RAX);
        self.masm.j(Condition::NOT_ZERO, found.p(), LabelDistance::Near);
        self.advance_current_position(chars_per_vector);
        self.masm.cmp(RDI, check_offset.wrapping_neg().wrapping_mul(self.char_size()));
        self.masm.j(Condition::Less, simd_loop.p(), LabelDistance::Near);
        self.masm.jmp(scalar.p(), LabelDistance::Near);
        self.masm.bind(found.p());
        self.masm.bsfl(RAX, RAX);
        self.masm.addq::<Register, Register>(RDI, RAX);
        self.load_current_character_unchecked(cp_offset, 1);
        self.masm.jmp(on_match, LabelDistance::Far);
        self.masm.bind(scalar.p());
    }
}

pub const SKIP_UNTIL_CHAR_AND_SIMD_VECTOR_SIZE: i32 = 16;

pub const SKIP_UNTIL_CHAR_AND_SIMD_CHECK_POSITION_OFFSET: i32 = -1;

impl RegExpMacroAssemblerX64 {
    /// Replicates a 64-bit immediate value to all lanes of a 128-bit vector.
    pub unsafe fn splat_to_xmm(&self, dst: XMMRegister, splat_value: usize, scratch: Register) {
        self.masm.move_(scratch, splat_value as isize);
        Assembler::movq_xmm_register(&self.masm, dst, scratch);
        if CpuFeatures::is_supported(CpuFeature::SSE3) {
            CpuFeatureScope::new(self.masm().cast(), CpuFeature::SSE3);
            self.masm.movddup::<XMMRegister>(dst, dst);
        } else {
            self.masm.shufpd(dst, dst, 0);
        }
    }

    /// Replicates a packed character pattern (containing character_count characters
    /// of size char_size()) to all lanes of a 128-bit vector.
    pub unsafe fn splat_characters_to_xmm(
        &self,
        dst: XMMRegister,
        value: u32,
        character_count: i32,
        scratch: Register,
    ) {
        let pattern_size = character_count.wrapping_mul(self.char_size());
        rt::dcheck!(pattern_size == 1 || pattern_size == 2 || pattern_size == 4);
        let mut val64 = value as usize;
        if pattern_size == 1 {
            val64 &= 0xff;
            val64 = val64 | (val64 << 8);
            val64 = val64 | (val64 << 16);
            val64 = val64 | (val64 << 32);
        } else if pattern_size == 2 {
            val64 &= 0xffff;
            val64 = val64 | (val64 << 16);
            val64 = val64 | (val64 << 32);
        } else if pattern_size == 4 {
            val64 &= 0xffffffff;
            val64 = val64 | (val64 << 32);
        }
        self.splat_to_xmm(dst, val64, scratch);
    }

    pub unsafe fn skip_until_char_use_simd(&self, advance_by: i32) -> bool {
        V8_FLAGS.regexp_simd.to_value() && advance_by == 1
    }

    pub unsafe fn skip_until_char_simd(
        &self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        let mut scalar = Label::new();
        let mut simd_loop = Label::new();
        let mut found = Label::new();
        let chars_per_vector: i32 = rt::div(SKIP_UNTIL_CHAR_SIMD_VECTOR_SIZE, self.char_size());
        let check_offset =
            bounds_check_offset.wrapping_add(chars_per_vector).wrapping_add(SKIP_UNTIL_CHAR_SIMD_CHECK_POSITION_OFFSET);
        rt::dcheck!(check_offset >= 0);
        self.check_position(check_offset, scalar.p());
        let char_vec = XMM0;
        self.splat_characters_to_xmm(char_vec, character, 1, R11);
        self.masm.bind(simd_loop.p());
        let input_vec = XMM1;
        self.masm.movdqu::<XMMRegister, Operand>(input_vec, {
            rt::local!(
                v = Operand::construct_with_index(
                    RSI,
                    RDI,
                    ScaleFactor::Times1,
                    cp_offset.wrapping_mul(self.char_size())
                )
            );
            *v
        });
        pcmpeq(self.masm(), input_vec, input_vec, char_vec, self.char_size());
        self.masm.pmovmskb(RAX, input_vec);
        self.masm.testl::<Register, Register>(RAX, RAX);
        self.masm.j(Condition::NOT_ZERO, found.p(), LabelDistance::Near);
        self.advance_current_position(chars_per_vector);
        self.masm.cmp(RDI, check_offset.wrapping_neg().wrapping_mul(self.char_size()));
        self.masm.j(Condition::Less, simd_loop.p(), LabelDistance::Near);
        self.masm.jmp(scalar.p(), LabelDistance::Near);
        self.masm.bind(found.p());
        self.masm.bsfl(RAX, RAX);
        self.masm.addq::<Register, Register>(RDI, RAX);
        self.load_current_character_unchecked(cp_offset, 1);
        self.masm.jmp(on_match, LabelDistance::Far);
        self.masm.bind(scalar.p());
    }
}

pub const SKIP_UNTIL_CHAR_SIMD_VECTOR_SIZE: i32 = 16;

pub const SKIP_UNTIL_CHAR_SIMD_CHECK_POSITION_OFFSET: i32 = -1;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn skip_until_char_or_char_use_simd(&self, advance_by: i32) -> bool {
        V8_FLAGS.regexp_simd.to_value() && advance_by == 1
    }

    pub unsafe fn skip_until_char_or_char_simd(
        &self,
        cp_offset: i32,
        advance_by: i32,
        char1: u32,
        char2: u32,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        let mut scalar = Label::new();
        let mut simd_loop = Label::new();
        let mut found = Label::new();
        let chars_per_vector: i32 = rt::div(SKIP_UNTIL_CHAR_OR_CHAR_SIMD_VECTOR_SIZE, self.char_size());
        let check_offset = bounds_check_offset
            .wrapping_add(chars_per_vector)
            .wrapping_add(SKIP_UNTIL_CHAR_OR_CHAR_SIMD_CHECK_POSITION_OFFSET);
        self.check_position(check_offset, scalar.p());
        let char1_vec = XMM0;
        let char2_vec = XMM1;
        self.splat_characters_to_xmm(char1_vec, char1, 1, R11);
        self.splat_characters_to_xmm(char2_vec, char2, 1, R11);
        self.masm.bind(simd_loop.p());
        let input_vec = XMM2;
        self.masm.movdqu::<XMMRegister, Operand>(input_vec, {
            rt::local!(
                v = Operand::construct_with_index(
                    RSI,
                    RDI,
                    ScaleFactor::Times1,
                    cp_offset.wrapping_mul(self.char_size())
                )
            );
            *v
        });
        let eq1 = XMM4;
        let eq2 = XMM3;
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            CpuFeatureScope::new(self.masm().cast(), CpuFeature::AVX);
            pcmpeq(self.masm(), eq1, input_vec, char1_vec, self.char_size());
            pcmpeq(self.masm(), eq2, input_vec, char2_vec, self.char_size());
            self.masm.orps_with_args(eq1, eq1, eq2);
        } else {
            self.masm.movdqa::<XMMRegister>(eq1, input_vec);
            self.masm.movdqa::<XMMRegister>(eq2, input_vec);
            pcmpeq(self.masm(), eq1, eq1, char1_vec, self.char_size());
            pcmpeq(self.masm(), eq2, eq2, char2_vec, self.char_size());
            self.masm.por(eq1, eq2);
        }
        self.masm.pmovmskb(RAX, eq1);
        self.masm.testl::<Register, Register>(RAX, RAX);
        self.masm.j(Condition::NOT_ZERO, found.p(), LabelDistance::Near);
        self.advance_current_position(chars_per_vector);
        self.masm.cmp(RDI, check_offset.wrapping_neg().wrapping_mul(self.char_size()));
        self.masm.j(Condition::Less, simd_loop.p(), LabelDistance::Near);
        self.masm.jmp(scalar.p(), LabelDistance::Near);
        self.masm.bind(found.p());
        self.masm.bsfl(RAX, RAX);
        self.masm.addq::<Register, Register>(RDI, RAX);
        self.load_current_character_unchecked(cp_offset, 1);
        self.masm.jmp(on_match, LabelDistance::Far);
        self.masm.bind(scalar.p());
    }
}

pub const SKIP_UNTIL_CHAR_OR_CHAR_SIMD_VECTOR_SIZE: i32 = 16;

pub const SKIP_UNTIL_CHAR_OR_CHAR_SIMD_CHECK_POSITION_OFFSET: i32 = -1;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn can_skip_until_masked_pair() -> bool {
        V8_FLAGS.regexp_simd.to_value()
            && CpuFeatures::is_supported(CpuFeature::AVX2)
            && CpuFeatures::is_supported(CpuFeature::BMI2)
    }

    pub unsafe fn skip_until_masked_pair(
        &self,
        first: Ptr<MaskedCharacter>,
        second: Ptr<MaskedCharacter>,
        bounds_check_offset: i32,
        on_match: Ptr<Label>,
        on_no_match: Ptr<Label>,
    ) {
        CpuFeatureScope::new(self.masm().cast(), CpuFeature::AVX);
        CpuFeatureScope::new(self.masm().cast(), CpuFeature::AVX2);
        CpuFeatureScope::new(self.masm().cast(), CpuFeature::BMI2);
        let count: i32 = if second.mask == 0 { 1 } else { 2 };
        let last_offset: i32 = if count == 1 { first.cp_offset } else { first.cp_offset.max(second.cp_offset) };
        rt::dcheck!(last_offset <= bounds_check_offset);
        // The last position that is in bounds, and the last one where a whole vector
        // of positions is.
        let last_position = bounds_check_offset.wrapping_add(1).wrapping_neg().wrapping_mul(self.char_size());
        let last_vector = last_position.wrapping_sub(SKIP_UNTIL_MASKED_PAIR_VECTOR_SIZE.wrapping_sub(self.char_size()));
        let mut next_vector = Label::new();
        let mut near_end = Label::new();
        let mut found = Label::new();
        let mut match_ = Label::new();
        let mut no_match = Label::new();
        self.masm.cmp(RDI, last_position);
        self.branch_or_backtrack(Condition::Greater, on_no_match);
        let constants = self.isolate().factory().new_byte_array(
            (4i32 * 32) as u32,
            AllocationType::Old,
            AllocationAlignment::TaggedAligned,
        );
        let constant_values: [u32; 4] = [first.value, second.value, first.mask, second.mask];
        for i in 0..4i32 * 32 {
            let value = *constant_values.p().cast::<u32>().offset((i / SKIP_UNTIL_MASKED_PAIR_VECTOR_SIZE) as isize);
            constants.set(
                i,
                (value.wrapping_shr(BITS_PER_BYTE.wrapping_mul(rt::rem(i, self.char_size())) as u32) & 0xff) as u8,
            );
        }
        let values: [YMMRegister; 2] = [YMM0, YMM1];
        let masks: [YMMRegister; 2] = [YMM2, YMM3];
        let inputs: [YMMRegister; 2] = [YMM4, YMM5];
        let characters: [Ptr<MaskedCharacter>; 2] = [first, second];
        self.masm.move_heap_object(R11, Handle_2::from_handle(constants), RelocInfoMode::FULL_EMBEDDED_OBJECT);
        for i in 0..count {
            let data: i32 = 8;
            self.masm.vmovdqu_ymm_register(
                *values.p().cast::<YMMRegister>().offset(i as isize),
                field_operand(R11, data.wrapping_add(i.wrapping_mul(SKIP_UNTIL_MASKED_PAIR_VECTOR_SIZE))),
            );
            if (*characters.p().cast::<Ptr<MaskedCharacter>>().offset(i as isize)).mask != self.char_mask() {
                self.masm.vmovdqu_ymm_register(
                    *masks.p().cast::<YMMRegister>().offset(i as isize),
                    field_operand(
                        R11,
                        data.wrapping_add(2i32.wrapping_add(i).wrapping_mul(SKIP_UNTIL_MASKED_PAIR_VECTOR_SIZE)),
                    ),
                );
            }
        }
        // Sets a bit in rax for each byte of a position where both characters fit.
        let emit_compare = move || {
            for i in 0..count {
                let input = *inputs.p().cast::<YMMRegister>().offset(i as isize);
                let offset = (*characters.p().cast::<Ptr<MaskedCharacter>>().offset(i as isize))
                    .cp_offset
                    .wrapping_mul(self.char_size());
                self.masm.vmovdqu_ymm_register(input, {
                    rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::Times1, offset));
                    *v
                });
                if (*characters.p().cast::<Ptr<MaskedCharacter>>().offset(i as isize)).mask != self.char_mask() {
                    self.masm.vpand_ymm_register(input, input, *masks.p().cast::<YMMRegister>().offset(i as isize));
                }
                if self.char_size() == 1 {
                    self.masm.vpcmpeqb_ymm_register(input, input, *values.p().cast::<YMMRegister>().offset(i as isize));
                } else {
                    self.masm.vpcmpeqw_ymm_register(input, input, *values.p().cast::<YMMRegister>().offset(i as isize));
                }
            }
            if count == 2 {
                self.masm.vpand_ymm_register(inputs[0], inputs[0], inputs[1]);
            }
            self.masm.vpmovmskb_ymm_register(RAX, inputs[0]);
        };
        self.masm.cmp(RDI, last_vector);
        self.masm.j(Condition::Greater, near_end.p(), LabelDistance::Near);
        self.masm.bind(next_vector.p());
        emit_compare();
        self.masm.testl::<Register, Register>(RAX, RAX);
        self.masm.j(Condition::NOT_ZERO, found.p(), LabelDistance::Near);
        self.masm.addq::<Register, Immediate>(RDI, Immediate::new(SKIP_UNTIL_MASKED_PAIR_VECTOR_SIZE));
        self.masm.cmp(RDI, last_vector);
        self.masm.j(Condition::LessEqual, next_vector.p(), LabelDistance::Near);
        // What is behind the end of the subject on the same page can be read, too:
        // it exists, and stops there are ignored.
        self.masm.bind(near_end.p());
        self.masm.cmp(RDI, last_position);
        self.masm.j(Condition::Greater, no_match.p(), LabelDistance::Near);
        self.masm.leal(R9, {
            rt::local!(
                v = Operand::construct_with_index(
                    RSI,
                    RDI,
                    ScaleFactor::Times1,
                    last_offset.wrapping_mul(self.char_size())
                )
            );
            *v
        });
        self.masm.andl_register::<Immediate>(R9, Immediate::new(4 * KB - 1));
        self.masm.subl::<Register, Immediate>(R9, Immediate::new(4 * KB - 32));
        self.masm.j(Condition::BelowEqual, next_vector.p(), LabelDistance::Near);
        // The next page may not exist. Take the last vector on this one, and drop
        // the positions in front of the current one.
        self.masm.subq_ps::<Register, Register>(RDI, R9);
        emit_compare();
        self.masm.addq::<Register, Register>(RDI, R9);
        self.masm.shrxl(RAX, RAX, R9);
        self.masm.testl::<Register, Register>(RAX, RAX);
        self.masm.j(Condition::NOT_ZERO, found.p(), LabelDistance::Near);
        self.masm.addq::<Register, Immediate>(RDI, Immediate::new(SKIP_UNTIL_MASKED_PAIR_VECTOR_SIZE));
        self.masm.subq_ps::<Register, Register>(RDI, R9);
        self.masm.jmp(near_end.p(), LabelDistance::Near);
        self.masm.bind(found.p());
        self.masm.tzcntl(RAX, RAX);
        self.masm.addq::<Register, Register>(RDI, RAX);
        self.masm.cmp(RDI, last_position);
        self.masm.j(Condition::LessEqual, match_.p(), LabelDistance::Near);
        self.masm.bind(no_match.p());
        self.masm.vzeroupper();
        self.masm.move_(RDI, last_position.wrapping_add(self.char_size()) as isize);
        self.masm.jmp(if !on_no_match.is_null() { on_no_match } else { self.backtrack_label.p() }, LabelDistance::Far);
        self.masm.bind(match_.p());
        self.masm.vzeroupper();
        self.masm.jmp(on_match, LabelDistance::Far);
    }
}

pub const SKIP_UNTIL_MASKED_PAIR_VECTOR_SIZE: i32 = 32;

impl RegExpMacroAssemblerX64 {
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
        let mut scalar_repeat = Label::new();
        let use_simd = self.skip_until_one_of_masked_use_simd(advance_by);
        // Number of characters loaded and width of mask/chars to check.
        // TODO(pthier): Support/optimize other variants.
        rt::dcheck!(RegExpMacroAssembler::mode(self) == RegExpMacroAssembler::LATIN1); // TODO(pthier): Support 2-byte.
        if use_simd {
            // We load the 16 characters from the subject into 4 different vector
            // registers, each offset by 1. This is required as we want to check 4
            // contiguous characters.
            // E.g. "This is a sample subject" will be loaded as:
            // input_vec1 = "This is a sample"
            // input_vec2 = "his is a sample "
            // input_vec3 = "is is a sample s"
            // input_vec4 = "s is a sample su"
            // We then check each of these vectors against both_mask and both_chars
            // (each containing 4 characters). Whenever we find a match, we simply
            // delegate the task of finding the exact match index to the scalar version
            // (getting the correct index from vector registers is complicated and
            // slower).
            let mut simd_repeat = Label::new();
            let mut scalar = Label::new();
            let mut scalar_after_simd = Label::new();
            let mut found = Label::new();
            let chars_per_vector: i32 = rt::div(SKIP_UNTIL_ONE_OF_MASKED_VECTOR_SIZE, self.char_size());
            // Fallback to scalar version if there are less than kCharsPerVector +
            // character_count - 1 chars left in the subject. We subtract 1 from
            // kCharsPerVector because check_position assumes we are reading 1 character
            // plus max_offset. So the -1 is the character that is assumed to be
            // read by default.
            let max_stride_offset =
                max_offset.wrapping_add(chars_per_vector).wrapping_sub(1).wrapping_add(CHARACTER_COUNT).wrapping_sub(1);
            self.check_position(max_stride_offset, scalar.p());
            // Save callee-saved XMM registers.
            // TODO(pthier): Consider saving callee-saved XMM registers in the
            // prologue if more optimizations need them.
            self.masm.subq_ps::<Register, Immediate>(RSP, Immediate::new(6 * 16));
            self.masm.movupd_operand(
                {
                    rt::local!(v = Operand::construct(RSP, 0));
                    *v
                },
                XMM6,
            );
            self.masm.movupd_operand(
                {
                    rt::local!(v = Operand::construct(RSP, 1 * 16));
                    *v
                },
                XMM7,
            );
            self.masm.movupd_operand(
                {
                    rt::local!(v = Operand::construct(RSP, 2 * 16));
                    *v
                },
                XMM8,
            );
            self.masm.movupd_operand(
                {
                    rt::local!(v = Operand::construct(RSP, 3 * 16));
                    *v
                },
                XMM9,
            );
            self.masm.movupd_operand(
                {
                    rt::local!(v = Operand::construct(RSP, 4 * 16));
                    *v
                },
                XMM10,
            );
            self.masm.movupd_operand(
                {
                    rt::local!(v = Operand::construct(RSP, 5 * 16));
                    *v
                },
                XMM11,
            );
            // Load constants.
            let both_mask_vec = XMM0;
            self.splat_characters_to_xmm(both_mask_vec, both_mask, CHARACTER_COUNT, R11);
            let both_chars_vec = XMM1;
            self.splat_characters_to_xmm(both_chars_vec, both_chars, CHARACTER_COUNT, R11);
            let mask1_vec = XMM2;
            self.splat_characters_to_xmm(mask1_vec, mask1, CHARACTER_COUNT, R11);
            let chars1_vec = XMM3;
            self.splat_characters_to_xmm(chars1_vec, chars1, CHARACTER_COUNT, R11);
            let mask2_vec = XMM4;
            self.splat_characters_to_xmm(mask2_vec, mask2, CHARACTER_COUNT, R11);
            let chars2_vec = XMM5;
            self.splat_characters_to_xmm(chars2_vec, chars2, CHARACTER_COUNT, R11);
            self.bind(simd_repeat.p());
            // Load next characters into vectors.
            let input_vec1 = XMM6;
            let input_vec2 = XMM7;
            let input_vec3 = XMM8;
            let input_vec4 = XMM9;
            self.masm.movdqu::<XMMRegister, Operand>(input_vec1, {
                rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::Times1, cp_offset));
                *v
            });
            self.masm.movdqu::<XMMRegister, Operand>(input_vec2, {
                rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::Times1, cp_offset.wrapping_add(1)));
                *v
            });
            self.masm.movdqu::<XMMRegister, Operand>(input_vec3, {
                rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::Times1, cp_offset.wrapping_add(2)));
                *v
            });
            self.masm.movdqu::<XMMRegister, Operand>(input_vec4, {
                rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::Times1, cp_offset.wrapping_add(3)));
                *v
            });
            // Helper to check if any of 4 input vectors matches. I.e. computes (input &
            // mask) == characters for each input. If any input matched, |result| is set
            // to a value != 0. We don't try to compute the exact match index, as this
            // is rather expensive. Instead we use the scalar version to find the exact
            // match index within a block.
            let result = XMM10;
            let and_check4_chars_simd = move |res: XMMRegister, characters: XMMRegister, mask: XMMRegister| {
                let tmp = XMM11;
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    CpuFeatureScope::new(self.masm().cast(), CpuFeature::AVX);
                    self.masm.andps_with_args::<XMMRegister>(res, mask, input_vec1);
                    pcmpeq(self.masm(), res, res, characters, CHARACTER_COUNT);
                    self.masm.andps_with_args::<XMMRegister>(tmp, mask, input_vec2);
                    pcmpeq(self.masm(), tmp, tmp, characters, CHARACTER_COUNT);
                    self.masm.orps_with_args(res, res, tmp);
                    self.masm.andps_with_args::<XMMRegister>(tmp, mask, input_vec3);
                    pcmpeq(self.masm(), tmp, tmp, characters, CHARACTER_COUNT);
                    self.masm.orps_with_args(res, res, tmp);
                    self.masm.andps_with_args::<XMMRegister>(tmp, mask, input_vec4);
                    pcmpeq(self.masm(), tmp, tmp, characters, CHARACTER_COUNT);
                    self.masm.orps_with_args(res, res, tmp);
                } else {
                    self.masm.movdqa::<XMMRegister>(res, mask);
                    self.masm.andps_with_args::<XMMRegister>(res, res, input_vec1);
                    pcmpeq(self.masm(), res, res, characters, CHARACTER_COUNT);
                    self.masm.movdqa::<XMMRegister>(tmp, mask);
                    self.masm.andps_with_args::<XMMRegister>(tmp, tmp, input_vec2);
                    pcmpeq(self.masm(), tmp, tmp, characters, CHARACTER_COUNT);
                    self.masm.orps_with_args(res, res, tmp);
                    self.masm.movdqa::<XMMRegister>(tmp, mask);
                    self.masm.andps_with_args::<XMMRegister>(tmp, tmp, input_vec3);
                    pcmpeq(self.masm(), tmp, tmp, characters, CHARACTER_COUNT);
                    self.masm.orps_with_args(res, res, tmp);
                    self.masm.movdqa::<XMMRegister>(tmp, mask);
                    self.masm.andps_with_args::<XMMRegister>(tmp, tmp, input_vec4);
                    pcmpeq(self.masm(), tmp, tmp, characters, CHARACTER_COUNT);
                    self.masm.orps_with_args(res, res, tmp);
                }
            };
            // Tests if any bit was set. Sets ZF to 0 if any bit was set.
            let test_any_set = move |reg: XMMRegister| {
                let scratch = R11;
                if CpuFeatures::is_supported(CpuFeature::SSE4_1) {
                    CpuFeatureScope::new(self.masm().cast(), CpuFeature::SSE4_1);
                    self.masm.ptest(reg, reg);
                } else {
                    self.masm.pmovmskb(scratch, reg);
                    self.masm.testl::<Register, Register>(scratch, scratch);
                }
            };
            // Check both_chars with both_mask.
            and_check4_chars_simd(result, both_chars_vec, both_mask_vec);
            test_any_set(result);
            self.masm.j(Condition::NOT_ZERO, found.p(), LabelDistance::Near);
            self.advance_current_position(chars_per_vector);
            self.check_position(max_stride_offset, scalar_after_simd.p());
            self.masm.jmp(simd_repeat.p(), LabelDistance::Far);
            self.bind(found.p());
            // Check chars1 with mask1.
            and_check4_chars_simd(result, chars1_vec, mask1_vec);
            test_any_set(result);
            self.masm.j(Condition::NOT_ZERO, scalar_after_simd.p(), LabelDistance::Near);
            // Check chars2 with mask2.
            and_check4_chars_simd(result, chars2_vec, mask2_vec);
            test_any_set(result);
            self.masm.j(Condition::NOT_ZERO, scalar_after_simd.p(), LabelDistance::Near);
            self.advance_current_position(chars_per_vector);
            self.check_position(max_stride_offset, scalar_after_simd.p());
            self.masm.jmp(simd_repeat.p(), LabelDistance::Far);
            self.bind(scalar_after_simd.p());
            // Restore callee-saved XMM registers.
            self.masm.movupd(XMM11, {
                rt::local!(v = Operand::construct(RSP, 5 * 16));
                *v
            });
            self.masm.movupd(XMM10, {
                rt::local!(v = Operand::construct(RSP, 4 * 16));
                *v
            });
            self.masm.movupd(XMM9, {
                rt::local!(v = Operand::construct(RSP, 3 * 16));
                *v
            });
            self.masm.movupd(XMM8, {
                rt::local!(v = Operand::construct(RSP, 2 * 16));
                *v
            });
            self.masm.movupd(XMM7, {
                rt::local!(v = Operand::construct(RSP, 1 * 16));
                *v
            });
            self.masm.movupd(XMM6, {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            });
            self.masm.addq::<Register, Immediate>(RSP, Immediate::new(6 * 16));
            self.bind(scalar.p());
        }
        // Scalar version.
        let mut found = Label::new();
        self.bind(scalar_repeat.p());
        rt::dcheck!(max_offset >= cp_offset.wrapping_add(CHARACTER_COUNT).wrapping_sub(1));
        self.check_position(max_offset, on_failure);
        self.load_current_character_unchecked(cp_offset, CHARACTER_COUNT);
        if both_chars == 0 {
            self.masm.testl::<Register, Immediate>(Self::current_character(), Immediate::new(both_mask as i32));
        } else {
            self.masm.move_(RAX, both_mask as isize);
            self.masm.andq_register::<Register>(RAX, Self::current_character());
            self.masm.cmpl::<Register, Immediate>(RAX, Immediate::new(both_chars as i32));
        }
        self.masm.j(Condition::Equal, found.p(), LabelDistance::Near);
        self.advance_current_position(advance_by);
        self.masm.jmp(scalar_repeat.p(), LabelDistance::Near);
        self.bind(found.p());
        self.masm.move_(RAX, mask1 as isize);
        self.masm.andq_register::<Register>(RAX, Self::current_character());
        self.masm.cmpl::<Register, Immediate>(RAX, Immediate::new(chars1 as i32));
        self.masm.j(Condition::Equal, on_match1, LabelDistance::Far);
        self.masm.move_(RAX, mask2 as isize);
        self.masm.andq_register::<Register>(RAX, Self::current_character());
        self.masm.cmpl::<Register, Immediate>(RAX, Immediate::new(chars2 as i32));
        self.masm.j(Condition::Equal, on_match2, LabelDistance::Far);
        self.advance_current_position(advance_by);
        self.masm.jmp(scalar_repeat.p(), LabelDistance::Near);
    }
}

/// Number of characters loaded and width of mask/chars to check.
/// TODO(pthier): Support/optimize other variants.
pub const CHARACTER_COUNT: i32 = 4;

pub const SKIP_UNTIL_ONE_OF_MASKED_VECTOR_SIZE: i32 = 16;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn skip_until_one_of_masked_use_simd(&self, advance_by: i32) -> bool {
        // We only use SIMD instead of the scalar version if we advance by 1 byte
        // in each iteration. For higher values the scalar version performs better.
        V8_FLAGS.regexp_simd.to_value() && advance_by.wrapping_mul(self.char_size()) == 1
    }

    pub unsafe fn skip_until_one_of_masked3_use_simd(&self, args: Ptr<SkipUntilOneOfMasked3Args>) -> bool {
        V8_FLAGS.regexp_simd.to_value() && self.char_size() == 1 && CpuFeatures::is_supported(CpuFeature::SSSE3)
    }

    pub unsafe fn skip_until_one_of_masked3(&self, args: Ptr<SkipUntilOneOfMasked3Args>) {
        // See the definition of the BC_SKIP_UNTIL_ONE_OF_MASKED3 peephole bytecode
        // for more context. The initial bytecode sequence is:
        //
        // sequence offset name
        // bc0   0  SKIP_UNTIL_BIT_IN_TABLE
        // bc1  24  LOAD_4_CURRENT_CHARS
        // bc2  30  AND_CHECK_4_CHARS
        // bc3  40  ADVANCE_CP_AND_GOTO
        // bc4  48  LOAD_4_CURRENT_CHARS
        // bc5  54  AND_CHECK_4_CHARS
        // bc6  64  AND_CHECK_4_CHARS
        // bc7  74  AND_CHECK_NOT_4_CHARS

        if !self.skip_until_one_of_masked3_use_simd(args) {
            // If we cannot optimize the entire sequence, fall back to the generic
            // implementation. Note we may still use simd to optimize a subsequence
            // there.
            RegExpMacroAssembler::skip_until_one_of_masked3(self, args);
            return;
        }
        rt::dcheck!(!args.bc0_nibble_table.base.is_null());
        rt::dcheck!(!args.bc0_table.base.is_null());
        let mut scalar_fallback = Label::new();
        // We need to load 4 chars at bc1 and bc4.
        let bounds_check_offset = args.bc1_bounds_check_offset.max(args.bc4_bounds_check_offset);
        rt::dcheck!(args.bc0_cp_offset <= bounds_check_offset);
        self.emit_skip_until_bit_in_table_simd_helper(
            args.bc0_cp_offset,
            args.bc0_advance_by,
            args.bc0_nibble_table,
            bounds_check_offset,
            scalar_fallback.p(),
            rt::function_ref!(move |index: Register, callee_saved: Register| {
                // skip_until_bit_in_table has matched at offset `index`. Bounds checks
                // have ensured we can safely perform the below loads without checks.
                //
                // The following inner checks are done using simple scalar code.
                let mut bc4_load = Label::new();
                let mut continue_outer_loop = Label::new();
                let mut pop_and_goto_bc5_on_equal = Label::new();
                let mut pop_and_goto_bc6_on_equal = Label::new();
                // The current position is temporarily advanced for this inner block.
                // If no match is found, it is reverted to the previous state before
                // returning to simd code for the next loop iteration.
                // The callee_saved register must be preserved across the inner block.
                // We use free scratch registers r10 and r9 to save rdi and
                // callee_saved, avoiding slow stack push/pop memory operations on the
                // mismatch path.
                Assembler::movq::<Register, Register>(&self.masm, R10, RDI);
                Assembler::movq::<Register, Register>(&self.masm, R9, callee_saved);
                self.masm.addq::<Register, Register>(RDI, index);
                // bc1: Load.
                self.load_current_character(
                    args.bc1_cp_offset,
                    Ptr::null(),
                    false,
                    CHARS_PER_LOAD,
                    RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
                );
                // bc2: Check. (using bc2_characters / bc2_mask operands)
                self.check_character_after_and(args.bc2_characters, args.bc2_mask, bc4_load.p());
                self.go_to(continue_outer_loop.p());
                self.bind(bc4_load.p());
                // bc4: Load.
                self.load_current_character(
                    args.bc4_cp_offset,
                    Ptr::null(),
                    false,
                    CHARS_PER_LOAD,
                    RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
                );
                // bc5, bc6, bc7. (using bc5*, bc6*, bc7* operands)
                self.check_character_after_and(args.bc5_characters, args.bc5_mask, pop_and_goto_bc5_on_equal.p());
                self.check_character_after_and(args.bc6_characters, args.bc6_mask, pop_and_goto_bc6_on_equal.p());
                self.check_not_character_after_and(args.bc7_characters, args.bc7_mask, continue_outer_loop.p());
                // Success cases:
                self.go_to(args.fallthrough_jump_target);
                self.bind(pop_and_goto_bc5_on_equal.p());
                self.go_to(args.bc5_on_equal);
                self.bind(pop_and_goto_bc6_on_equal.p());
                self.go_to(args.bc6_on_equal);
                self.bind(continue_outer_loop.p());
                // Restore the previous current position before continuing.
                Assembler::movq::<Register, Register>(&self.masm, callee_saved, R9);
                Assembler::movq::<Register, Register>(&self.masm, RDI, R10);
            }),
        );
        self.bind(scalar_fallback.p());
        // TODO(jgruber): The fallback is only reached when close to the end of the
        // subject string, and simd can no longer be used. Jump directly to the scalar
        // path.
        RegExpMacroAssembler::skip_until_one_of_masked3(self, args);
    }
}

/// We need to load 4 chars at bc1 and bc4.
pub const CHARS_PER_LOAD: i32 = 4;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn check_special_class_ranges(&self, type_: StandardCharacterSet, on_no_match: Ptr<Label>) {
        rt::dcheck!(RegExpMacroAssembler::can_optimize_special_class_ranges(self, type_));
        // Range checks (c in min..max) are generally implemented by an unsigned
        // (c - min) <= (max - min) check, using the sequence:
        //   leal(rax, Operand(current_character(), -min)) or sub(rax, Immediate(min))
        //   cmpl(rax, Immediate(max - min))
        // TODO(jgruber): No custom implementation (yet): s(UC16), S(UC16).
        match type_ {
            standard_character_set::WHITESPACE => {
                // Match space-characters.
                rt::dcheck!(RegExpMacroAssembler::mode(self) == RegExpMacroAssembler::LATIN1);
                // One byte space characters are '\t'..'\r', ' ' and \u00a0.
                let mut success = Label::new();
                self.masm.cmpl::<Register, Immediate>(Self::current_character(), Immediate::new(b' ' as i32));
                self.masm.j(Condition::Equal, success.p(), LabelDistance::Near);
                // Check range 0x09..0x0D.
                self.masm.leal(RAX, {
                    rt::local!(v = Operand::construct(Self::current_character(), -9));
                    *v
                });
                self.masm.cmpl::<Register, Immediate>(RAX, Immediate::new(13 - 9));
                self.masm.j(Condition::BelowEqual, success.p(), LabelDistance::Near);
                // \u00a0 (NBSP).
                self.masm.cmpl::<Register, Immediate>(RAX, Immediate::new(0x00A0 - 9));
                self.branch_or_backtrack(Condition::NotEqual, on_no_match);
                self.masm.bind(success.p());
            }
            standard_character_set::NOT_WHITESPACE => {
                unreachable!();
            }
            standard_character_set::DIGIT => {
                // Match ASCII digits ('0'..'9').
                self.masm.leal(RAX, {
                    rt::local!(v = Operand::construct(Self::current_character(), -(b'0' as i32)));
                    *v
                });
                self.masm.cmpl::<Register, Immediate>(RAX, Immediate::new(b'9' as i32 - b'0' as i32));
                self.branch_or_backtrack(Condition::Above, on_no_match);
            }
            standard_character_set::NOT_DIGIT => {
                // Match non ASCII-digits.
                self.masm.leal(RAX, {
                    rt::local!(v = Operand::construct(Self::current_character(), -(b'0' as i32)));
                    *v
                });
                self.masm.cmpl::<Register, Immediate>(RAX, Immediate::new(b'9' as i32 - b'0' as i32));
                self.branch_or_backtrack(Condition::BelowEqual, on_no_match);
            }
            standard_character_set::NOT_LINE_TERMINATOR => {
                // Match non-newlines (not 0x0A('\n'), 0x0D('\r'), 0x2028 and 0x2029).
                self.masm.movl::<Register, Register>(RAX, Self::current_character());
                self.masm.xorl_register::<Immediate>(RAX, Immediate::new(1));
                // See if current character is '\n'^1 or '\r'^1, i.e., 0x0B or 0x0C.
                self.masm.subl::<Register, Immediate>(RAX, Immediate::new(0x0B));
                self.masm.cmpl::<Register, Immediate>(RAX, Immediate::new(0x0C - 0x0B));
                self.branch_or_backtrack(Condition::BelowEqual, on_no_match);
                if self.mode() == RegExpMacroAssembler::UC16 {
                    // Compare original value to 0x2028 and 0x2029, using the already
                    // computed (current_char ^ 0x01 - 0x0B). I.e., check for
                    // 0x201D (0x2028 - 0x0B) or 0x201E.
                    self.masm.subl::<Register, Immediate>(RAX, Immediate::new(0x2028 - 0x0B));
                    self.masm.cmpl::<Register, Immediate>(RAX, Immediate::new(0x2029 - 0x2028));
                    self.branch_or_backtrack(Condition::BelowEqual, on_no_match);
                }
            }
            standard_character_set::LINE_TERMINATOR => {
                // Match newlines (0x0A('\n'), 0x0D('\r'), 0x2028 and 0x2029).
                self.masm.movl::<Register, Register>(RAX, Self::current_character());
                self.masm.xorl_register::<Immediate>(RAX, Immediate::new(1));
                // See if current character is '\n'^1 or '\r'^1, i.e., 0x0B or 0x0C.
                self.masm.subl::<Register, Immediate>(RAX, Immediate::new(0x0B));
                self.masm.cmpl::<Register, Immediate>(RAX, Immediate::new(0x0C - 0x0B));
                if self.mode() == RegExpMacroAssembler::LATIN1 {
                    self.branch_or_backtrack(Condition::Above, on_no_match);
                } else {
                    let mut done = Label::new();
                    self.branch_or_backtrack(Condition::BelowEqual, done.p());
                    // Compare original value to 0x2028 and 0x2029, using the already
                    // computed (current_char ^ 0x01 - 0x0B). I.e., check for
                    // 0x201D (0x2028 - 0x0B) or 0x201E.
                    self.masm.subl::<Register, Immediate>(RAX, Immediate::new(0x2028 - 0x0B));
                    self.masm.cmpl::<Register, Immediate>(RAX, Immediate::new(0x2029 - 0x2028));
                    self.branch_or_backtrack(Condition::Above, on_no_match);
                    self.masm.bind(done.p());
                }
            }
            standard_character_set::WORD => {
                if self.mode() != RegExpMacroAssembler::LATIN1 {
                    // Table is 256 entries, so all Latin1 characters can be tested.
                    self.masm.cmpl::<Register, Immediate>(Self::current_character(), Immediate::new(b'z' as i32));
                    self.branch_or_backtrack(Condition::Above, on_no_match);
                }
                self.masm.move_external_reference(RCX, ExternalReference::re_word_character_map());
                // DCHECK_EQ(0, word_character_map()[0]);  // Character '\0' is not a word char.
                self.masm.testb_operand_register(
                    {
                        rt::local!(
                            v = Operand::construct_with_index(RCX, Self::current_character(), ScaleFactor::Times1, 0)
                        );
                        *v
                    },
                    Self::current_character(),
                );
                self.branch_or_backtrack(Condition::ZERO, on_no_match);
            }
            standard_character_set::NOT_WORD => {
                let mut done = Label::new();
                if self.mode() != RegExpMacroAssembler::LATIN1 {
                    // Table is 256 entries, so all Latin1 characters can be tested.
                    self.masm.cmpl::<Register, Immediate>(Self::current_character(), Immediate::new(b'z' as i32));
                    self.masm.j(Condition::Above, done.p(), LabelDistance::Near);
                }
                self.masm.move_external_reference(RCX, ExternalReference::re_word_character_map());
                // DCHECK_EQ(0, word_character_map()[0]);  // Character '\0' is not a word char.
                self.masm.testb_operand_register(
                    {
                        rt::local!(
                            v = Operand::construct_with_index(RCX, Self::current_character(), ScaleFactor::Times1, 0)
                        );
                        *v
                    },
                    Self::current_character(),
                );
                self.branch_or_backtrack(Condition::NOT_ZERO, on_no_match);
                if self.mode() != RegExpMacroAssembler::LATIN1 {
                    self.masm.bind(done.p());
                }
            }
            standard_character_set::EVERYTHING => {
                // Match any character.
            }
            _ => {}
        }
    }

    pub unsafe fn bind_jump_target(&self, label: Ptr<Label>) {
        self.bind(label);
        // TODO(sroettger): There should be an endbr64 instruction here, but it needs
        // more thought how to avoid perf regressions.
    }

    pub unsafe fn can_table_switch_on_bits(&self) -> bool { true }

    pub unsafe fn table_switch_on_bits(&self, shift: i32, table_size: i32, table: Ptr<Label>) {
        rt::dcheck!(is_power_of_two_i32(table_size));
        self.masm.movl::<Register, Register>(RAX, Self::current_character());
        if shift > 0 {
            self.masm.shrl_register(RAX, Immediate::new(shift));
        }
        self.masm.andl_register::<Immediate>(RAX, Immediate::new(table_size.wrapping_sub(1)));
        // The entries are table-relative (target minus the table's own position, as
        // written by write_builtin_jump_table_entry), so the target is reconstructed by
        // adding the table's runtime address rather than the InstructionStream base.
        self.masm.leaq(RCX, Operand::new(table, 0));
        self.masm.movsxlq_operand(RAX, {
            rt::local!(v = Operand::construct_with_index(RCX, RAX, ScaleFactor::Times4, 0));
            *v
        });
        self.masm.addq::<Register, Register>(RCX, RAX);
        // TODO(sroettger): This jump needs an endbr64 instruction but the code is
        // performance sensitive. Needs more thought how to do this in a fast way.
        self.masm.jmp_register(RCX, /* notrack= */ true);
    }

    pub unsafe fn emit_table_switch_table(&self, table: Ptr<Label>, targets: Vector<Ptr<Label>>) {
        // The table is emitted straight into the instruction stream; the caller
        // guarantees the preceding code ends with an unconditional control
        // transfer and that every target is already bound.
        //
        // The entries are raw offset words, not instructions. Bracket them with
        // traps so that a stray fall-through or a jump into the data (rather than
        // through the indirect dispatch) faults instead of executing the offsets
        // as code. The entry trap precedes the alignment so the table itself
        // stays aligned for the indexed load.
        self.masm.int3();
        self.masm.align(INT_SIZE);
        self.masm.bind(table);
        // write_builtin_jump_table_entry emits each table-relative offset and records it
        // in the jump table info, which lets the generated-code validator skip the
        // data instead of decoding it as instructions.
        let table_pos = table.pos();
        for target in rt::values(targets.begin(), targets.end()) {
            rt::dcheck!(target.is_bound());
            self.masm.write_builtin_jump_table_entry(target, table_pos);
        }
        self.masm.int3();
    }

    pub unsafe fn fail(&self) {
        // Return value for failure is zero.
        const { assert!(NativeRegExpMacroAssemblerResult::FAILURE as i32 == 0) };
        if !self.global() {
            self.masm.move_(RAX, NativeRegExpMacroAssemblerResult::FAILURE as isize);
        }
        self.masm.jmp(self.exit_label.p(), LabelDistance::Far);
    }

    pub unsafe fn load_regexp_stack_pointer_from_memory(&self, dst: Register) {
        Assembler::movq::<Register, Operand>(&self.masm, dst, {
            rt::local!(v = Operand::construct(Self::regexp_stack(), Stack::STACK_POINTER_OFFSET));
            *v
        });
    }

    pub unsafe fn store_regexp_stack_pointer_to_memory(&self, src: Register) {
        Assembler::movq::<Operand, Register>(
            &self.masm,
            {
                rt::local!(v = Operand::construct(Self::regexp_stack(), Stack::STACK_POINTER_OFFSET));
                *v
            },
            src,
        );
    }

    pub unsafe fn push_regexp_base_pointer(&self, stack_pointer: Register, scratch: Register) {
        Assembler::movq::<Register, Operand>(&self.masm, scratch, {
            rt::local!(v = Operand::construct(Self::regexp_stack(), Stack::MEMORY_TOP_OFFSET));
            *v
        });
        self.masm.subq_ps::<Register, Register>(scratch, stack_pointer);
        Assembler::movq::<Operand, Register>(
            &self.masm,
            {
                rt::local!(v = Operand::construct(RBP, Self::REGEXP_STACK_BASE_POINTER_OFFSET));
                *v
            },
            scratch,
        );
    }

    pub unsafe fn pop_regexp_base_pointer(&self, stack_pointer_out: Register, scratch: Register) {
        Assembler::movq::<Register, Operand>(&self.masm, scratch, {
            rt::local!(v = Operand::construct(RBP, Self::REGEXP_STACK_BASE_POINTER_OFFSET));
            *v
        });
        Assembler::movq::<Register, Operand>(&self.masm, stack_pointer_out, {
            rt::local!(v = Operand::construct(Self::regexp_stack(), Stack::MEMORY_TOP_OFFSET));
            *v
        });
        self.masm.subq_ps::<Register, Register>(stack_pointer_out, scratch);
        self.store_regexp_stack_pointer_to_memory(stack_pointer_out);
    }

    pub unsafe fn get_code(
        &self,
        re_data: DirectHandle<RegExpData>,
        flags: Flags<i32, i32, i32>,
    ) -> DirectHandle<HeapObject> {
        let mut return_rax = Label::new();
        // Finalize code - write the entry point code now we know how many registers
        // we need.
        self.masm.bind(self.entry_label.p());
        // Tell the system that we have a stack frame. Because the type is MANUAL, no
        // physical frame is generated.
        let _scope = rt::scoped(FrameScope::new(self.masm.p(), StackFrame::MANUAL));
        // Actually emit code to start a new stack frame. This pushes the frame type
        // marker into the stack slot at FRAME_TYPE_OFFSET.
        const { assert!(Self::FRAME_TYPE_OFFSET == -1 * SYSTEM_POINTER_SIZE) };
        self.masm.enter_frame(StackFrame::IRREGEXP);
        // The body has been fully emitted, so we know what it needs.
        // backtrack_stack_used() is true iff some op pushed, popped, or transferred
        // the backtrack stack pointer. Patterns that never do skip the setup of the
        // backtrack stack, the fail label, the teardown below, and the backup of the
        // two callee-saved registers for that stack.
        //
        // Skip the JS stack guard check for patterns whose register file fits within
        // the stack limit's guaranteed slack: allocating it then can never push the
        // stack past the point the check would catch, so the check is pure overhead
        // on every match. This is the same slack that lets optimized JS elide the
        // entry stack check for small leaf frames (see the static_assert and
        // CodeGenerator::should_apply_offset_to_stack_check).
        const { assert!(32 * SYSTEM_POINTER_SIZE <= STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES) };
        let needs_stack_check = self.num_registers > MAX_REGISTERS_WITHOUT_STACK_CHECK;
        // Only check_stack_guard_state and what follows it read the parameters from the
        // frame. Besides the check here, backtracking calls it.
        let calls_stack_guard = needs_stack_check || self.backtrack_stack_used();
        // Allocate all slots of the frame at once, and store only what is needed.
        let registers_size = self.num_registers.wrapping_mul(SYSTEM_POINTER_SIZE);
        self.masm.subq_ps::<Register, Immediate>(
            RSP,
            Immediate::new(FIXED_SLOTS_SIZE.wrapping_add(if needs_stack_check { 0 } else { registers_size })),
        );
        // GCC passes arguments in rdi, rsi, rdx, rcx, r8, r9 (and then on stack).
        Assembler::movq::<Operand, Register>(
            &self.masm,
            {
                rt::local!(v = Operand::construct(RBP, Self::REGISTER_OUTPUT_OFFSET));
                *v
            },
            R8,
        );
        if self.global() {
            Assembler::movq::<Operand, Register>(
                &self.masm,
                {
                    rt::local!(v = Operand::construct(RBP, Self::NUM_OUTPUT_REGISTERS_OFFSET));
                    *v
                },
                R9,
            );
        }
        if calls_stack_guard {
            Assembler::movq::<Operand, Register>(
                &self.masm,
                {
                    rt::local!(v = Operand::construct(RBP, Self::INPUT_STRING_OFFSET));
                    *v
                },
                C_ARG_REGS.p()[0],
            );
            Assembler::movq::<Operand, Register>(
                &self.masm,
                {
                    rt::local!(v = Operand::construct(RBP, Self::START_INDEX_OFFSET));
                    *v
                },
                C_ARG_REGS.p()[1],
            );
            Assembler::movq::<Operand, Register>(
                &self.masm,
                {
                    rt::local!(v = Operand::construct(RBP, Self::INPUT_START_OFFSET));
                    *v
                },
                C_ARG_REGS.p()[2],
            );
            Assembler::movq::<Operand, Register>(
                &self.masm,
                {
                    rt::local!(v = Operand::construct(RBP, Self::INPUT_END_OFFSET));
                    *v
                },
                C_ARG_REGS.p()[3],
            );
        }
        if self.global() {
            // Number of successful matches in a global regexp.
            Assembler::movq::<Operand, Immediate>(
                &self.masm,
                {
                    rt::local!(v = Operand::construct(RBP, Self::SUCCESSFUL_CAPTURES_OFFSET));
                    *v
                },
                Immediate::new(0),
            );
        }
        if self.backtrack_stack_used() {
            Assembler::movq::<Operand, Register>(
                &self.masm,
                {
                    rt::local!(v = Operand::construct(RBP, Self::BACKUP_RBX_OFFSET));
                    *v
                },
                RBX,
            );
            Assembler::movq::<Operand, Register>(
                &self.masm,
                {
                    rt::local!(v = Operand::construct(RBP, Self::BACKUP_R12_OFFSET));
                    *v
                },
                R12,
            );
            if self.has_backtrack_limit() {
                Assembler::movq::<Operand, Immediate>(
                    &self.masm,
                    {
                        rt::local!(v = Operand::construct(RBP, Self::BACKTRACK_COUNT_OFFSET));
                        *v
                    },
                    Immediate::new(0),
                );
            }
            self.masm.move_external_reference(
                Self::regexp_stack(),
                ExternalReference::address_of_regexp_stack_thread_local(self.isolate()),
            );
            // Initialize backtrack stack pointer. It must not be clobbered from here
            // on. Note the backtrack_stackpointer is callee-saved.
            self.load_regexp_stack_pointer_from_memory(Self::backtrack_stackpointer());
            // Store the regexp base pointer - we'll later restore it / write it to
            // memory when returning from this irregexp code object. Captured with an
            // empty stack (delta 0), before the fail label is pushed below, so the
            // teardown on exit and between global iterations restores to the same
            // point (regexp::StackScope verifies this delta is unchanged).
            self.push_regexp_base_pointer(Self::backtrack_stackpointer(), SCRATCH_REGISTER);
        }
        if needs_stack_check {
            // Check if we have space on the stack for registers.
            let mut stack_limit_hit = Label::new();
            let mut stack_ok = Label::new();
            let stack_limit = ExternalReference::address_of_jslimit(self.isolate());
            // Use rax as scratch here to keep the parameter registers (input_end is
            // r9 under the Windows ABI) live for the input position setup after
            // stack_ok.
            Assembler::movq::<Register, Register>(&self.masm, RAX, RSP);
            self.masm.move_external_reference(SCRATCH_REGISTER, stack_limit);
            self.masm.subq_ps::<Register, Operand>(RAX, {
                rt::local!(v = Operand::construct(SCRATCH_REGISTER, 0));
                *v
            });
            let extra_space_for_variables = Immediate::new(registers_size);
            // Handle it if the stack pointer is already below the stack limit.
            self.masm.j(Condition::BelowEqual, stack_limit_hit.p(), LabelDistance::Near);
            // Check if there is room for the variable number of registers above
            // the stack limit.
            Assembler::cmpq::<Register, Immediate>(&self.masm, RAX, extra_space_for_variables);
            self.masm.j(Condition::AboveEqual, stack_ok.p(), LabelDistance::Far);
            // Exit with OutOfMemory exception. There is not enough space on the stack
            // for our working registers.
            self.masm.move_(RAX, NativeRegExpMacroAssemblerResult::EXCEPTION as isize);
            self.masm.jmp(return_rax.p(), LabelDistance::Far);
            self.masm.bind(stack_limit_hit.p());
            self.masm.move_heap_object(
                Self::code_object_pointer(),
                self.masm.code_object(),
                RelocInfoMode::FULL_EMBEDDED_OBJECT,
            );
            // Without a backtrack stack, backtrack_stackpointer() was never
            // initialized above; storing it would corrupt the saved stack pointer
            // (regexp::StackScope verifies it is unchanged across the exec call).
            if self.backtrack_stack_used() {
                self.store_regexp_stack_pointer_to_memory(Self::backtrack_stackpointer());
            }
            // call_check_stack_guard_state preserves no registers beside rbp and rsp.
            self.call_check_stack_guard_state(extra_space_for_variables);
            self.masm.testq_register::<Register>(RAX, RAX);
            // If returned value is non-zero, we exit with the returned value as result.
            self.masm.j(Condition::NOT_ZERO, return_rax.p(), LabelDistance::Far);
            if self.backtrack_stack_used() {
                self.load_regexp_stack_pointer_from_memory(Self::backtrack_stackpointer());
            }
            // The stack guard call clobbered all registers. Reload the parameter
            // registers used below for the input position setup.
            Assembler::movq::<Register, Operand>(&self.masm, C_ARG_REGS.p()[1], {
                rt::local!(v = Operand::construct(RBP, Self::START_INDEX_OFFSET));
                *v
            });
            Assembler::movq::<Register, Operand>(&self.masm, C_ARG_REGS.p()[2], {
                rt::local!(v = Operand::construct(RBP, Self::INPUT_START_OFFSET));
                *v
            });
            Assembler::movq::<Register, Operand>(&self.masm, C_ARG_REGS.p()[3], {
                rt::local!(v = Operand::construct(RBP, Self::INPUT_END_OFFSET));
                *v
            });
            self.masm.bind(stack_ok.p());
            // Allocate space on stack for registers.
            self.masm.allocate_stack_space_i32(registers_size);
        }
        Assembler::movq::<Register, Register>(&self.masm, RAX, C_ARG_REGS.p()[1]);
        Assembler::movq::<Register, Register>(&self.masm, RSI, C_ARG_REGS.p()[3]);
        Assembler::movq::<Register, Register>(&self.masm, RDI, C_ARG_REGS.p()[2]);
        self.masm.subq_ps::<Register, Register>(RDI, RSI);
        if self.backtrack_stack_used() {
            // Backtracking needs the code object pointer. Initialize it here, ahead of
            // the flag-sensitive region below: Move may expand to more than a single
            // flag-neutral instruction.
            self.masm.move_heap_object(
                Self::code_object_pointer(),
                self.masm.code_object(),
                RelocInfoMode::FULL_EMBEDDED_OBJECT,
            );
        }
        // Set rax to the address of the char before the start of the string
        // (effectively string position -1). negq also sets ZF iff start_index == 0.
        // Only leaq and movq follow before the at-start branch consumes ZF, and both
        // are flag-neutral on x86-64, so the flag survives.
        self.masm.negq(RAX);
        self.masm.leaq(RAX, {
            rt::local!(
                v = Operand::construct_with_index(
                    RDI,
                    RAX,
                    self.char_size_scale_factor(),
                    self.char_size().wrapping_neg()
                )
            );
            *v
        });
        // Store this value in a local variable, for use when clearing
        // position registers.
        Assembler::movq::<Operand, Register>(
            &self.masm,
            {
                rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
                *v
            },
            RAX,
        );
        let mut start_regexp = Label::new(); // Execution restarts here for global regexps.
        if self.reads_initial_character() {
            let mut load_char = Label::new();
            let mut char_loaded = Label::new();
            // Load newline if index is at start, previous character otherwise.
            // ZF is still set from the negq of start_index above.
            self.masm.j(Condition::NOT_ZERO, load_char.p(), LabelDistance::Near);
            self.masm.move_(Self::current_character(), b'\n' as isize);
            self.masm.jmp(char_loaded.p(), LabelDistance::Near);
            // Global regexp restarts matching here.
            self.masm.bind(start_regexp.p());
            self.masm.bind(load_char.p());
            // Load previous char as initial value of current character register.
            self.load_current_character_unchecked(-1, 1);
            self.masm.bind(char_loaded.p());
        } else {
            self.masm.bind(start_regexp.p());
        }
        // Initialize on-stack registers.
        let num_initialized_registers = self.num_saved_registers.wrapping_sub(self.always_written_registers());
        if num_initialized_registers > 0 {
            // Fill saved registers with initial value = start offset - 1.
            // Fill in stack push order (high to low) to avoid touching an unwritten
            // guard page before the previous one, which is a problem on Windows.
            if num_initialized_registers > 8 {
                let mut start_offset = Self::REGISTER_ZERO_OFFSET
                    .wrapping_sub(self.always_written_registers().wrapping_mul(SYSTEM_POINTER_SIZE));
                let mut remaining = num_initialized_registers;
                // Emit individual stores for the remainder to align to 4.
                let mut i = remaining % 4;
                while i > 0 {
                    Assembler::movq::<Operand, Register>(
                        &self.masm,
                        {
                            rt::local!(v = Operand::construct(RBP, start_offset));
                            *v
                        },
                        RAX,
                    );
                    start_offset = start_offset.wrapping_sub(SYSTEM_POINTER_SIZE);
                    remaining = remaining.wrapping_sub(1);
                    i -= 1;
                }
                rt::dcheck!(remaining % 4 == 0);
                rt::dcheck!(remaining > 0);
                self.masm.move_(R9, start_offset as isize);
                let mut init_loop = Label::new();
                self.masm.bind(init_loop.p());
                Assembler::movq::<Operand, Register>(
                    &self.masm,
                    {
                        rt::local!(v = Operand::construct_with_index(RBP, R9, ScaleFactor::Times1, 0));
                        *v
                    },
                    RAX,
                );
                Assembler::movq::<Operand, Register>(
                    &self.masm,
                    {
                        rt::local!(
                            v = Operand::construct_with_index(RBP, R9, ScaleFactor::Times1, -SYSTEM_POINTER_SIZE)
                        );
                        *v
                    },
                    RAX,
                );
                Assembler::movq::<Operand, Register>(
                    &self.masm,
                    {
                        rt::local!(
                            v = Operand::construct_with_index(RBP, R9, ScaleFactor::Times1, -2 * SYSTEM_POINTER_SIZE)
                        );
                        *v
                    },
                    RAX,
                );
                Assembler::movq::<Operand, Register>(
                    &self.masm,
                    {
                        rt::local!(
                            v = Operand::construct_with_index(RBP, R9, ScaleFactor::Times1, -3 * SYSTEM_POINTER_SIZE)
                        );
                        *v
                    },
                    RAX,
                );
                self.masm.subq_ps::<Register, Immediate>(R9, Immediate::new(4 * SYSTEM_POINTER_SIZE));
                Assembler::cmpq::<Register, Immediate>(
                    &self.masm,
                    R9,
                    Immediate::new(start_offset.wrapping_sub(remaining.wrapping_mul(SYSTEM_POINTER_SIZE))),
                );
                self.masm.j(Condition::Greater, init_loop.p(), LabelDistance::Near);
            } else {
                // Unroll the loop.
                let mut i = self.always_written_registers();
                while i < self.num_saved_registers {
                    Assembler::movq::<Operand, Register>(&self.masm, self.register_location(i), RAX);
                    i += 1;
                }
            }
        }
        if self.backtrack_stack_used() && !self.fail_label().is_null() {
            // Push the fail label (see set_fail_label / prologue_pushes_fail_label).
            // Global matches re-enter here per iteration, each having restored the
            // stack to base via pop_regexp_base_pointer first, so it is refreshed.
            self.push_backtrack(self.fail_label());
        }
        self.masm.jmp(self.start_label.p(), LabelDistance::Far);
        // Exit code:
        if self.success_label.is_linked() {
            // Save captures when successful.
            self.masm.bind(self.success_label.p());
            if self.num_saved_registers > 0 {
                // copy captures to output
                Assembler::movq::<Register, Operand>(&self.masm, R9, {
                    rt::local!(v = Operand::construct(RBP, Self::REGISTER_OUTPUT_OFFSET));
                    *v
                });
                // Registers hold negative byte offsets from the end of the string.
                // "String start - 1" is such an offset too, so this is the length in
                // bytes.
                Assembler::movq::<Register, Operand>(&self.masm, RCX, {
                    rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
                    *v
                });
                self.masm.notq_register(RCX);
                if self.mode() == RegExpMacroAssembler::UC16 {
                    self.masm.decq(RCX);
                }
                for i in 0..self.num_saved_registers {
                    Assembler::movq::<Register, Operand>(&self.masm, RAX, self.register_location(i));
                    if i == 0 && self.global_with_zero_length_check() {
                        // Keep capture start in rdx for the zero-length check later.
                        Assembler::movq::<Register, Register>(&self.masm, RDX, RAX);
                    }
                    self.masm.addq::<Register, Register>(RAX, RCX); // Convert to index from start, not end.
                    if self.mode() == RegExpMacroAssembler::UC16 {
                        self.masm.sarq_register(RAX, Immediate::new(1)); // Convert byte index to character index.
                    }
                    self.masm.movl::<Operand, Register>(
                        {
                            rt::local!(v = Operand::construct(R9, i.wrapping_mul(INT_SIZE)));
                            *v
                        },
                        RAX,
                    );
                }
            }
            if self.global() {
                // Restart matching if the regular expression is flagged as global.
                // Increment success counter.
                self.masm.incq::<Operand>({
                    rt::local!(v = Operand::construct(RBP, Self::SUCCESSFUL_CAPTURES_OFFSET));
                    *v
                });
                // Capture results have been stored, so the number of remaining global
                // output registers is reduced by the number of stored captures.
                self.masm.movsxlq_operand(RCX, {
                    rt::local!(v = Operand::construct(RBP, Self::NUM_OUTPUT_REGISTERS_OFFSET));
                    *v
                });
                self.masm.subq_ps::<Register, Immediate>(RCX, Immediate::new(self.num_saved_registers));
                // Check whether we have enough room for another set of capture results.
                Assembler::cmpq::<Register, Immediate>(&self.masm, RCX, Immediate::new(self.num_saved_registers));
                self.masm.j(Condition::Less, self.exit_label.p(), LabelDistance::Far);
                Assembler::movq::<Operand, Register>(
                    &self.masm,
                    {
                        rt::local!(v = Operand::construct(RBP, Self::NUM_OUTPUT_REGISTERS_OFFSET));
                        *v
                    },
                    RCX,
                );
                // Advance the location for output.
                self.masm.addq::<Operand, Immediate>(
                    {
                        rt::local!(v = Operand::construct(RBP, Self::REGISTER_OUTPUT_OFFSET));
                        *v
                    },
                    Immediate::new(self.num_saved_registers.wrapping_mul(INT_SIZE)),
                );
                if self.backtrack_stack_used() {
                    // Restore the original regexp stack pointer value (effectively, pop the
                    // stored base pointer).
                    self.pop_regexp_base_pointer(Self::backtrack_stackpointer(), SCRATCH_REGISTER);
                }
                let mut reload_string_start_minus_one = Label::new();
                if self.global_with_zero_length_check() {
                    // Special case for zero-length matches.
                    // rdx: capture start index
                    Assembler::cmpq::<Register, Register>(&self.masm, RDI, RDX);
                    // Not a zero-length match, restart.
                    self.masm.j(Condition::NotEqual, reload_string_start_minus_one.p(), LabelDistance::Near);
                    // rdi (offset from the end) is zero if we already reached the end.
                    self.masm.testq_register::<Register>(RDI, RDI);
                    self.masm.j(Condition::ZERO, self.exit_label.p(), LabelDistance::Near);
                    // Advance current position after a zero-length match.
                    let mut advance = Label::new();
                    self.masm.bind(advance.p());
                    if self.mode() == RegExpMacroAssembler::UC16 {
                        self.masm.addq::<Register, Immediate>(RDI, Immediate::new(2));
                    } else {
                        self.masm.incq::<Register>(RDI);
                    }
                    if self.global_unicode() {
                        self.check_not_in_surrogate_pair(0, advance.p());
                    }
                }
                self.masm.bind(reload_string_start_minus_one.p());
                // Prepare rax to initialize registers with its value in the next run.
                // Must be immediately before the jump to avoid clobbering.
                Assembler::movq::<Register, Operand>(&self.masm, RAX, {
                    rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
                    *v
                });
                self.masm.jmp(start_regexp.p(), LabelDistance::Far);
            } else {
                self.masm.move_(RAX, NativeRegExpMacroAssemblerResult::SUCCESS as isize);
            }
        }
        self.masm.bind(self.exit_label.p());
        if self.global() {
            // Return the number of successful captures.
            Assembler::movq::<Register, Operand>(&self.masm, RAX, {
                rt::local!(v = Operand::construct(RBP, Self::SUCCESSFUL_CAPTURES_OFFSET));
                *v
            });
        }
        self.masm.bind(return_rax.p());
        if self.backtrack_stack_used() {
            // Restore the original regexp stack pointer value (effectively, pop the
            // stored base pointer).
            self.pop_regexp_base_pointer(Self::backtrack_stackpointer(), SCRATCH_REGISTER);
            // Restore callee save registers.
            Assembler::movq::<Register, Operand>(&self.masm, R12, {
                rt::local!(v = Operand::construct(RBP, Self::BACKUP_R12_OFFSET));
                *v
            });
            Assembler::movq::<Register, Operand>(&self.masm, RBX, {
                rt::local!(v = Operand::construct(RBP, Self::BACKUP_RBX_OFFSET));
                *v
            });
        }
        self.masm.leave_frame(StackFrame::IRREGEXP);
        Assembler::ret(&self.masm, 0);
        // Backtrack code (branch target for conditional backtracks).
        if self.backtrack_label.is_linked() {
            self.masm.bind(self.backtrack_label.p());
            if self.backtrack_stack_used() {
                self.emit_backtrack();
            } else {
                // Nothing was pushed, so the only possible backtrack target is the fail
                // label. Fail directly instead of popping a stack that was never set
                // up. Reached e.g. by the bounds check of a single character class like
                // /[abc]/.
                self.fail();
            }
        }
        let mut exit_with_exception = Label::new();
        // Preempt-code.
        if self.check_preempt_label.is_linked() {
            self.safe_call_target(self.check_preempt_label.p());
            // Only emit_backtrack() (which pops the backtrack stack) links this label,
            // so a linked preempt target implies the backtrack stack is live and its
            // pointer is initialized for the store/reload below.
            rt::dcheck!(RegExpMacroAssembler::backtrack_stack_used(self));
            rt::dcheck!(calls_stack_guard);
            self.masm.pushq(RDI);
            self.store_regexp_stack_pointer_to_memory(Self::backtrack_stackpointer());
            self.call_check_stack_guard_state(Immediate::new(0));
            self.masm.testq_register::<Register>(RAX, RAX);
            // If returning non-zero, we should end execution with the given
            // result as return value.
            self.masm.j(Condition::NOT_ZERO, return_rax.p(), LabelDistance::Far);
            // Restore registers.
            self.masm.move_heap_object(
                Self::code_object_pointer(),
                self.masm.code_object(),
                RelocInfoMode::FULL_EMBEDDED_OBJECT,
            );
            self.masm.popq(RDI);
            self.load_regexp_stack_pointer_from_memory(Self::backtrack_stackpointer());
            // String might have moved: Reload esi from frame.
            Assembler::movq::<Register, Operand>(&self.masm, RSI, {
                rt::local!(v = Operand::construct(RBP, Self::INPUT_END_OFFSET));
                *v
            });
            self.safe_return();
        }
        // Backtrack stack overflow code.
        if self.stack_overflow_label.is_linked() {
            self.safe_call_target(self.stack_overflow_label.p());
            // Reached if the backtrack-stack limit has been hit.

            self.push_caller_saved_registers();
            // Call grow_stack(isolate).

            self.store_regexp_stack_pointer_to_memory(Self::backtrack_stackpointer());
            self.masm.prepare_call_c_function(GET_CODE_NUM_ARGUMENTS);
            self.masm.load_address(C_ARG_REGS.p()[0], ExternalReference::isolate_address_with_isolate(self.isolate()));
            let grow_stack = ExternalReference::re_grow_stack();
            self.call_c_function_from_irregexp_code(grow_stack, GET_CODE_NUM_ARGUMENTS);
            // If nullptr is returned, we have failed to grow the stack, and must exit
            // with a stack-overflow exception.
            self.masm.testq_register::<Register>(RAX, RAX);
            self.masm.j(Condition::Equal, exit_with_exception.p(), LabelDistance::Far);
            self.pop_caller_saved_registers();
            // Otherwise use return value as new stack pointer.
            Assembler::movq::<Register, Register>(&self.masm, Self::backtrack_stackpointer(), RAX);
            // Restore saved registers and continue.
            self.masm.move_heap_object(
                Self::code_object_pointer(),
                self.masm.code_object(),
                RelocInfoMode::FULL_EMBEDDED_OBJECT,
            );
            self.safe_return();
        }
        if exit_with_exception.is_linked() {
            // If any of the code above needed to exit with an exception.
            self.masm.bind(exit_with_exception.p());
            // Exit with Result EXCEPTION(-1) to signal thrown exception.
            self.masm.move_(RAX, NativeRegExpMacroAssemblerResult::EXCEPTION as isize);
            self.masm.jmp(return_rax.p(), LabelDistance::Far);
        }
        if self.fallback_label.is_linked() {
            self.masm.bind(self.fallback_label.p());
            self.masm.move_(RAX, NativeRegExpMacroAssemblerResult::FALLBACK_TO_EXPERIMENTAL as isize);
            self.masm.jmp(return_rax.p(), LabelDistance::Far);
        }
        self.fixup_code_relative_positions();
        let mut code_desc = CodeDesc::new();
        let isolate = self.isolate();
        self.masm.get_code_isolate(isolate, code_desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, code_desc.p(), CodeKind::REGEXP));
            <DirectHandle<Code>>::from_handle(
                t.set_self_reference(Handle::from_handle(self.masm.code_object()))
                    .set_empty_source_position_table()
                    .build(),
            )
        };
        self.log_code(isolate, code, re_data, flags);
        cast::<HeapObject, Code, _, _>(code)
    }
}

/// The body has been fully emitted, so we know what it needs.
/// backtrack_stack_used() is true iff some op pushed, popped, or transferred
/// the backtrack stack pointer. Patterns that never do skip the setup of the
/// backtrack stack, the fail label, the teardown below, and the backup of the
/// two callee-saved registers for that stack.
///
/// Skip the JS stack guard check for patterns whose register file fits within
/// the stack limit's guaranteed slack: allocating it then can never push the
/// stack past the point the check would catch, so the check is pure overhead
/// on every match. This is the same slack that lets optimized JS elide the
/// entry stack check for small leaf frames (see the static_assert and
/// CodeGenerator::should_apply_offset_to_stack_check).
pub const MAX_REGISTERS_WITHOUT_STACK_CHECK: i32 = 32;

pub const FIXED_SLOTS_SIZE: i32 =
    RegExpMacroAssemblerX64::FRAME_TYPE_OFFSET - (RegExpMacroAssemblerX64::REGISTER_ZERO_OFFSET + SYSTEM_POINTER_SIZE);

pub const GET_CODE_NUM_ARGUMENTS: i32 = 1;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn go_to(&self, to: Ptr<Label>) {
        self.masm.jmp(if !to.is_null() { to } else { self.backtrack_label.p() }, LabelDistance::Far);
    }

    pub unsafe fn if_register_ge(&self, reg: i32, comparand: i32, if_ge: Ptr<Label>) {
        Assembler::cmpq::<Operand, Immediate>(&self.masm, self.register_location(reg), Immediate::new(comparand));
        self.branch_or_backtrack(Condition::GreaterEqual, if_ge);
    }

    pub unsafe fn if_register_lt(&self, reg: i32, comparand: i32, if_lt: Ptr<Label>) {
        Assembler::cmpq::<Operand, Immediate>(&self.masm, self.register_location(reg), Immediate::new(comparand));
        self.branch_or_backtrack(Condition::Less, if_lt);
    }

    pub unsafe fn if_register_eq_pos(&self, reg: i32, if_eq: Ptr<Label>) {
        Assembler::cmpq::<Register, Operand>(&self.masm, RDI, self.register_location(reg));
        self.branch_or_backtrack(Condition::Equal, if_eq);
    }

    pub unsafe fn implementation(&self) -> IrregexpImplementation { IrregexpImplementation::X64Implementation }

    pub unsafe fn pop_current_position(&self) { self.pop(RDI); }

    pub unsafe fn pop_register(&self, register_index: i32) {
        self.pop(RAX);
        Assembler::movq::<Operand, Register>(&self.masm, self.register_location(register_index), RAX);
    }

    pub unsafe fn push_backtrack(&self, label: Ptr<Label>) {
        self.push_label(label);
        self.check_stack_limit();
    }

    pub unsafe fn push_current_position(&self) {
        self.push(RDI);
        self.check_stack_limit();
    }

    pub unsafe fn push_register(&self, register_index: i32, check_stack_limit: StackCheckFlag) {
        Assembler::movq::<Register, Operand>(&self.masm, RAX, self.register_location(register_index));
        self.push(RAX);
        if matches!(check_stack_limit, StackCheckFlag::CheckStackLimit) {
            self.check_stack_limit();
        } else if FlagValues::SLOW_DEBUG_CODE.to_value() {
            self.assert_above_stack_limit_minus_slack();
        }
    }

    pub unsafe fn read_current_position_from_register(&self, reg: i32) {
        Assembler::movq::<Register, Operand>(&self.masm, RDI, self.register_location(reg));
    }

    #[inline]
    pub unsafe fn read_position_from_register(&self, dst: Register, reg: i32) {
        Assembler::movq::<Register, Operand>(&self.masm, dst, self.register_location(reg));
    }

    /// Preserves a position-independent representation of the stack pointer in reg:
    /// reg = top - sp.
    pub unsafe fn write_stack_pointer_to_register(&self, reg: i32) {
        self.set_backtrack_stack_used();
        Assembler::movq::<Register, Operand>(&self.masm, RAX, {
            rt::local!(v = Operand::construct(Self::regexp_stack(), Stack::MEMORY_TOP_OFFSET));
            *v
        });
        self.masm.subq_ps::<Register, Register>(RAX, Self::backtrack_stackpointer());
        Assembler::movq::<Operand, Register>(&self.masm, self.register_location(reg), RAX);
    }

    pub unsafe fn read_stack_pointer_from_register(&self, reg: i32) {
        self.set_backtrack_stack_used();
        Assembler::movq::<Register, Operand>(&self.masm, Self::backtrack_stackpointer(), {
            rt::local!(v = Operand::construct(Self::regexp_stack(), Stack::MEMORY_TOP_OFFSET));
            *v
        });
        self.masm.subq_ps::<Register, Operand>(Self::backtrack_stackpointer(), self.register_location(reg));
    }

    pub unsafe fn set_current_position_from_end(&self, by: i32) {
        let mut after_position = Label::new();
        self.masm.cmpq(RDI, by.wrapping_neg().wrapping_mul(self.char_size()));
        self.masm.j(Condition::GreaterEqual, after_position.p(), LabelDistance::Near);
        self.masm.move_(RDI, by.wrapping_neg().wrapping_mul(self.char_size()) as isize);
        // On RegExp code entry (where this operation is used), the character before
        // the current position is expected to be already loaded.
        // We have advanced the position, so it's safe to read backwards.
        self.load_current_character_unchecked(-1, 1);
        self.masm.bind(after_position.p());
    }

    pub unsafe fn set_register(&self, register_index: i32, to: i32) {
        rt::dcheck!(register_index >= self.num_saved_registers); // Reserved for positions!
        Assembler::movq::<Operand, Immediate>(&self.masm, self.register_location(register_index), Immediate::new(to));
    }

    pub unsafe fn succeed(&self) -> bool {
        self.masm.jmp(self.success_label.p(), LabelDistance::Far);
        self.global()
    }

    pub unsafe fn write_current_position_to_register(&self, reg: i32, cp_offset: i32) {
        if cp_offset == 0 {
            Assembler::movq::<Operand, Register>(&self.masm, self.register_location(reg), RDI);
        } else {
            self.masm.leaq(RAX, {
                rt::local!(v = Operand::construct(RDI, cp_offset.wrapping_mul(self.char_size())));
                *v
            });
            Assembler::movq::<Operand, Register>(&self.masm, self.register_location(reg), RAX);
        }
    }

    pub unsafe fn clear_registers(&self, reg_from: i32, reg_to: i32) {
        rt::dcheck!(reg_from <= reg_to);
        Assembler::movq::<Register, Operand>(&self.masm, RAX, {
            rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
            *v
        });
        let mut reg = reg_from;
        while reg <= reg_to {
            Assembler::movq::<Operand, Register>(&self.masm, self.register_location(reg), RAX);
            reg = reg.wrapping_add(1);
        }
    }

    // Private methods:

    pub unsafe fn call_check_stack_guard_state(&self, extra_space: Immediate) {
        // This function call preserves no register values. Caller should
        // store anything volatile in a C call or overwritten by this function.
        self.masm.prepare_call_c_function(CALL_CHECK_STACK_GUARD_STATE_NUM_ARGUMENTS);
        // Fourth argument: Extra space for variables.
        // DCHECK_EQ(rcx, C_ARG_REGS[3]);
        Assembler::movq::<Register, Immediate>(&self.masm, C_ARG_REGS.p()[3], extra_space);
        // Third argument: RegExp code frame pointer.
        // DCHECK_EQ(rdx, C_ARG_REGS[2]);
        Assembler::movq::<Register, Register>(&self.masm, C_ARG_REGS.p()[2], RBP);
        // Second argument: InstructionStream of self.
        // DCHECK_EQ(rsi, C_ARG_REGS[1]);
        Assembler::movq::<Register, Register>(&self.masm, C_ARG_REGS.p()[1], Self::code_object_pointer());
        // First argument: Next address on the stack (will be address of
        // return address).
        // DCHECK_EQ(rdi, C_ARG_REGS[0]);
        self.masm.leaq(C_ARG_REGS.p()[0], {
            rt::local!(v = Operand::construct(RSP, -SYSTEM_POINTER_SIZE));
            *v
        });
        let stack_check = ExternalReference::re_check_stack_guard_state();
        self.call_c_function_from_irregexp_code(stack_check, CALL_CHECK_STACK_GUARD_STATE_NUM_ARGUMENTS);
    }
}

/// This function call preserves no register values. Caller should
/// store anything volatile in a C call or overwritten by this function.
pub const CALL_CHECK_STACK_GUARD_STATE_NUM_ARGUMENTS: i32 = 4;

/// Helper function for reading a value out of a stack frame.
pub unsafe fn frame_entry_i32(re_frame: usize, frame_offset: i32) -> Ptr<i32> {
    memory::<i32>(re_frame.wrapping_add(frame_offset as usize))
}

pub unsafe fn frame_entry_isolate(re_frame: usize, frame_offset: i32) -> Ptr<Ptr<Isolate>> {
    memory::<i32>(re_frame.wrapping_add(frame_offset as usize)).cast()
}

pub unsafe fn frame_entry_address<T: Copy>(re_frame: usize, frame_offset: i32) -> Ptr<T> {
    Ptr::new(re_frame.wrapping_add(frame_offset as usize) as *mut T)
}

impl RegExpMacroAssemblerX64 {
    /// Called from RegExp if the stack-guard is triggered.
    /// If the code object is relocated, the return address is fixed before
    /// returning.
    /// {raw_code} is an Address because this is called via ExternalReference.
    pub unsafe fn check_stack_guard_state(
        return_address: Ptr<usize>,
        raw_code: usize,
        re_frame: usize,
        extra_space: usize,
    ) -> i32 {
        let re_code = sbx_cast::<InstructionStream, _, CastTraitsInstructionStream>(trusted_cast::<
            TrustedObject,
            Object,
            _,
            Tagged<TrustedObject>,
        >(
            TaggedObject::with_usize(raw_code),
        ));
        NativeRegExpMacroAssembler::check_stack_guard_state(
            *frame_entry_isolate(re_frame, Self::ISOLATE_OFFSET),
            *frame_entry_i32(re_frame, Self::START_INDEX_OFFSET),
            RegExpCallOrigin::from_raw(*frame_entry_i32(re_frame, Self::DIRECT_CALL_OFFSET)),
            return_address,
            re_code,
            frame_entry_address::<usize>(re_frame, Self::INPUT_STRING_OFFSET),
            frame_entry_address::<Ptr<u8>>(re_frame, Self::INPUT_START_OFFSET),
            frame_entry_address::<Ptr<u8>>(re_frame, Self::INPUT_END_OFFSET),
            extra_space,
        )
    }

    /// The rbp-relative location of a regexp register.
    pub unsafe fn register_location(&self, register_index: i32) -> Operand {
        rt::dcheck!(register_index < 1 << 30);
        if self.num_registers <= register_index {
            self.m().num_registers = register_index.wrapping_add(1);
        }
        rt::local!(
            v = Operand::construct(
                RBP,
                Self::REGISTER_ZERO_OFFSET.wrapping_sub(register_index.wrapping_mul(SYSTEM_POINTER_SIZE))
            )
        );
        *v
    }

    /// Checks whether the given offset from the current position is before
    /// the end of the string.
    pub unsafe fn check_position(&self, cp_offset: i32, on_outside_input: Ptr<Label>) {
        if cp_offset >= 0 {
            self.masm.cmp(RDI, (-cp_offset).wrapping_mul(self.char_size()));
            self.branch_or_backtrack(Condition::GreaterEqual, on_outside_input);
        } else {
            self.masm.leaq(RAX, {
                rt::local!(v = Operand::construct(RDI, cp_offset.wrapping_mul(self.char_size())));
                *v
            });
            Assembler::cmpq::<Register, Operand>(&self.masm, RAX, {
                rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
                *v
            });
            self.branch_or_backtrack(Condition::LessEqual, on_outside_input);
        }
    }

    /// Equivalent to a conditional branch to the label, unless the label
    /// is nullptr, in which case it is a conditional Backtrack.
    pub unsafe fn branch_or_backtrack(&self, condition: Condition, to: Ptr<Label>) {
        self.masm.j(condition, if !to.is_null() { to } else { self.backtrack_label.p() }, LabelDistance::Far);
    }

    /// Call and return internally in the generated code in a way that
    /// is GC-safe (i.e., doesn't leave absolute code addresses on the stack)
    #[inline]
    pub unsafe fn safe_call(&self, to: Ptr<Label>) { Assembler::call(&self.masm, to); }

    #[inline]
    pub unsafe fn safe_call_target(&self, label: Ptr<Label>) {
        self.masm.bind(label);
        self.masm.subq_ps::<Operand, Register>(
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            Self::code_object_pointer(),
        );
    }

    #[inline]
    pub unsafe fn safe_return(&self) {
        self.masm.addq::<Operand, Register>(
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            Self::code_object_pointer(),
        );
        Assembler::ret(&self.masm, 0);
    }

    /// Pushes the value of a register on the backtrack stack. Decrements the
    /// backtrack_stackpointer by a word size and stores the register's value
    /// there.
    #[inline]
    pub unsafe fn push(&self, source: Register) {
        // DCHECK(source != backtrack_stackpointer());
        self.set_backtrack_stack_used();
        // Notice: This updates flags, unlike normal Push.
        self.masm.subq_ps::<Register, Immediate>(Self::backtrack_stackpointer(), Immediate::new(INT_SIZE));
        self.masm.movl::<Operand, Register>(
            {
                rt::local!(v = Operand::construct(Self::backtrack_stackpointer(), 0));
                *v
            },
            source,
        );
    }

    pub unsafe fn fixup_code_relative_positions(&self) {
        for position in
            rt::values(self.code_relative_fixup_positions.begin_mut(), self.code_relative_fixup_positions.end_mut())
        {
            // The position succeeds a relative label offset from position.
            // Patch the relative offset to be relative to the InstructionStream object
            // pointer instead.
            let patch_position = position.wrapping_sub(INT_SIZE);
            let offset = self.masm.long_at(patch_position) as i32;
            self.masm.long_at_put(
                patch_position,
                offset
                    .wrapping_add(position)
                    .wrapping_add(InstructionStream::HEADER_SIZE as i32)
                    .wrapping_sub(HEAP_OBJECT_TAG) as u32,
            );
        }
        self.code_relative_fixup_positions.clear();
    }

    /// Pushes the InstructionStream object relative offset of a label on the
    /// backtrack stack (i.e., a backtrack target). Decrements the
    /// backtrace_stackpointer by a word size and stores the value there.
    #[inline]
    pub unsafe fn push_label(&self, backtrack_target: Ptr<Label>) {
        self.set_backtrack_stack_used();
        self.masm.subq_ps::<Register, Immediate>(Self::backtrack_stackpointer(), Immediate::new(INT_SIZE));
        self.masm.movl_operand(
            {
                rt::local!(v = Operand::construct(Self::backtrack_stackpointer(), 0));
                *v
            },
            backtrack_target,
        );
        self.mark_position_for_code_relative_fixup();
    }

    /// Pops a value from the backtrack stack. Reads the word at the
    /// backtrack_stackpointer and increments it by a word size.
    #[inline]
    pub unsafe fn pop(&self, target: Register) {
        // DCHECK(target != backtrack_stackpointer());
        self.set_backtrack_stack_used();
        self.masm.movsxlq_operand(target, {
            rt::local!(v = Operand::construct(Self::backtrack_stackpointer(), 0));
            *v
        });
        // Notice: This updates flags, unlike normal Pop.
        self.masm.addq::<Register, Immediate>(Self::backtrack_stackpointer(), Immediate::new(INT_SIZE));
    }

    /// Drops the top value from the backtrack stack without reading it.
    /// Increments the backtrack_stackpointer by a word size.
    #[inline]
    pub unsafe fn drop_(&self) {
        self.set_backtrack_stack_used();
        self.masm.addq::<Register, Immediate>(Self::backtrack_stackpointer(), Immediate::new(INT_SIZE));
    }

    /// Check whether preemption has been requested.
    pub unsafe fn check_preemption(&self) {
        // Check for preemption.
        let mut no_preempt = Label::new();
        let stack_limit = ExternalReference::address_of_jslimit(self.isolate());
        self.masm.load_rax(stack_limit);
        Assembler::cmpq::<Register, Register>(&self.masm, RSP, RAX);
        self.masm.j(Condition::Above, no_preempt.p(), LabelDistance::Near);
        self.safe_call(self.check_preempt_label.p());
        self.masm.bind(no_preempt.p());
    }

    /// Check whether we are exceeding the stack limit on the backtrack stack.
    pub unsafe fn check_stack_limit(&self) {
        rt::dcheck!(RegExpMacroAssembler::backtrack_stack_used(self));
        let mut no_stack_overflow = Label::new();
        Assembler::cmpq::<Register, Operand>(&self.masm, Self::backtrack_stackpointer(), {
            rt::local!(v = Operand::construct(Self::regexp_stack(), Stack::LIMIT_OFFSET));
            *v
        });
        self.masm.j(Condition::Above, no_stack_overflow.p(), LabelDistance::Near);
        self.safe_call(self.stack_overflow_label.p());
        self.masm.bind(no_stack_overflow.p());
    }

    pub unsafe fn assert_above_stack_limit_minus_slack(&self) {
        rt::dcheck!(RegExpMacroAssembler::backtrack_stack_used(self));
        // DCHECK(v8_flags.slow_debug_code);
        let mut no_stack_overflow = Label::new();
        Assembler::movq::<Register, Operand>(&self.masm, RAX, {
            rt::local!(v = Operand::construct(Self::regexp_stack(), Stack::LIMIT_OFFSET));
            *v
        });
        self.masm.subq_ps::<Register, Immediate>(RAX, Immediate::new(Stack::STACK_LIMIT_SLACK_SIZE));
        Assembler::cmpq::<Register, Register>(&self.masm, Self::backtrack_stackpointer(), RAX);
        self.masm.j(Condition::Above, no_stack_overflow.p(), LabelDistance::Near);
        self.masm.int3();
        self.masm.bind(no_stack_overflow.p());
    }

    pub unsafe fn load_current_character_unchecked(&self, cp_offset: i32, characters: i32) {
        if self.mode() == RegExpMacroAssembler::LATIN1 {
            if characters == 4 {
                self.masm.movl::<Register, Operand>(Self::current_character(), {
                    rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::Times1, cp_offset));
                    *v
                });
            } else if characters == 2 {
                self.masm.movzxwl(Self::current_character(), {
                    rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::Times1, cp_offset));
                    *v
                });
            } else {
                rt::dcheck!(1 == characters);
                self.masm.movzxbl::<Operand>(Self::current_character(), {
                    rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::Times1, cp_offset));
                    *v
                });
            }
        } else if characters == 2 {
            self.masm.movl::<Register, Operand>(Self::current_character(), {
                rt::local!(
                    v = Operand::construct_with_index(
                        RSI,
                        RDI,
                        ScaleFactor::Times1,
                        cp_offset.wrapping_mul(size_of::<u16>() as i32)
                    )
                );
                *v
            });
        } else {
            rt::dcheck!(1 == characters);
            self.masm.movzxwl(Self::current_character(), {
                rt::local!(
                    v = Operand::construct_with_index(
                        RSI,
                        RDI,
                        ScaleFactor::Times1,
                        cp_offset.wrapping_mul(size_of::<u16>() as i32)
                    )
                );
                *v
            });
        }
    }
}
