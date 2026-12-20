// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/x64/regexp-macro-assembler-x64.cc, src/regexp/x64/regexp-macro-assembler-x64.h

use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_633_VALUE, source_location};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::base::functional::function_ref::FunctionRef_11;
use crate::src::base::logging::unreachable;
use crate::src::base::memory::memory;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::ConstVector;
use crate::src::codegen::assembler::{AssemblerBase, CpuFeatureScope, new_assembler_buffer};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::macro_assembler::{
    AllowExternalCallThatCantCauseGC, FrameScope, NoRootArrayScope, SetIsolateDataSlots,
};
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::SharedMacroAssemblerBase;
use crate::src::codegen::x64::assembler_x64::{Assembler, Condition, Immediate, Operand, ScaleFactor};
use crate::src::codegen::x64::macro_assembler_x64::{MacroAssembler, field_operand, field_operand_register};
use crate::src::codegen::x64::register_x64::{
    C_ARG_REGS, R10, R11, R12, R8, R9, RAX, RBP, RBX, RCX, RDI, RDX, RSI, RSP, Register, SCRATCH_REGISTER, XMM0, XMM1,
    XMM10, XMM11, XMM2, XMM3, XMM4, XMM5, XMM6, XMM7, XMM8, XMM9, XMMRegister, reassign_register,
};
use crate::src::common::globals::{INT_SIZE, STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES, SYSTEM_POINTER_SIZE};
use crate::src::compiler::turboshaft::wasm_wrappers::Call;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle};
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
    IrregexpImplementation, NativeRegExpMacroAssembler, NativeRegExpMacroAssemblerResult, RegExpMacroAssembler,
    RegExpMacroAssemblerGlobalMode, RegExpMacroAssemblerMode, SkipUntilOneOfMasked3Args, StackCheckFlag,
};
use crate::src::regexp::regexp_stack::Stack;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::src::zone::zone_list::ZoneList;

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
    pub code_relative_fixup_positions: ZoneVector<i32>,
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
const _: () = assert!(RegExpMacroAssemblerX64::FRAME_TYPE_OFFSET == CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET);

impl RegExpMacroAssemblerX64 {
    #[inline]
    pub unsafe fn prologue_pushes_fail_label(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn record_comment(this: *mut Self, comment: basic_string_view<i8, CharTraitsI8>) {
        AssemblerBase::record_comment(
            &raw mut (*this).masm.base.base.base.base.base,
            comment,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_633_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn masm(this: *mut Self) -> *mut MacroAssembler { &raw mut (*this).masm }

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
    pub unsafe fn char_size_scale_factor(this: *mut Self) -> ScaleFactor {
        match RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) {
            RegExpMacroAssembler::LATIN1 => return ScaleFactor::times_1,
            RegExpMacroAssembler::UC16 => return ScaleFactor::times_2,
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn mark_position_for_code_relative_fixup(this: *mut Self) {
        ZoneVector::<i32>::push_back_move(
            &raw mut (*this).code_relative_fixup_positions,
            &mut AssemblerBase::pc_offset(&raw const (*this).masm.base.base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        MacroAssemblerBase::isolate(&raw const (*this).masm.base.base.base)
    }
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
    pub emit_table_switch_table: unsafe fn(*mut RegExpMacroAssemblerX64, *mut Label, ConstVector<*mut Label>),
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
    pub record_comment: unsafe fn(*mut RegExpMacroAssemblerX64, basic_string_view<i8, CharTraitsI8>),
    pub masm: unsafe fn(*mut RegExpMacroAssemblerX64) -> *mut MacroAssembler,
    pub implementation: unsafe fn(*mut RegExpMacroAssemblerX64) -> u32,
    pub set_backtrack_limit: unsafe fn(*mut RegExpMacroAssemblerX64, u32),
    pub set_can_fallback: unsafe fn(*mut RegExpMacroAssemblerX64, bool),
    pub set_fail_label: unsafe fn(*mut RegExpMacroAssemblerX64, *mut Label),
    pub prologue_pushes_fail_label: unsafe fn(*const RegExpMacroAssemblerX64) -> bool,
    pub set_global_mode: unsafe fn(*mut RegExpMacroAssemblerX64, u32),
    pub load_current_character_unchecked: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32),
}

impl rt::Destroy for RegExpMacroAssemblerX64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpMacroAssemblerX64) { RegExpMacroAssemblerX64::destroy(this) }
}

pub static REGEXP_MACRO_ASSEMBLER_X64_VTABLE: rt::Const<(rt::VTable<RegExpMacroAssemblerX64Vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpMacroAssemblerX64Vtable {
            destroy: RegExpMacroAssemblerX64::destroy,
            delete: |p0| unsafe {
                RegExpMacroAssemblerX64::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_code: |p0, p1, p2| unsafe {
                RegExpMacroAssemblerX64::get_code(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            aborted_code_generation: |p0| unsafe {
                RegExpMacroAssembler::aborted_code_generation(p0 as *mut RegExpMacroAssembler)
            },
            advance_current_position: RegExpMacroAssemblerX64::advance_current_position,
            advance_register: RegExpMacroAssemblerX64::advance_register,
            backtrack: RegExpMacroAssemblerX64::backtrack,
            bind: RegExpMacroAssemblerX64::bind,
            check_character: RegExpMacroAssemblerX64::check_character,
            check_character_after_and: RegExpMacroAssemblerX64::check_character_after_and,
            check_character_gt: RegExpMacroAssemblerX64::check_character_gt,
            check_character_lt: RegExpMacroAssemblerX64::check_character_lt,
            check_fixed_length_loop: RegExpMacroAssemblerX64::check_fixed_length_loop,
            check_at_start: RegExpMacroAssemblerX64::check_at_start,
            check_not_at_start: RegExpMacroAssemblerX64::check_not_at_start,
            check_not_back_reference: RegExpMacroAssemblerX64::check_not_back_reference,
            check_not_back_reference_ignore_case: RegExpMacroAssemblerX64::check_not_back_reference_ignore_case,
            check_not_character: RegExpMacroAssemblerX64::check_not_character,
            check_not_character_after_and: RegExpMacroAssemblerX64::check_not_character_after_and,
            check_not_character_after_minus_and: RegExpMacroAssemblerX64::check_not_character_after_minus_and,
            check_character_in_range: RegExpMacroAssemblerX64::check_character_in_range,
            check_character_not_in_range: RegExpMacroAssemblerX64::check_character_not_in_range,
            check_character_in_range_array: RegExpMacroAssemblerX64::check_character_in_range_array,
            check_character_not_in_range_array: RegExpMacroAssemblerX64::check_character_not_in_range_array,
            check_bit_in_table: |p0, p1, p2| unsafe {
                RegExpMacroAssemblerX64::check_bit_in_table(p0, rt::same_bytes(p1), p2)
            },
            skip_until_bit_in_table: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssemblerX64::skip_until_bit_in_table(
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
            skip_until_bit_in_table_use_simd: RegExpMacroAssemblerX64::skip_until_bit_in_table_use_simd,
            skip_until_char_and: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::skip_until_char_and(p0 as *mut RegExpMacroAssembler, p1, p2, p3, p4, p5, p6, p7)
            },
            skip_until_char_and_use_simd: RegExpMacroAssemblerX64::skip_until_char_and_use_simd,
            skip_until_char_and_simd: RegExpMacroAssemblerX64::skip_until_char_and_simd,
            skip_until_char: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                RegExpMacroAssembler::skip_until_char(p0 as *mut RegExpMacroAssembler, p1, p2, p3, p4, p5, p6)
            },
            skip_until_char_use_simd: RegExpMacroAssemblerX64::skip_until_char_use_simd,
            skip_until_char_simd: RegExpMacroAssemblerX64::skip_until_char_simd,
            skip_until_char_or_char: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::skip_until_char_or_char(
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
            skip_until_char_or_char_use_simd: RegExpMacroAssemblerX64::skip_until_char_or_char_use_simd,
            skip_until_char_or_char_simd: RegExpMacroAssemblerX64::skip_until_char_or_char_simd,
            skip_until_gt_or_not_bit_in_table: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::skip_until_gt_or_not_bit_in_table(
                    p0 as *mut RegExpMacroAssembler,
                    p1,
                    p2,
                    p3,
                    rt::same_bytes(p4),
                    p5,
                    p6,
                    p7,
                )
            },
            skip_until_one_of_masked: RegExpMacroAssemblerX64::skip_until_one_of_masked,
            skip_until_one_of_masked3_use_simd: RegExpMacroAssemblerX64::skip_until_one_of_masked3_use_simd,
            skip_until_one_of_masked3: RegExpMacroAssemblerX64::skip_until_one_of_masked3,
            can_table_switch_on_bits: RegExpMacroAssemblerX64::can_table_switch_on_bits,
            table_switch_on_bits: RegExpMacroAssemblerX64::table_switch_on_bits,
            emit_table_switch_table: RegExpMacroAssemblerX64::emit_table_switch_table,
            check_position: RegExpMacroAssemblerX64::check_position,
            check_special_class_ranges: RegExpMacroAssemblerX64::check_special_class_ranges,
            bind_jump_target: RegExpMacroAssemblerX64::bind_jump_target,
            fail: RegExpMacroAssemblerX64::fail,
            go_to: RegExpMacroAssemblerX64::go_to,
            if_register_ge: RegExpMacroAssemblerX64::if_register_ge,
            if_register_lt: RegExpMacroAssemblerX64::if_register_lt,
            if_register_eq_pos: RegExpMacroAssemblerX64::if_register_eq_pos,
            load_current_character_impl: |p0, p1, p2, p3, p4, p5| unsafe {
                NativeRegExpMacroAssembler::load_current_character_impl(
                    p0 as *mut NativeRegExpMacroAssembler,
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                )
            },
            pop_current_position: RegExpMacroAssemblerX64::pop_current_position,
            pop_register: RegExpMacroAssemblerX64::pop_register,
            push_backtrack: RegExpMacroAssemblerX64::push_backtrack,
            push_current_position: RegExpMacroAssemblerX64::push_current_position,
            push_register: |p0, p1, p2| unsafe {
                RegExpMacroAssemblerX64::push_register(p0, p1, StackCheckFlag::stack_check_flag(p2))
            },
            read_current_position_from_register: RegExpMacroAssemblerX64::read_current_position_from_register,
            read_stack_pointer_from_register: RegExpMacroAssemblerX64::read_stack_pointer_from_register,
            set_current_position_from_end: RegExpMacroAssemblerX64::set_current_position_from_end,
            set_register: RegExpMacroAssemblerX64::set_register,
            succeed: RegExpMacroAssemblerX64::succeed,
            write_current_position_to_register: RegExpMacroAssemblerX64::write_current_position_to_register,
            clear_registers: RegExpMacroAssemblerX64::clear_registers,
            write_stack_pointer_to_register: RegExpMacroAssemblerX64::write_stack_pointer_to_register,
            record_comment: RegExpMacroAssemblerX64::record_comment,
            masm: RegExpMacroAssemblerX64::masm,
            implementation: |p0| unsafe { RegExpMacroAssemblerX64::implementation(p0) as u32 },
            set_backtrack_limit: |p0, p1| unsafe {
                RegExpMacroAssembler::set_backtrack_limit(p0 as *mut RegExpMacroAssembler, p1)
            },
            set_can_fallback: |p0, p1| unsafe {
                RegExpMacroAssembler::set_can_fallback(p0 as *mut RegExpMacroAssembler, p1)
            },
            set_fail_label: |p0, p1| unsafe {
                RegExpMacroAssembler::set_fail_label(p0 as *mut RegExpMacroAssembler, p1)
            },
            prologue_pushes_fail_label: RegExpMacroAssemblerX64::prologue_pushes_fail_label,
            set_global_mode: |p0, p1| unsafe {
                RegExpMacroAssembler::set_global_mode(
                    p0 as *mut RegExpMacroAssembler,
                    RegExpMacroAssemblerGlobalMode::global_mode(p1),
                )
            },
            load_current_character_unchecked: RegExpMacroAssemblerX64::load_current_character_unchecked,
        },
    },));

impl RegExpMacroAssemblerX64 {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        mode: RegExpMacroAssemblerMode,
        registers_to_save: i32,
    ) {
        NativeRegExpMacroAssembler::construct(this as *mut NativeRegExpMacroAssembler, isolate, zone, mode);
        (*this).base.base.vptr = &raw const REGEXP_MACRO_ASSEMBLER_X64_VTABLE.0.0.slots as *const rt::Table;
        MacroAssembler::construct(
            &raw mut (*this).masm,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
            new_assembler_buffer(Self::REGEXP_CODE_SIZE),
        );
        (*this).no_root_array_scope = NoRootArrayScope::new(&raw mut (*this).masm);
        (*this).code_relative_fixup_positions = ZoneVector::<i32>::new(zone);
        (*this).num_registers = registers_to_save;
        (*this).num_saved_registers = registers_to_save;
        (*this).entry_label = Label::new();
        (*this).start_label = Label::new();
        (*this).success_label = Label::new();
        (*this).backtrack_label = Label::new();
        (*this).exit_label = Label::new();
        (*this).check_preempt_label = Label::new();
        (*this).stack_overflow_label = Label::new();
        (*this).fallback_label = Label::new();
        MacroAssembler::code_entry(&raw mut (*this).masm);
        Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut (*this).entry_label, LabelDistance::Far); // We'll write the entry code when we know more.
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut (*this).start_label); // And then continue from here.
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const REGEXP_MACRO_ASSEMBLER_X64_VTABLE.0.0.slots as *const rt::Table;
        // Unuse labels in case we throw away the assembler without calling get_code.
        Label::unuse(&raw mut (*this).entry_label);
        Label::unuse(&raw mut (*this).start_label);
        Label::unuse(&raw mut (*this).success_label);
        Label::unuse(&raw mut (*this).backtrack_label);
        Label::unuse(&raw mut (*this).exit_label);
        Label::unuse(&raw mut (*this).check_preempt_label);
        Label::unuse(&raw mut (*this).stack_overflow_label);
        Label::unuse(&raw mut (*this).fallback_label);
        NoRootArrayScope::destroy(&raw mut (*this).no_root_array_scope);
        MacroAssembler::destroy(&raw mut (*this).masm);
        NativeRegExpMacroAssembler::destroy(this as *mut NativeRegExpMacroAssembler);
    }

    pub unsafe fn advance_current_position(this: *mut Self, by: i32) {
        if by != 0 {
            Assembler::addq::<Register, Immediate>(
                &raw mut (*this).masm as *mut Assembler,
                RDI,
                Immediate::new(by.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler))),
            );
        }
    }

    pub unsafe fn advance_register(this: *mut Self, reg: i32, by: i32) {
        if by != 0 {
            Assembler::addq::<Operand, Immediate>(
                &raw mut (*this).masm as *mut Assembler,
                Self::register_location(this, reg),
                Immediate::new(by),
            );
        }
    }

    pub unsafe fn backtrack(this: *mut Self) {
        // Defer to the shared backtrack block bound in get_code: only there, with
        // the body fully emitted, is it known whether anything was ever pushed.
        // If nothing was, the only value a pop could yield is the fail label,
        // so the block reduces to Fail() and the backtrack stack (including the
        // fail label itself) is elided entirely.
        Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut (*this).backtrack_label, LabelDistance::Far);
    }

    /// The real backtrack dispatch (pop a code offset and jump to it), emitted
    /// once in get_code at backtrack_label when the backtrack stack is used.
    /// backtrack() itself only jumps there, so emitting it does not by itself
    /// mark the backtrack stack as used.
    pub unsafe fn emit_backtrack(this: *mut Self) {
        Self::check_preemption(this);
        if RegExpMacroAssembler::has_backtrack_limit(this as *const RegExpMacroAssembler) {
            let mut next = Label::new();
            Assembler::incq::<Operand>(&raw mut (*this).masm as *mut Assembler, {
                rt::local!(v = Operand::construct(RBP, Self::BACKTRACK_COUNT_OFFSET));
                *v
            });
            Assembler::cmpq::<Operand, Immediate>(
                &raw mut (*this).masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RBP, Self::BACKTRACK_COUNT_OFFSET));
                    *v
                },
                Immediate::new(RegExpMacroAssembler::backtrack_limit(this as *const RegExpMacroAssembler) as i32),
            );
            Assembler::j(
                &raw mut (*this).masm as *mut Assembler,
                Condition::not_equal,
                &raw mut next,
                LabelDistance::Near,
            );
            // Backtrack limit exceeded.
            if RegExpMacroAssembler::can_fallback(this as *const RegExpMacroAssembler) {
                Assembler::jmp(
                    &raw mut (*this).masm as *mut Assembler,
                    &raw mut (*this).fallback_label,
                    LabelDistance::Far,
                );
            } else {
                // Can't fallback, so we treat it as a failed match.
                Self::fail(this);
            }
            Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut next);
        }
        // Pop InstructionStream offset from backtrack stack, add InstructionStream
        // and jump to location.
        Self::pop(this, RCX);
        Assembler::addq::<Register, Register>(
            &raw mut (*this).masm as *mut Assembler,
            RCX,
            Self::code_object_pointer(),
        );
        // TODO(sroettger): This jump needs an endbr64 instruction but the code is
        // performance sensitive. Needs more thought how to do this in a fast way.
        Assembler::jmp_register(&raw mut (*this).masm as *mut Assembler, RCX, /* notrack= */ true);
    }

    pub unsafe fn bind(this: *mut Self, label: *mut Label) {
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, label);
    }

    pub unsafe fn check_character(this: *mut Self, c: u32, on_equal: *mut Label) {
        Assembler::cmpl::<Register, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            Self::current_character(),
            Immediate::new(c as i32),
        );
        Self::branch_or_backtrack(this, Condition::equal, on_equal);
    }

    pub unsafe fn check_character_gt(this: *mut Self, limit: u16, on_greater: *mut Label) {
        Assembler::cmpl::<Register, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            Self::current_character(),
            Immediate::new(limit as i32),
        );
        Self::branch_or_backtrack(this, Condition::greater, on_greater);
    }

    pub unsafe fn check_at_start(this: *mut Self, cp_offset: i32, on_at_start: *mut Label) {
        Assembler::leaq(&raw mut (*this).masm as *mut Assembler, RAX, {
            rt::local!(
                v = Operand::construct(
                    RDI,
                    RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler).wrapping_neg().wrapping_add(
                        cp_offset.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler))
                    )
                )
            );
            *v
        });
        Assembler::cmpq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
            *v
        });
        Self::branch_or_backtrack(this, Condition::equal, on_at_start);
    }

    pub unsafe fn check_not_at_start(this: *mut Self, cp_offset: i32, on_not_at_start: *mut Label) {
        Assembler::leaq(&raw mut (*this).masm as *mut Assembler, RAX, {
            rt::local!(
                v = Operand::construct(
                    RDI,
                    RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler).wrapping_neg().wrapping_add(
                        cp_offset.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler))
                    )
                )
            );
            *v
        });
        Assembler::cmpq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
            *v
        });
        Self::branch_or_backtrack(this, Condition::not_equal, on_not_at_start);
    }

    pub unsafe fn check_character_lt(this: *mut Self, limit: u16, on_less: *mut Label) {
        Assembler::cmpl::<Register, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            Self::current_character(),
            Immediate::new(limit as i32),
        );
        Self::branch_or_backtrack(this, Condition::less, on_less);
    }

    /// A "fixed length loop" is a loop that is both greedy and with a simple
    /// body. It has a particularly simple implementation.
    pub unsafe fn check_fixed_length_loop(this: *mut Self, on_equal: *mut Label) {
        RegExpMacroAssembler::set_backtrack_stack_used(this as *mut RegExpMacroAssembler);
        let mut fallthrough = Label::new();
        Assembler::cmpl::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RDI, {
            rt::local!(v = Operand::construct(Self::backtrack_stackpointer(), 0));
            *v
        });
        Assembler::j(
            &raw mut (*this).masm as *mut Assembler,
            Condition::not_equal,
            &raw mut fallthrough,
            LabelDistance::Near,
        );
        Self::drop(this);
        Self::go_to(this, on_equal);
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut fallthrough);
    }

    pub unsafe fn call_c_function_from_irregexp_code(this: *mut Self, function: ExternalReference, num_arguments: i32) {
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
        MacroAssembler::call_c_function(
            &raw mut (*this).masm,
            function,
            num_arguments,
            SetIsolateDataSlots::No,
            std::ptr::null_mut::<Label>(),
        );
    }

    /// Push (pop) caller-saved registers used by irregexp.
    pub unsafe fn push_caller_saved_registers(this: *mut Self) {
        // Callee-save in Microsoft 64-bit ABI, but not in AMD64 ABI.
        Assembler::pushq(&raw mut (*this).masm as *mut Assembler, RSI);
        Assembler::pushq(&raw mut (*this).masm as *mut Assembler, RDI);
    }

    pub unsafe fn pop_caller_saved_registers(this: *mut Self) {
        Assembler::popq(&raw mut (*this).masm as *mut Assembler, RDI);
        Assembler::popq(&raw mut (*this).masm as *mut Assembler, RSI);
    }

    pub unsafe fn check_not_back_reference_ignore_case(
        this: *mut Self,
        start_reg: i32,
        read_backward: bool,
        unicode: bool,
        mut on_no_match: *mut Label,
    ) {
        let mut fallthrough = Label::new();
        Self::read_position_from_register(this, RDX, start_reg); // Offset of start of capture
        Self::read_position_from_register(this, RCX, start_reg.wrapping_add(1)); // Offset of end of capture
        Assembler::subq_ps::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RCX, RDX); // Length of capture.
        // -----------------------
        // rdx  = Start offset of capture.
        // rcx = Length of capture

        // At this point, the capture registers are either both set or both cleared.
        // If the capture length is zero, then the capture is either empty or cleared.
        // Fall through in both cases.
        Assembler::j(
            &raw mut (*this).masm as *mut Assembler,
            Condition::equal,
            &raw mut fallthrough,
            LabelDistance::Far,
        );
        // -----------------------
        // rdx - Start of capture
        // rcx - length of capture
        // Check that there are sufficient characters left in the input.
        if read_backward {
            Assembler::movl::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RAX, {
                rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
                *v
            });
            Assembler::addl::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RAX, RCX);
            Assembler::cmpl::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDI, RAX);
            Self::branch_or_backtrack(this, Condition::less_equal, on_no_match);
        } else {
            Assembler::movl::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RAX, RDI);
            Assembler::addl::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RAX, RCX);
            Self::branch_or_backtrack(this, Condition::greater, on_no_match);
        }
        if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) == RegExpMacroAssembler::LATIN1 {
            let mut loop_increment = Label::new();
            if on_no_match.is_null() {
                on_no_match = &raw mut (*this).backtrack_label;
            }
            Assembler::leaq(&raw mut (*this).masm as *mut Assembler, R9, {
                rt::local!(v = Operand::construct_with_index(RSI, RDX, ScaleFactor::times_1, 0));
                *v
            });
            Assembler::leaq(&raw mut (*this).masm as *mut Assembler, R11, {
                rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::times_1, 0));
                *v
            });
            if read_backward {
                Assembler::subq_ps::<Register, Register>(&raw mut (*this).masm as *mut Assembler, R11, RCX); // Offset by length when matching backwards.
            }
            Assembler::addq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RCX, R9); // End of capture
            // ---------------------
            // r11 - current input character address
            // r9 - current capture character address
            // rcx - end of capture

            let mut loop_ = Label::new();
            Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut loop_);
            Assembler::movzxbl::<Operand>(&raw mut (*this).masm as *mut Assembler, RDX, {
                rt::local!(v = Operand::construct(R9, 0));
                *v
            });
            Assembler::movzxbl::<Operand>(&raw mut (*this).masm as *mut Assembler, RAX, {
                rt::local!(v = Operand::construct(R11, 0));
                *v
            });
            // al - input character
            // dl - capture character
            Assembler::cmpb_register(&raw mut (*this).masm as *mut Assembler, RAX, RDX);
            Assembler::j(
                &raw mut (*this).masm as *mut Assembler,
                Condition::equal,
                &raw mut loop_increment,
                LabelDistance::Near,
            );
            // Mismatch, try case-insensitive match (converting letters to lower-case).
            // I.e., if or-ing with 0x20 makes values equal and in range 'a'-'z', it's
            // a match.
            Assembler::orq_register::<Immediate>(&raw mut (*this).masm as *mut Assembler, RAX, Immediate::new(0x20)); // Convert match character to lower-case.
            Assembler::orq_register::<Immediate>(&raw mut (*this).masm as *mut Assembler, RDX, Immediate::new(0x20)); // Convert capture character to lower-case.
            Assembler::cmpb_register(&raw mut (*this).masm as *mut Assembler, RAX, RDX);
            Assembler::j(
                &raw mut (*this).masm as *mut Assembler,
                Condition::not_equal,
                on_no_match,
                LabelDistance::Far,
            ); // Definitely not equal.
            Assembler::subb(&raw mut (*this).masm as *mut Assembler, RAX, Immediate::new(b'a' as i32));
            Assembler::cmpb(&raw mut (*this).masm as *mut Assembler, RAX, Immediate::new(b'z' as i32 - b'a' as i32));
            Assembler::j(
                &raw mut (*this).masm as *mut Assembler,
                Condition::below_equal,
                &raw mut loop_increment,
                LabelDistance::Near,
            ); // In range 'a'-'z'.
            // Latin-1: Check for values in range [224,254] but not 247.
            Assembler::subb(&raw mut (*this).masm as *mut Assembler, RAX, Immediate::new(224 - b'a' as i32));
            Assembler::cmpb(&raw mut (*this).masm as *mut Assembler, RAX, Immediate::new(254 - 224));
            Assembler::j(&raw mut (*this).masm as *mut Assembler, Condition::above, on_no_match, LabelDistance::Far); // Weren't Latin-1 letters.
            Assembler::cmpb(&raw mut (*this).masm as *mut Assembler, RAX, Immediate::new(247 - 224)); // Check for 247.
            Assembler::j(&raw mut (*this).masm as *mut Assembler, Condition::equal, on_no_match, LabelDistance::Far);
            Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut loop_increment);
            // Increment pointers into match and capture strings.
            Assembler::addq::<Register, Immediate>(&raw mut (*this).masm as *mut Assembler, R11, Immediate::new(1));
            Assembler::addq::<Register, Immediate>(&raw mut (*this).masm as *mut Assembler, R9, Immediate::new(1));
            // Compare to end of capture, and loop if not done.
            Assembler::cmpq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, R9, RCX);
            Assembler::j(
                &raw mut (*this).masm as *mut Assembler,
                Condition::below,
                &raw mut loop_,
                LabelDistance::Near,
            );
            // Compute new value of character position after the matched part.
            Assembler::movq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDI, R11);
            Assembler::subq_ps::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDI, RSI);
            if read_backward {
                // Subtract match length if we matched backward.
                Assembler::addq::<Register, Operand>(
                    &raw mut (*this).masm as *mut Assembler,
                    RDI,
                    Self::register_location(this, start_reg),
                );
                Assembler::subq_ps::<Register, Operand>(
                    &raw mut (*this).masm as *mut Assembler,
                    RDI,
                    Self::register_location(this, start_reg.wrapping_add(1)),
                );
            }
        } else {
            Self::push_caller_saved_registers(this);
            // Save the byte length; it is popped back into rcx after the call.
            Assembler::pushq(&raw mut (*this).masm as *mut Assembler, RCX);
            MacroAssembler::prepare_call_c_function(&raw mut (*this).masm, NUM_ARGUMENTS);
            // Compute byte_offset2 (current position = rsi+rdi).
            Assembler::leaq(&raw mut (*this).masm as *mut Assembler, RAX, {
                rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::times_1, 0));
                *v
            });
            // Compute and set byte_offset1 (start of capture).
            Assembler::leaq(&raw mut (*this).masm as *mut Assembler, RDI, {
                rt::local!(v = Operand::construct_with_index(RSI, RDX, ScaleFactor::times_1, 0));
                *v
            });
            Assembler::movq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDX, RCX); // Length of capture argument.
            // Set byte_offset2.
            Assembler::movq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RSI, RAX);
            if read_backward {
                Assembler::subq_ps::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RSI, RDX);
            }
            // Isolate.
            MacroAssembler::load_address(
                &raw mut (*this).masm,
                (*C_ARG_REGS.p())[3],
                ExternalReference::isolate_address_with_isolate(Self::isolate(this)),
            );
            {
                let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(&raw mut (*this).masm));
                let compare: ExternalReference = if unicode {
                    ExternalReference::re_case_insensitive_compare_unicode()
                } else {
                    ExternalReference::re_case_insensitive_compare_non_unicode()
                };
                Self::call_c_function_from_irregexp_code(this, compare, NUM_ARGUMENTS);
            }
            // Restore original values before reacting on result value.
            MacroAssembler::move_heap_object(
                &raw mut (*this).masm,
                Self::code_object_pointer(),
                MacroAssemblerBase::code_object(&raw const (*this).masm.base.base.base),
                RelocInfoMode::FULL_EMBEDDED_OBJECT,
            );
            Assembler::popq(&raw mut (*this).masm as *mut Assembler, RCX); // Byte length.
            Self::pop_caller_saved_registers(this);
            // Check if function returned non-zero for success or zero for failure.
            Assembler::testq_register::<Register>(&raw mut (*this).masm as *mut Assembler, RAX, RAX);
            Self::branch_or_backtrack(this, Condition::zero, on_no_match);
            // On success, advance position by length of capture.
            if read_backward {
                Assembler::subq_ps::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDI, RCX);
            } else {
                Assembler::addq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDI, RCX);
            }
        }
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut fallthrough);
    }
}

pub const NUM_ARGUMENTS: i32 = 4;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn check_not_back_reference(
        this: *mut Self,
        start_reg: i32,
        read_backward: bool,
        on_no_match: *mut Label,
    ) {
        let mut fallthrough = Label::new();
        // Find length of back-referenced capture.
        Self::read_position_from_register(this, RDX, start_reg); // Offset of start of capture
        Self::read_position_from_register(this, RAX, start_reg.wrapping_add(1)); // Offset of end of capture
        Assembler::subq_ps::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RAX, RDX); // Length to check.
        // At this point, the capture registers are either both set or both cleared.
        // If the capture length is zero, then the capture is either empty or cleared.
        // Fall through in both cases.
        Assembler::j(
            &raw mut (*this).masm as *mut Assembler,
            Condition::equal,
            &raw mut fallthrough,
            LabelDistance::Far,
        );
        // -----------------------
        // rdx - Start of capture
        // rax - length of capture
        // Check that there are sufficient characters left in the input.
        if read_backward {
            Assembler::movl::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RCX, {
                rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
                *v
            });
            Assembler::addl::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RCX, RAX);
            Assembler::cmpl::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDI, RCX);
            Self::branch_or_backtrack(this, Condition::less_equal, on_no_match);
        } else {
            Assembler::movl::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RCX, RDI);
            Assembler::addl::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RCX, RAX);
            Self::branch_or_backtrack(this, Condition::greater, on_no_match);
        }
        // Compute pointers to match string and capture string
        Assembler::leaq(&raw mut (*this).masm as *mut Assembler, RCX, {
            rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::times_1, 0));
            *v
        }); // Start of match.
        if read_backward {
            Assembler::subq_ps::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RCX, RAX); // Offset by length when matching backwards.
        }
        Assembler::addq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDX, RSI); // Start of capture.
        Assembler::leaq(&raw mut (*this).masm as *mut Assembler, R9, {
            rt::local!(v = Operand::construct_with_index(RDX, RAX, ScaleFactor::times_1, 0));
            *v
        }); // End of capture
        // -----------------------
        // rdx - current capture character address.
        // rcx - current input character address .
        // r9 - end of input to match (capture length after rcx).

        let mut loop_ = Label::new();
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut loop_);
        if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) == RegExpMacroAssembler::LATIN1 {
            Assembler::movzxbl::<Operand>(&raw mut (*this).masm as *mut Assembler, RAX, {
                rt::local!(v = Operand::construct(RDX, 0));
                *v
            });
            Assembler::cmpb_operand(&raw mut (*this).masm as *mut Assembler, RAX, {
                rt::local!(v = Operand::construct(RCX, 0));
                *v
            });
        } else {
            Assembler::movzxwl(&raw mut (*this).masm as *mut Assembler, RAX, {
                rt::local!(v = Operand::construct(RDX, 0));
                *v
            });
            Assembler::cmpw_register_operand(&raw mut (*this).masm as *mut Assembler, RAX, {
                rt::local!(v = Operand::construct(RCX, 0));
                *v
            });
        }
        Self::branch_or_backtrack(this, Condition::not_equal, on_no_match);
        // Increment pointers into capture and match string.
        Assembler::addq::<Register, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            RCX,
            Immediate::new(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
        );
        Assembler::addq::<Register, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            RDX,
            Immediate::new(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
        );
        // Check if we have reached end of match area.
        Assembler::cmpq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDX, R9);
        Assembler::j(&raw mut (*this).masm as *mut Assembler, Condition::below, &raw mut loop_, LabelDistance::Near);
        // Success.
        // Set current character position to position after match.
        Assembler::movq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDI, RCX);
        Assembler::subq_ps::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDI, RSI);
        if read_backward {
            // Subtract match length if we matched backward.
            Assembler::addq::<Register, Operand>(
                &raw mut (*this).masm as *mut Assembler,
                RDI,
                Self::register_location(this, start_reg),
            );
            Assembler::subq_ps::<Register, Operand>(
                &raw mut (*this).masm as *mut Assembler,
                RDI,
                Self::register_location(this, start_reg.wrapping_add(1)),
            );
        }
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut fallthrough);
    }

    pub unsafe fn check_not_character(this: *mut Self, c: u32, on_not_equal: *mut Label) {
        Assembler::cmpl::<Register, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            Self::current_character(),
            Immediate::new(c as i32),
        );
        Self::branch_or_backtrack(this, Condition::not_equal, on_not_equal);
    }

    pub unsafe fn check_character_after_and(this: *mut Self, c: u32, mask: u32, on_equal: *mut Label) {
        if c == 0 {
            Assembler::testl::<Register, Immediate>(
                &raw mut (*this).masm as *mut Assembler,
                Self::current_character(),
                Immediate::new(mask as i32),
            );
        } else {
            MacroAssembler::move_(&raw mut (*this).masm, RAX, mask as isize);
            Assembler::andq_register::<Register>(
                &raw mut (*this).masm as *mut Assembler,
                RAX,
                Self::current_character(),
            );
            Assembler::cmpl::<Register, Immediate>(
                &raw mut (*this).masm as *mut Assembler,
                RAX,
                Immediate::new(c as i32),
            );
        }
        Self::branch_or_backtrack(this, Condition::equal, on_equal);
    }

    pub unsafe fn check_not_character_after_and(this: *mut Self, c: u32, mask: u32, on_not_equal: *mut Label) {
        if c == 0 {
            Assembler::testl::<Register, Immediate>(
                &raw mut (*this).masm as *mut Assembler,
                Self::current_character(),
                Immediate::new(mask as i32),
            );
        } else {
            MacroAssembler::move_(&raw mut (*this).masm, RAX, mask as isize);
            Assembler::andq_register::<Register>(
                &raw mut (*this).masm as *mut Assembler,
                RAX,
                Self::current_character(),
            );
            Assembler::cmpl::<Register, Immediate>(
                &raw mut (*this).masm as *mut Assembler,
                RAX,
                Immediate::new(c as i32),
            );
        }
        Self::branch_or_backtrack(this, Condition::not_equal, on_not_equal);
    }

    pub unsafe fn check_not_character_after_minus_and(
        this: *mut Self,
        c: u16,
        minus: u16,
        mask: u16,
        on_not_equal: *mut Label,
    ) {
        Assembler::leal(&raw mut (*this).masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct(Self::current_character(), -(minus as i32)));
            *v
        });
        Assembler::andl_register::<Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            RAX,
            Immediate::new(mask as i32),
        );
        Assembler::cmpl::<Register, Immediate>(&raw mut (*this).masm as *mut Assembler, RAX, Immediate::new(c as i32));
        Self::branch_or_backtrack(this, Condition::not_equal, on_not_equal);
    }

    pub unsafe fn check_character_in_range(this: *mut Self, from: u16, to: u16, on_in_range: *mut Label) {
        Assembler::leal(&raw mut (*this).masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct(Self::current_character(), -(from as i32)));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            RAX,
            Immediate::new(to as i32 - from as i32),
        );
        Self::branch_or_backtrack(this, Condition::below_equal, on_in_range);
    }

    pub unsafe fn check_character_not_in_range(this: *mut Self, from: u16, to: u16, on_not_in_range: *mut Label) {
        Assembler::leal(&raw mut (*this).masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct(Self::current_character(), -(from as i32)));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            RAX,
            Immediate::new(to as i32 - from as i32),
        );
        Self::branch_or_backtrack(this, Condition::above, on_not_in_range);
    }

    pub unsafe fn call_is_character_in_range_array(this: *mut Self, ranges: *const ZoneList<CharacterRange>) {
        Self::push_caller_saved_registers(this);
        MacroAssembler::prepare_call_c_function(&raw mut (*this).masm, CALL_IS_CHARACTER_IN_RANGE_ARRAY_NUM_ARGUMENTS);
        MacroAssembler::move_register(&raw mut (*this).masm, (*C_ARG_REGS.p())[0], Self::current_character());
        MacroAssembler::move_heap_object(
            &raw mut (*this).masm,
            (*C_ARG_REGS.p())[1],
            Handle::<HeapObject>::from_handle::<ByteArray>(NativeRegExpMacroAssembler::get_or_add_range_array(
                this as *mut NativeRegExpMacroAssembler,
                ranges,
            )),
            RelocInfoMode::FULL_EMBEDDED_OBJECT,
        );
        {
            // We have a frame (set up in get_code), but the assembler doesn't know.
            let _scope = rt::scoped(FrameScope::new(&raw mut (*this).masm, StackFrame::MANUAL));
            Self::call_c_function_from_irregexp_code(
                this,
                ExternalReference::re_is_character_in_range_array(),
                CALL_IS_CHARACTER_IN_RANGE_ARRAY_NUM_ARGUMENTS,
            );
        }
        Self::pop_caller_saved_registers(this);
        MacroAssembler::move_heap_object(
            &raw mut (*this).masm,
            Self::code_object_pointer(),
            MacroAssemblerBase::code_object(&raw const (*this).masm.base.base.base),
            RelocInfoMode::FULL_EMBEDDED_OBJECT,
        );
    }
}

pub const CALL_IS_CHARACTER_IN_RANGE_ARRAY_NUM_ARGUMENTS: i32 = 2;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn check_character_in_range_array(
        this: *mut Self,
        ranges: *const ZoneList<CharacterRange>,
        on_in_range: *mut Label,
    ) -> bool {
        Self::call_is_character_in_range_array(this, ranges);
        Assembler::testq_register::<Register>(&raw mut (*this).masm as *mut Assembler, RAX, RAX);
        Self::branch_or_backtrack(this, Condition::not_zero, on_in_range);
        true
    }

    pub unsafe fn check_character_not_in_range_array(
        this: *mut Self,
        ranges: *const ZoneList<CharacterRange>,
        on_not_in_range: *mut Label,
    ) -> bool {
        Self::call_is_character_in_range_array(this, ranges);
        Assembler::testq_register::<Register>(&raw mut (*this).masm as *mut Assembler, RAX, RAX);
        Self::branch_or_backtrack(this, Condition::zero, on_not_in_range);
        true
    }

    pub unsafe fn check_bit_in_table(this: *mut Self, table: Handle<ByteArray>, on_bit_set: *mut Label) {
        MacroAssembler::move_heap_object(
            &raw mut (*this).masm,
            RAX,
            Handle::<HeapObject>::from_handle::<ByteArray>(table),
            RelocInfoMode::FULL_EMBEDDED_OBJECT,
        );
        let mut index = Self::current_character();
        if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) != RegExpMacroAssembler::LATIN1
            || RegExpMacroAssembler::TABLE_MASK != String::MAX_ONE_BYTE_CHAR_CODE
        {
            Assembler::movq::<Register, Register>(
                &raw mut (*this).masm as *mut Assembler,
                RCX,
                Self::current_character(),
            );
            Assembler::andq_register::<Immediate>(
                &raw mut (*this).masm as *mut Assembler,
                RCX,
                Immediate::new(RegExpMacroAssembler::TABLE_MASK),
            );
            index = RCX;
        }
        Assembler::cmpb_operand_operand_immediate(
            &raw mut (*this).masm as *mut Assembler,
            field_operand_register(RAX, index, ScaleFactor::times_1, ByteArray::offset_of_data_start()),
            Immediate::new(0),
        );
        Self::branch_or_backtrack(this, Condition::not_equal, on_bit_set);
    }

    pub unsafe fn emit_skip_until_bit_in_table_simd_helper(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        nibble_table_handle: Handle<ByteArray>,
        bounds_check_offset: i32,
        scalar_fallback: *mut Label,
        on_match: FunctionRef_11,
    ) {
        // This function uses rax and r11 as scratch, and {xmm0..5} for simd.

        let mut simd_loop = Label::new();
        let mut advance_vector = Label::new();
        let mut process_next_bit = Label::new();
        // Currently this helper is only used for LATIN1.
        let chars_per_vector: i32 =
            rt::div(VECTOR_SIZE, RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler));
        // Hoist the bounds check, there is one more copy before the loop backedge.
        //
        // Fallback to scalar version if there are less than kCharsPerVector chars
        // left in the subject. We subtract 1 because check_position assumes we are
        // reading 1 character plus cp_offset. So the -1 is the character that is
        // assumed to be read by default.
        Self::check_position(
            this,
            bounds_check_offset.wrapping_add(chars_per_vector).wrapping_add(CHECK_POSITION_OFFSET),
            scalar_fallback,
        );
        // Hoist constants.
        let nibble_table = XMM0;
        MacroAssembler::move_heap_object(
            &raw mut (*this).masm,
            R11,
            Handle::<HeapObject>::from_handle::<ByteArray>(nibble_table_handle),
            RelocInfoMode::FULL_EMBEDDED_OBJECT,
        );
        SharedMacroAssemblerBase::movdqu::<XMMRegister, Operand>(
            &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
            nibble_table,
            field_operand(R11, ByteArray::offset_of_data_start()),
        );
        let nibble_mask = XMM1;
        Self::splat_to_xmm(this, nibble_mask, 0x0f0f0f0f_0f0f0f0f, R11);
        let hi_nibble_lookup_mask = XMM2;
        Self::splat_to_xmm(this, hi_nibble_lookup_mask, 0x80402010_08040201, R11);
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut simd_loop);
        // Load next characters into vector.
        let mut input_vec = XMM3;
        SharedMacroAssemblerBase::movdqu::<XMMRegister, Operand>(
            &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
            input_vec,
            {
                rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::times_1, cp_offset));
                *v
            },
        );
        // Extract low nibbles.
        // lo_nibbles = input & 0x0f
        let mut lo_nibbles = XMM4;
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            SharedMacroAssemblerBase::andps_with_args::<XMMRegister>(
                &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
                lo_nibbles,
                nibble_mask,
                input_vec,
            );
        } else {
            SharedMacroAssemblerBase::movdqa(
                &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
                lo_nibbles,
                nibble_mask,
            );
            SharedMacroAssemblerBase::andps_with_args::<XMMRegister>(
                &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
                lo_nibbles,
                lo_nibbles,
                input_vec,
            );
        }
        // Extract high nibbles.
        // hi_nibbles = (input >> 4) & 0x0f
        SharedMacroAssemblerBase::psrlw::<u8>(&raw mut (*this).masm as *mut SharedMacroAssemblerBase, input_vec, 4);
        let hi_nibbles = reassign_register::<XMMRegister>(&raw mut input_vec);
        SharedMacroAssemblerBase::andps_with_args::<XMMRegister>(
            &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
            hi_nibbles,
            hi_nibbles,
            nibble_mask,
        );
        // Get rows of nibbles table based on low nibbles.
        // row = nibble_table[lo_nibbles]
        let mut row = XMM5;
        SharedMacroAssemblerBase::pshufb_with_mask(
            &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
            row,
            nibble_table,
            lo_nibbles,
        );
        // Check if high nibble is set in row.
        // bitmask = 1 << (hi_nibbles & 0x7)
        //         = hi_nibble_lookup_mask[hi_nibbles] & 0x7
        // Note: The hi_nibbles & 0x7 part is implicitly executed, because the
        // input table contains two repeats of the 0x80402010'08040201 pattern.
        // The pshufb instruction also sets the output to zero if bit 7 is set
        // in the input, but that never happens because of the andps with the
        // nibble mask above.
        let bitmask = reassign_register::<XMMRegister>(&raw mut lo_nibbles);
        SharedMacroAssemblerBase::pshufb_with_mask(
            &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
            bitmask,
            hi_nibble_lookup_mask,
            hi_nibbles,
        );
        // result = row & bitmask == bitmask
        let result = reassign_register::<XMMRegister>(&raw mut row);
        SharedMacroAssemblerBase::andps_with_args::<XMMRegister>(
            &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
            result,
            result,
            bitmask,
        );
        SharedMacroAssemblerBase::pcmpeqb_with_args(
            &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
            result,
            result,
            bitmask,
        );
        // Check if any bit is set.
        // Copy the most significant bit of each result byte to r11.
        SharedMacroAssemblerBase::pmovmskb(&raw mut (*this).masm as *mut SharedMacroAssemblerBase, R11, result);
        Assembler::testl::<Register, Register>(&raw mut (*this).masm as *mut Assembler, R11, R11);
        Assembler::j(
            &raw mut (*this).masm as *mut Assembler,
            Condition::zero,
            &raw mut advance_vector,
            LabelDistance::Far,
        );
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut process_next_bit);
        // Extract the position of the lowest set bit.
        Assembler::bsfl(&raw mut (*this).masm as *mut Assembler, RAX, R11);
        if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) == RegExpMacroAssembler::UC16 {
            // Make sure that we skip an even number of bytes in 2-byte subjects.
            // Odd skips can happen if the higher byte produced a match.
            // False positives should be rare and are no problem in general, as the
            // following instructions will check for an exact match.
            Assembler::andl_register::<Immediate>(&raw mut (*this).masm as *mut Assembler, RAX, Immediate::new(0xfffe));
        }
        // We've found a match and loaded the bit position into rax. r11 MUST be
        // preserved across this call if execution continues in the fallthrough path.
        on_match.call_register(RAX, R11);
        // Clear the lowest set bit.
        if AssemblerBase::is_enabled(&raw mut (*this).masm as *mut AssemblerBase, CpuFeature::BMI1) {
            Assembler::blsrl(&raw mut (*this).masm as *mut Assembler, R11, R11);
        } else {
            // The fallback sequence is:
            // r11 = r11 & (r11 - 1)
            Assembler::leal(&raw mut (*this).masm as *mut Assembler, RAX, {
                rt::local!(v = Operand::construct(R11, -1));
                *v
            });
            Assembler::andl_register::<Register>(&raw mut (*this).masm as *mut Assembler, R11, RAX);
        }
        Assembler::j(
            &raw mut (*this).masm as *mut Assembler,
            Condition::not_zero,
            &raw mut process_next_bit,
            LabelDistance::Near,
        );
        // The maximum lookahead for boyer moore is less than vector size, so we can
        // ignore advance_by in the vectorized version.
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut advance_vector);
        Self::advance_current_position(this, chars_per_vector);
        Self::check_position(
            this,
            bounds_check_offset.wrapping_add(chars_per_vector).wrapping_add(CHECK_POSITION_OFFSET),
            scalar_fallback,
        );
        Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut simd_loop, LabelDistance::Near);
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
        this: *mut Self,
        mut cp_offset: i32,
        table: Handle<ByteArray>,
        nibble_table_array: Handle<ByteArray>,
        mut advance_by: i32,
        mut bounds_check_offset: i32,
        mut on_match: *mut Label,
        mut on_no_match: *mut Label,
    ) {
        let mut scalar_repeat = Label::new();
        let mut table_reg = R9;
        MacroAssembler::move_heap_object(
            &raw mut (*this).masm,
            table_reg,
            Handle::<HeapObject>::from_handle::<ByteArray>(table),
            RelocInfoMode::FULL_EMBEDDED_OBJECT,
        );
        let emit_scalar_check = RegExpMacroAssemblerX64SkipUntilBitInTableClosure_2 {
            this_: this,
            bounds_check_offset: &raw mut bounds_check_offset,
            on_no_match: &raw mut on_no_match,
            cp_offset: &raw mut cp_offset,
            table_reg: &raw mut table_reg,
            on_match: &raw mut on_match,
            advance_by: &raw mut advance_by,
        };
        let use_simd: bool = Self::skip_until_bit_in_table_use_simd(this, advance_by);
        if use_simd {
            // Scalar check for the first position to avoid SIMD setup overhead if we
            // find a potential match immediately.
            RegExpMacroAssemblerX64SkipUntilBitInTableClosure_2::call(&raw const emit_scalar_check);
            let mut scalar = Label::new();
            Self::emit_skip_until_bit_in_table_simd_helper(
                this,
                cp_offset,
                advance_by,
                nibble_table_array,
                bounds_check_offset,
                &raw mut scalar,
                FunctionRef_11::new::<RegExpMacroAssemblerX64SkipUntilBitInTableClosure>(
                    &RegExpMacroAssemblerX64SkipUntilBitInTableClosure {
                        this_: this,
                        cp_offset: &raw mut cp_offset,
                        on_match: &raw mut on_match,
                    },
                ),
            );
            Self::bind(this, &raw mut scalar);
        }
        // Scalar version.
        Self::bind(this, &raw mut scalar_repeat);
        RegExpMacroAssemblerX64SkipUntilBitInTableClosure_2::call(&raw const emit_scalar_check);
        Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut scalar_repeat, LabelDistance::Near);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssemblerX64SkipUntilBitInTableClosure_2 {
    pub this_: *mut RegExpMacroAssemblerX64,
    pub bounds_check_offset: *mut i32,
    pub on_no_match: *mut *mut Label,
    pub cp_offset: *mut i32,
    pub table_reg: *mut Register,
    pub on_match: *mut *mut Label,
    pub advance_by: *mut i32,
}

impl RegExpMacroAssemblerX64SkipUntilBitInTableClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        RegExpMacroAssemblerX64::check_position((*this).this_, *(*this).bounds_check_offset, *(*this).on_no_match);
        RegExpMacroAssemblerX64::load_current_character_unchecked((*this).this_, *(*this).cp_offset, 1);
        let mut index = RegExpMacroAssemblerX64::current_character();
        if RegExpMacroAssembler::mode((*this).this_ as *const RegExpMacroAssembler) != RegExpMacroAssembler::LATIN1
            || RegExpMacroAssembler::TABLE_MASK != String::MAX_ONE_BYTE_CHAR_CODE
        {
            index = RCX;
            Assembler::movq::<Register, Register>(
                &raw mut (*(*this).this_).masm as *mut Assembler,
                index,
                RegExpMacroAssemblerX64::current_character(),
            );
            Assembler::andq_register::<Immediate>(
                &raw mut (*(*this).this_).masm as *mut Assembler,
                index,
                Immediate::new(RegExpMacroAssembler::TABLE_MASK),
            );
        }
        Assembler::cmpb_operand_operand_immediate(
            &raw mut (*(*this).this_).masm as *mut Assembler,
            field_operand_register(*(*this).table_reg, index, ScaleFactor::times_1, ByteArray::offset_of_data_start()),
            Immediate::new(0),
        );
        Assembler::j(
            &raw mut (*(*this).this_).masm as *mut Assembler,
            Condition::not_equal,
            *(*this).on_match,
            LabelDistance::Far,
        );
        RegExpMacroAssemblerX64::advance_current_position((*this).this_, *(*this).advance_by);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssemblerX64SkipUntilBitInTableClosure {
    /// No need to push callee_saved since we never fall through.
    pub this_: *mut RegExpMacroAssemblerX64,
    pub cp_offset: *mut i32,
    pub on_match: *mut *mut Label,
}

impl RegExpMacroAssemblerX64SkipUntilBitInTableClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: Register, callee_saved: Register) {
        // No need to push callee_saved since we never fall through.
        Assembler::addq::<Register, Register>(&raw mut (*(*this).this_).masm as *mut Assembler, RDI, index);
        RegExpMacroAssemblerX64::load_current_character_unchecked((*this).this_, *(*this).cp_offset, 1);
        Assembler::jmp(&raw mut (*(*this).this_).masm as *mut Assembler, *(*this).on_match, LabelDistance::Far);
    }
}

impl Call<Register, Register> for RegExpMacroAssemblerX64SkipUntilBitInTableClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: Register, callee_saved: Register) {
        RegExpMacroAssemblerX64SkipUntilBitInTableClosure::call(this, index, callee_saved)
    }
}

impl RegExpMacroAssemblerX64 {
    pub unsafe fn skip_until_bit_in_table_use_simd(this: *mut Self, advance_by: i32) -> bool {
        // To use the SIMD variant we require SSSE3 as there is no shuffle equivalent
        // in older extensions.
        // In addition we only use SIMD instead of the scalar version if we advance by
        // 1 byte in each iteration. For higher values the scalar version performs
        // better.
        // We only implemented the SIMD version in one-byte mode.
        (*V8_FLAGS.p()).regexp_simd.to_bool()
            && advance_by.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)) == 1
            && CpuFeatures::is_supported(CpuFeature::SSSE3)
    }
}

pub unsafe fn pcmpeq(masm: *mut MacroAssembler, dest: XMMRegister, src1: XMMRegister, src2: XMMRegister, width: i32) {
    match width {
        1 => {
            SharedMacroAssemblerBase::pcmpeqb_with_args(masm as *mut SharedMacroAssemblerBase, dest, src1, src2);
        }
        2 => {
            SharedMacroAssemblerBase::pcmpeqw_with_args(masm as *mut SharedMacroAssemblerBase, dest, src1, src2);
        }
        4 => {
            SharedMacroAssemblerBase::pcmpeqd_with_args(masm as *mut SharedMacroAssemblerBase, dest, src1, src2);
        }
        _ => {
            unreachable!();
        }
    }
}

impl RegExpMacroAssemblerX64 {
    pub unsafe fn skip_until_char_and_use_simd(this: *mut Self, advance_by: i32) -> bool {
        (*V8_FLAGS.p()).regexp_simd.to_bool() && advance_by == 1
    }

    pub unsafe fn skip_until_char_and_simd(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        mask: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        let mut scalar = Label::new();
        let mut simd_loop = Label::new();
        let mut found = Label::new();
        let chars_per_vector: i32 = rt::div(
            SKIP_UNTIL_CHAR_AND_SIMD_VECTOR_SIZE,
            RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
        );
        let check_offset = bounds_check_offset
            .wrapping_add(chars_per_vector)
            .wrapping_add(SKIP_UNTIL_CHAR_AND_SIMD_CHECK_POSITION_OFFSET);
        Self::check_position(this, check_offset, &raw mut scalar);
        let mask_vec = XMM0;
        let char_vec = XMM1;
        // Splat character & mask.
        Self::splat_characters_to_xmm(
            this,
            char_vec,
            character & RegExpMacroAssembler::char_mask(this as *const RegExpMacroAssembler),
            1,
            R11,
        );
        Self::splat_characters_to_xmm(
            this,
            mask_vec,
            mask & RegExpMacroAssembler::char_mask(this as *const RegExpMacroAssembler),
            1,
            R11,
        );
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut simd_loop);
        let input_vec = XMM2;
        SharedMacroAssemblerBase::movdqu::<XMMRegister, Operand>(
            &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
            input_vec,
            {
                rt::local!(
                    v = Operand::construct_with_index(
                        RSI,
                        RDI,
                        ScaleFactor::times_1,
                        cp_offset.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler))
                    )
                );
                *v
            },
        );
        SharedMacroAssemblerBase::pand(&raw mut (*this).masm as *mut SharedMacroAssemblerBase, input_vec, mask_vec);
        pcmpeq(
            Self::masm(this),
            input_vec,
            input_vec,
            char_vec,
            RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
        );
        SharedMacroAssemblerBase::pmovmskb(&raw mut (*this).masm as *mut SharedMacroAssemblerBase, RAX, input_vec);
        Assembler::testl::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RAX, RAX);
        Assembler::j(&raw mut (*this).masm as *mut Assembler, Condition::not_zero, &raw mut found, LabelDistance::Near);
        Self::advance_current_position(this, chars_per_vector);
        MacroAssembler::cmp(
            &raw mut (*this).masm,
            RDI,
            check_offset
                .wrapping_neg()
                .wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
        );
        Assembler::j(&raw mut (*this).masm as *mut Assembler, Condition::less, &raw mut simd_loop, LabelDistance::Near);
        Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut scalar, LabelDistance::Near);
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut found);
        Assembler::bsfl(&raw mut (*this).masm as *mut Assembler, RAX, RAX);
        Assembler::addq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDI, RAX);
        Self::load_current_character_unchecked(this, cp_offset, 1);
        Assembler::jmp(&raw mut (*this).masm as *mut Assembler, on_match, LabelDistance::Far);
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut scalar);
    }
}

pub const SKIP_UNTIL_CHAR_AND_SIMD_VECTOR_SIZE: i32 = 16;

pub const SKIP_UNTIL_CHAR_AND_SIMD_CHECK_POSITION_OFFSET: i32 = -1;

impl RegExpMacroAssemblerX64 {
    /// Replicates a 64-bit immediate value to all lanes of a 128-bit vector.
    pub unsafe fn splat_to_xmm(this: *mut Self, dst: XMMRegister, splat_value: usize, scratch: Register) {
        MacroAssembler::move_(&raw mut (*this).masm, scratch, splat_value as isize);
        Assembler::movq_xmm_register(&raw mut (*this).masm as *mut Assembler, dst, scratch);
        if CpuFeatures::is_supported(CpuFeature::SSE3) {
            CpuFeatureScope::new(Self::masm(this) as *mut AssemblerBase, CpuFeature::SSE3);
            SharedMacroAssemblerBase::movddup::<XMMRegister>(
                &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
                dst,
                dst,
            );
        } else {
            Assembler::shufpd(&raw mut (*this).masm as *mut Assembler, dst, dst, 0);
        }
    }

    /// Replicates a packed character pattern (containing character_count characters
    /// of size char_size()) to all lanes of a 128-bit vector.
    pub unsafe fn splat_characters_to_xmm(
        this: *mut Self,
        dst: XMMRegister,
        value: u32,
        character_count: i32,
        scratch: Register,
    ) {
        let pattern_size =
            character_count.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler));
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
        Self::splat_to_xmm(this, dst, val64, scratch);
    }

    pub unsafe fn skip_until_char_use_simd(this: *mut Self, advance_by: i32) -> bool {
        (*V8_FLAGS.p()).regexp_simd.to_bool() && advance_by == 1
    }

    pub unsafe fn skip_until_char_simd(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        character: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        let mut scalar = Label::new();
        let mut simd_loop = Label::new();
        let mut found = Label::new();
        let chars_per_vector: i32 = rt::div(
            SKIP_UNTIL_CHAR_SIMD_VECTOR_SIZE,
            RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
        );
        let check_offset =
            bounds_check_offset.wrapping_add(chars_per_vector).wrapping_add(SKIP_UNTIL_CHAR_SIMD_CHECK_POSITION_OFFSET);
        Self::check_position(this, check_offset, &raw mut scalar);
        let char_vec = XMM0;
        Self::splat_characters_to_xmm(this, char_vec, character, 1, R11);
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut simd_loop);
        let input_vec = XMM1;
        SharedMacroAssemblerBase::movdqu::<XMMRegister, Operand>(
            &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
            input_vec,
            {
                rt::local!(
                    v = Operand::construct_with_index(
                        RSI,
                        RDI,
                        ScaleFactor::times_1,
                        cp_offset.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler))
                    )
                );
                *v
            },
        );
        pcmpeq(
            Self::masm(this),
            input_vec,
            input_vec,
            char_vec,
            RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
        );
        SharedMacroAssemblerBase::pmovmskb(&raw mut (*this).masm as *mut SharedMacroAssemblerBase, RAX, input_vec);
        Assembler::testl::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RAX, RAX);
        Assembler::j(&raw mut (*this).masm as *mut Assembler, Condition::not_zero, &raw mut found, LabelDistance::Near);
        Self::advance_current_position(this, chars_per_vector);
        MacroAssembler::cmp(
            &raw mut (*this).masm,
            RDI,
            check_offset
                .wrapping_neg()
                .wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
        );
        Assembler::j(&raw mut (*this).masm as *mut Assembler, Condition::less, &raw mut simd_loop, LabelDistance::Near);
        Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut scalar, LabelDistance::Near);
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut found);
        Assembler::bsfl(&raw mut (*this).masm as *mut Assembler, RAX, RAX);
        Assembler::addq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDI, RAX);
        Self::load_current_character_unchecked(this, cp_offset, 1);
        Assembler::jmp(&raw mut (*this).masm as *mut Assembler, on_match, LabelDistance::Far);
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut scalar);
    }
}

pub const SKIP_UNTIL_CHAR_SIMD_VECTOR_SIZE: i32 = 16;

pub const SKIP_UNTIL_CHAR_SIMD_CHECK_POSITION_OFFSET: i32 = -1;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn skip_until_char_or_char_use_simd(this: *mut Self, advance_by: i32) -> bool {
        (*V8_FLAGS.p()).regexp_simd.to_bool() && advance_by == 1
    }

    pub unsafe fn skip_until_char_or_char_simd(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        char1: u32,
        char2: u32,
        bounds_check_offset: i32,
        on_match: *mut Label,
        on_no_match: *mut Label,
    ) {
        let mut scalar = Label::new();
        let mut simd_loop = Label::new();
        let mut found = Label::new();
        let chars_per_vector: i32 = rt::div(
            SKIP_UNTIL_CHAR_OR_CHAR_SIMD_VECTOR_SIZE,
            RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
        );
        let check_offset = bounds_check_offset
            .wrapping_add(chars_per_vector)
            .wrapping_add(SKIP_UNTIL_CHAR_OR_CHAR_SIMD_CHECK_POSITION_OFFSET);
        Self::check_position(this, check_offset, &raw mut scalar);
        let char1_vec = XMM0;
        let char2_vec = XMM1;
        Self::splat_characters_to_xmm(this, char1_vec, char1, 1, R11);
        Self::splat_characters_to_xmm(this, char2_vec, char2, 1, R11);
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut simd_loop);
        let input_vec = XMM2;
        SharedMacroAssemblerBase::movdqu::<XMMRegister, Operand>(
            &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
            input_vec,
            {
                rt::local!(
                    v = Operand::construct_with_index(
                        RSI,
                        RDI,
                        ScaleFactor::times_1,
                        cp_offset.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler))
                    )
                );
                *v
            },
        );
        let eq1 = XMM4;
        let eq2 = XMM3;
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            CpuFeatureScope::new(Self::masm(this) as *mut AssemblerBase, CpuFeature::AVX);
            pcmpeq(
                Self::masm(this),
                eq1,
                input_vec,
                char1_vec,
                RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
            );
            pcmpeq(
                Self::masm(this),
                eq2,
                input_vec,
                char2_vec,
                RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
            );
            SharedMacroAssemblerBase::orps_with_args(
                &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
                eq1,
                eq1,
                eq2,
            );
        } else {
            SharedMacroAssemblerBase::movdqa(&raw mut (*this).masm as *mut SharedMacroAssemblerBase, eq1, input_vec);
            SharedMacroAssemblerBase::movdqa(&raw mut (*this).masm as *mut SharedMacroAssemblerBase, eq2, input_vec);
            pcmpeq(
                Self::masm(this),
                eq1,
                eq1,
                char1_vec,
                RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
            );
            pcmpeq(
                Self::masm(this),
                eq2,
                eq2,
                char2_vec,
                RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
            );
            SharedMacroAssemblerBase::por(&raw mut (*this).masm as *mut SharedMacroAssemblerBase, eq1, eq2);
        }
        SharedMacroAssemblerBase::pmovmskb(&raw mut (*this).masm as *mut SharedMacroAssemblerBase, RAX, eq1);
        Assembler::testl::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RAX, RAX);
        Assembler::j(&raw mut (*this).masm as *mut Assembler, Condition::not_zero, &raw mut found, LabelDistance::Near);
        Self::advance_current_position(this, chars_per_vector);
        MacroAssembler::cmp(
            &raw mut (*this).masm,
            RDI,
            check_offset
                .wrapping_neg()
                .wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
        );
        Assembler::j(&raw mut (*this).masm as *mut Assembler, Condition::less, &raw mut simd_loop, LabelDistance::Near);
        Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut scalar, LabelDistance::Near);
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut found);
        Assembler::bsfl(&raw mut (*this).masm as *mut Assembler, RAX, RAX);
        Assembler::addq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDI, RAX);
        Self::load_current_character_unchecked(this, cp_offset, 1);
        Assembler::jmp(&raw mut (*this).masm as *mut Assembler, on_match, LabelDistance::Far);
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut scalar);
    }
}

pub const SKIP_UNTIL_CHAR_OR_CHAR_SIMD_VECTOR_SIZE: i32 = 16;

pub const SKIP_UNTIL_CHAR_OR_CHAR_SIMD_CHECK_POSITION_OFFSET: i32 = -1;

impl RegExpMacroAssemblerX64 {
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
        let mut scalar_repeat = Label::new();
        let use_simd = Self::skip_until_one_of_masked_use_simd(this, advance_by);
        // Number of characters loaded and width of mask/chars to check.
        // TODO(pthier): Support/optimize other variants.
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
            let chars_per_vector: i32 = rt::div(
                SKIP_UNTIL_ONE_OF_MASKED_VECTOR_SIZE,
                RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
            );
            // Fallback to scalar version if there are less than kCharsPerVector +
            // character_count - 1 chars left in the subject. We subtract 1 from
            // kCharsPerVector because check_position assumes we are reading 1 character
            // plus max_offset. So the -1 is the character that is assumed to be
            // read by default.
            let max_stride_offset =
                max_offset.wrapping_add(chars_per_vector).wrapping_sub(1).wrapping_add(CHARACTER_COUNT).wrapping_sub(1);
            Self::check_position(this, max_stride_offset, &raw mut scalar);
            // Save callee-saved XMM registers.
            // TODO(pthier): Consider saving callee-saved XMM registers in the
            // prologue if more optimizations need them.
            Assembler::subq_ps::<Register, Immediate>(
                &raw mut (*this).masm as *mut Assembler,
                RSP,
                Immediate::new(6 * 16),
            );
            Assembler::movupd_operand(
                &raw mut (*this).masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RSP, 0));
                    *v
                },
                XMM6,
            );
            Assembler::movupd_operand(
                &raw mut (*this).masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RSP, 1 * 16));
                    *v
                },
                XMM7,
            );
            Assembler::movupd_operand(
                &raw mut (*this).masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RSP, 2 * 16));
                    *v
                },
                XMM8,
            );
            Assembler::movupd_operand(
                &raw mut (*this).masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RSP, 3 * 16));
                    *v
                },
                XMM9,
            );
            Assembler::movupd_operand(
                &raw mut (*this).masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RSP, 4 * 16));
                    *v
                },
                XMM10,
            );
            Assembler::movupd_operand(
                &raw mut (*this).masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RSP, 5 * 16));
                    *v
                },
                XMM11,
            );
            // Load constants.
            let both_mask_vec = XMM0;
            Self::splat_characters_to_xmm(this, both_mask_vec, both_mask, CHARACTER_COUNT, R11);
            let both_chars_vec = XMM1;
            Self::splat_characters_to_xmm(this, both_chars_vec, both_chars, CHARACTER_COUNT, R11);
            let mask1_vec = XMM2;
            Self::splat_characters_to_xmm(this, mask1_vec, mask1, CHARACTER_COUNT, R11);
            let chars1_vec = XMM3;
            Self::splat_characters_to_xmm(this, chars1_vec, chars1, CHARACTER_COUNT, R11);
            let mask2_vec = XMM4;
            Self::splat_characters_to_xmm(this, mask2_vec, mask2, CHARACTER_COUNT, R11);
            let chars2_vec = XMM5;
            Self::splat_characters_to_xmm(this, chars2_vec, chars2, CHARACTER_COUNT, R11);
            Self::bind(this, &raw mut simd_repeat);
            // Load next characters into vectors.
            let input_vec1 = XMM6;
            let input_vec2 = XMM7;
            let input_vec3 = XMM8;
            let input_vec4 = XMM9;
            SharedMacroAssemblerBase::movdqu::<XMMRegister, Operand>(
                &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
                input_vec1,
                {
                    rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::times_1, cp_offset));
                    *v
                },
            );
            SharedMacroAssemblerBase::movdqu::<XMMRegister, Operand>(
                &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
                input_vec2,
                {
                    rt::local!(
                        v = Operand::construct_with_index(RSI, RDI, ScaleFactor::times_1, cp_offset.wrapping_add(1))
                    );
                    *v
                },
            );
            SharedMacroAssemblerBase::movdqu::<XMMRegister, Operand>(
                &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
                input_vec3,
                {
                    rt::local!(
                        v = Operand::construct_with_index(RSI, RDI, ScaleFactor::times_1, cp_offset.wrapping_add(2))
                    );
                    *v
                },
            );
            SharedMacroAssemblerBase::movdqu::<XMMRegister, Operand>(
                &raw mut (*this).masm as *mut SharedMacroAssemblerBase,
                input_vec4,
                {
                    rt::local!(
                        v = Operand::construct_with_index(RSI, RDI, ScaleFactor::times_1, cp_offset.wrapping_add(3))
                    );
                    *v
                },
            );
            // Helper to check if any of 4 input vectors matches. I.e. computes (input &
            // mask) == characters for each input. If any input matched, |result| is set
            // to a value != 0. We don't try to compute the exact match index, as this
            // is rather expensive. Instead we use the scalar version to find the exact
            // match index within a block.
            let result = XMM10;
            let and_check4_chars_simd = RegExpMacroAssemblerX64SkipUntilOneOfMaskedClosure {
                this_: this,
                input_vec1,
                input_vec2,
                input_vec3,
                input_vec4,
            };
            // Tests if any bit was set. Sets ZF to 0 if any bit was set.
            let test_any_set = RegExpMacroAssemblerX64SkipUntilOneOfMaskedClosure_2 { this_: this };
            // Check both_chars with both_mask.
            RegExpMacroAssemblerX64SkipUntilOneOfMaskedClosure::call(
                &raw const and_check4_chars_simd,
                result,
                both_chars_vec,
                both_mask_vec,
            );
            RegExpMacroAssemblerX64SkipUntilOneOfMaskedClosure_2::call(&raw const test_any_set, result);
            Assembler::j(
                &raw mut (*this).masm as *mut Assembler,
                Condition::not_zero,
                &raw mut found,
                LabelDistance::Near,
            );
            Self::advance_current_position(this, chars_per_vector);
            Self::check_position(this, max_stride_offset, &raw mut scalar_after_simd);
            Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut simd_repeat, LabelDistance::Far);
            Self::bind(this, &raw mut found);
            // Check chars1 with mask1.
            RegExpMacroAssemblerX64SkipUntilOneOfMaskedClosure::call(
                &raw const and_check4_chars_simd,
                result,
                chars1_vec,
                mask1_vec,
            );
            RegExpMacroAssemblerX64SkipUntilOneOfMaskedClosure_2::call(&raw const test_any_set, result);
            Assembler::j(
                &raw mut (*this).masm as *mut Assembler,
                Condition::not_zero,
                &raw mut scalar_after_simd,
                LabelDistance::Near,
            );
            // Check chars2 with mask2.
            RegExpMacroAssemblerX64SkipUntilOneOfMaskedClosure::call(
                &raw const and_check4_chars_simd,
                result,
                chars2_vec,
                mask2_vec,
            );
            RegExpMacroAssemblerX64SkipUntilOneOfMaskedClosure_2::call(&raw const test_any_set, result);
            Assembler::j(
                &raw mut (*this).masm as *mut Assembler,
                Condition::not_zero,
                &raw mut scalar_after_simd,
                LabelDistance::Near,
            );
            Self::advance_current_position(this, chars_per_vector);
            Self::check_position(this, max_stride_offset, &raw mut scalar_after_simd);
            Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut simd_repeat, LabelDistance::Far);
            Self::bind(this, &raw mut scalar_after_simd);
            // Restore callee-saved XMM registers.
            Assembler::movupd(&raw mut (*this).masm as *mut Assembler, XMM11, {
                rt::local!(v = Operand::construct(RSP, 5 * 16));
                *v
            });
            Assembler::movupd(&raw mut (*this).masm as *mut Assembler, XMM10, {
                rt::local!(v = Operand::construct(RSP, 4 * 16));
                *v
            });
            Assembler::movupd(&raw mut (*this).masm as *mut Assembler, XMM9, {
                rt::local!(v = Operand::construct(RSP, 3 * 16));
                *v
            });
            Assembler::movupd(&raw mut (*this).masm as *mut Assembler, XMM8, {
                rt::local!(v = Operand::construct(RSP, 2 * 16));
                *v
            });
            Assembler::movupd(&raw mut (*this).masm as *mut Assembler, XMM7, {
                rt::local!(v = Operand::construct(RSP, 1 * 16));
                *v
            });
            Assembler::movupd(&raw mut (*this).masm as *mut Assembler, XMM6, {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            });
            Assembler::addq::<Register, Immediate>(
                &raw mut (*this).masm as *mut Assembler,
                RSP,
                Immediate::new(6 * 16),
            );
            Self::bind(this, &raw mut scalar);
        }
        // Scalar version.
        let mut found = Label::new();
        Self::bind(this, &raw mut scalar_repeat);
        Self::check_position(this, max_offset, on_failure);
        Self::load_current_character_unchecked(this, cp_offset, CHARACTER_COUNT);
        if both_chars == 0 {
            Assembler::testl::<Register, Immediate>(
                &raw mut (*this).masm as *mut Assembler,
                Self::current_character(),
                Immediate::new(both_mask as i32),
            );
        } else {
            MacroAssembler::move_(&raw mut (*this).masm, RAX, both_mask as isize);
            Assembler::andq_register::<Register>(
                &raw mut (*this).masm as *mut Assembler,
                RAX,
                Self::current_character(),
            );
            Assembler::cmpl::<Register, Immediate>(
                &raw mut (*this).masm as *mut Assembler,
                RAX,
                Immediate::new(both_chars as i32),
            );
        }
        Assembler::j(&raw mut (*this).masm as *mut Assembler, Condition::equal, &raw mut found, LabelDistance::Near);
        Self::advance_current_position(this, advance_by);
        Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut scalar_repeat, LabelDistance::Near);
        Self::bind(this, &raw mut found);
        MacroAssembler::move_(&raw mut (*this).masm, RAX, mask1 as isize);
        Assembler::andq_register::<Register>(&raw mut (*this).masm as *mut Assembler, RAX, Self::current_character());
        Assembler::cmpl::<Register, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            RAX,
            Immediate::new(chars1 as i32),
        );
        Assembler::j(&raw mut (*this).masm as *mut Assembler, Condition::equal, on_match1, LabelDistance::Far);
        MacroAssembler::move_(&raw mut (*this).masm, RAX, mask2 as isize);
        Assembler::andq_register::<Register>(&raw mut (*this).masm as *mut Assembler, RAX, Self::current_character());
        Assembler::cmpl::<Register, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            RAX,
            Immediate::new(chars2 as i32),
        );
        Assembler::j(&raw mut (*this).masm as *mut Assembler, Condition::equal, on_match2, LabelDistance::Far);
        Self::advance_current_position(this, advance_by);
        Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut scalar_repeat, LabelDistance::Near);
    }
}

/// Number of characters loaded and width of mask/chars to check.
/// TODO(pthier): Support/optimize other variants.
pub const CHARACTER_COUNT: i32 = 4;

pub const SKIP_UNTIL_ONE_OF_MASKED_VECTOR_SIZE: i32 = 16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssemblerX64SkipUntilOneOfMaskedClosure {
    pub this_: *mut RegExpMacroAssemblerX64,
    pub input_vec1: XMMRegister,
    pub input_vec2: XMMRegister,
    pub input_vec3: XMMRegister,
    pub input_vec4: XMMRegister,
}

impl RegExpMacroAssemblerX64SkipUntilOneOfMaskedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, res: XMMRegister, characters: XMMRegister, mask: XMMRegister) {
        let tmp = XMM11;
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            CpuFeatureScope::new(RegExpMacroAssemblerX64::masm((*this).this_) as *mut AssemblerBase, CpuFeature::AVX);
            SharedMacroAssemblerBase::andps_with_args::<XMMRegister>(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                res,
                mask,
                (*this).input_vec1,
            );
            pcmpeq(RegExpMacroAssemblerX64::masm((*this).this_), res, res, characters, CHARACTER_COUNT);
            SharedMacroAssemblerBase::andps_with_args::<XMMRegister>(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                tmp,
                mask,
                (*this).input_vec2,
            );
            pcmpeq(RegExpMacroAssemblerX64::masm((*this).this_), tmp, tmp, characters, CHARACTER_COUNT);
            SharedMacroAssemblerBase::orps_with_args(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                res,
                res,
                tmp,
            );
            SharedMacroAssemblerBase::andps_with_args::<XMMRegister>(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                tmp,
                mask,
                (*this).input_vec3,
            );
            pcmpeq(RegExpMacroAssemblerX64::masm((*this).this_), tmp, tmp, characters, CHARACTER_COUNT);
            SharedMacroAssemblerBase::orps_with_args(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                res,
                res,
                tmp,
            );
            SharedMacroAssemblerBase::andps_with_args::<XMMRegister>(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                tmp,
                mask,
                (*this).input_vec4,
            );
            pcmpeq(RegExpMacroAssemblerX64::masm((*this).this_), tmp, tmp, characters, CHARACTER_COUNT);
            SharedMacroAssemblerBase::orps_with_args(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                res,
                res,
                tmp,
            );
        } else {
            SharedMacroAssemblerBase::movdqa(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                res,
                mask,
            );
            SharedMacroAssemblerBase::andps_with_args::<XMMRegister>(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                res,
                res,
                (*this).input_vec1,
            );
            pcmpeq(RegExpMacroAssemblerX64::masm((*this).this_), res, res, characters, CHARACTER_COUNT);
            SharedMacroAssemblerBase::movdqa(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                tmp,
                mask,
            );
            SharedMacroAssemblerBase::andps_with_args::<XMMRegister>(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                tmp,
                tmp,
                (*this).input_vec2,
            );
            pcmpeq(RegExpMacroAssemblerX64::masm((*this).this_), tmp, tmp, characters, CHARACTER_COUNT);
            SharedMacroAssemblerBase::orps_with_args(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                res,
                res,
                tmp,
            );
            SharedMacroAssemblerBase::movdqa(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                tmp,
                mask,
            );
            SharedMacroAssemblerBase::andps_with_args::<XMMRegister>(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                tmp,
                tmp,
                (*this).input_vec3,
            );
            pcmpeq(RegExpMacroAssemblerX64::masm((*this).this_), tmp, tmp, characters, CHARACTER_COUNT);
            SharedMacroAssemblerBase::orps_with_args(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                res,
                res,
                tmp,
            );
            SharedMacroAssemblerBase::movdqa(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                tmp,
                mask,
            );
            SharedMacroAssemblerBase::andps_with_args::<XMMRegister>(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                tmp,
                tmp,
                (*this).input_vec4,
            );
            pcmpeq(RegExpMacroAssemblerX64::masm((*this).this_), tmp, tmp, characters, CHARACTER_COUNT);
            SharedMacroAssemblerBase::orps_with_args(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                res,
                res,
                tmp,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssemblerX64SkipUntilOneOfMaskedClosure_2 {
    pub this_: *mut RegExpMacroAssemblerX64,
}

impl RegExpMacroAssemblerX64SkipUntilOneOfMaskedClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, reg: XMMRegister) {
        let scratch = R11;
        if CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            CpuFeatureScope::new(
                RegExpMacroAssemblerX64::masm((*this).this_) as *mut AssemblerBase,
                CpuFeature::SSE4_1,
            );
            SharedMacroAssemblerBase::ptest(&raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase, reg, reg);
        } else {
            SharedMacroAssemblerBase::pmovmskb(
                &raw mut (*(*this).this_).masm as *mut SharedMacroAssemblerBase,
                scratch,
                reg,
            );
            Assembler::testl::<Register, Register>(&raw mut (*(*this).this_).masm as *mut Assembler, scratch, scratch);
        }
    }
}

impl RegExpMacroAssemblerX64 {
    pub unsafe fn skip_until_one_of_masked_use_simd(this: *mut Self, advance_by: i32) -> bool {
        // We only use SIMD instead of the scalar version if we advance by 1 byte
        // in each iteration. For higher values the scalar version performs better.
        (*V8_FLAGS.p()).regexp_simd.to_bool()
            && advance_by.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)) == 1
    }

    pub unsafe fn skip_until_one_of_masked3_use_simd(this: *mut Self, args: *const SkipUntilOneOfMasked3Args) -> bool {
        (*V8_FLAGS.p()).regexp_simd.to_bool()
            && RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler) == 1
            && CpuFeatures::is_supported(CpuFeature::SSSE3)
    }

    pub unsafe fn skip_until_one_of_masked3(this: *mut Self, args: *const SkipUntilOneOfMasked3Args) {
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

        if !Self::skip_until_one_of_masked3_use_simd(this, args) {
            // If we cannot optimize the entire sequence, fall back to the generic
            // implementation. Note we may still use simd to optimize a subsequence
            // there.
            RegExpMacroAssembler::skip_until_one_of_masked3(this as *mut RegExpMacroAssembler, args);
            return;
        }
        let mut scalar_fallback = Label::new();
        // We need to load 4 chars at bc1 and bc4.
        let bounds_check_offset = (*args).bc1_bounds_check_offset.max((*args).bc4_bounds_check_offset);
        Self::emit_skip_until_bit_in_table_simd_helper(
            this,
            (*args).bc0_cp_offset,
            (*args).bc0_advance_by,
            (*args).bc0_nibble_table,
            bounds_check_offset,
            &raw mut scalar_fallback,
            FunctionRef_11::new::<SkipUntilOneOfMasked3Closure>(&SkipUntilOneOfMasked3Closure { this_: this, args }),
        );
        Self::bind(this, &raw mut scalar_fallback);
        // TODO(jgruber): The fallback is only reached when close to the end of the
        // subject string, and simd can no longer be used. Jump directly to the scalar
        // path.
        RegExpMacroAssembler::skip_until_one_of_masked3(this as *mut RegExpMacroAssembler, args);
    }
}

/// We need to load 4 chars at bc1 and bc4.
pub const CHARS_PER_LOAD: i32 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkipUntilOneOfMasked3Closure {
    /// The current position is temporarily advanced for this inner block.
    /// If no match is found, it is reverted to the previous state before
    /// returning to simd code for the next loop iteration.
    /// The callee_saved register must be preserved across the inner block.
    /// We use free scratch registers r10 and r9 to save rdi and
    /// callee_saved, avoiding slow stack push/pop memory operations on the
    /// mismatch path.
    pub this_: *mut RegExpMacroAssemblerX64,
    pub args: *const SkipUntilOneOfMasked3Args,
}

impl SkipUntilOneOfMasked3Closure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: Register, callee_saved: Register) {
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
        Assembler::movq::<Register, Register>(&raw mut (*(*this).this_).masm as *mut Assembler, R10, RDI);
        Assembler::movq::<Register, Register>(&raw mut (*(*this).this_).masm as *mut Assembler, R9, callee_saved);
        Assembler::addq::<Register, Register>(&raw mut (*(*this).this_).masm as *mut Assembler, RDI, index);
        // bc1: Load.
        RegExpMacroAssembler::load_current_character(
            (*this).this_ as *mut RegExpMacroAssembler,
            (*(*this).args).bc1_cp_offset,
            std::ptr::null_mut::<Label>(),
            false,
            CHARS_PER_LOAD,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        // bc2: Check. (using bc2_characters / bc2_mask operands)
        RegExpMacroAssemblerX64::check_character_after_and(
            (*this).this_,
            (*(*this).args).bc2_characters,
            (*(*this).args).bc2_mask,
            &raw mut bc4_load,
        );
        RegExpMacroAssemblerX64::go_to((*this).this_, &raw mut continue_outer_loop);
        RegExpMacroAssemblerX64::bind((*this).this_, &raw mut bc4_load);
        // bc4: Load.
        RegExpMacroAssembler::load_current_character(
            (*this).this_ as *mut RegExpMacroAssembler,
            (*(*this).args).bc4_cp_offset,
            std::ptr::null_mut::<Label>(),
            false,
            CHARS_PER_LOAD,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        // bc5, bc6, bc7. (using bc5*, bc6*, bc7* operands)
        RegExpMacroAssemblerX64::check_character_after_and(
            (*this).this_,
            (*(*this).args).bc5_characters,
            (*(*this).args).bc5_mask,
            &raw mut pop_and_goto_bc5_on_equal,
        );
        RegExpMacroAssemblerX64::check_character_after_and(
            (*this).this_,
            (*(*this).args).bc6_characters,
            (*(*this).args).bc6_mask,
            &raw mut pop_and_goto_bc6_on_equal,
        );
        RegExpMacroAssemblerX64::check_not_character_after_and(
            (*this).this_,
            (*(*this).args).bc7_characters,
            (*(*this).args).bc7_mask,
            &raw mut continue_outer_loop,
        );
        // Success cases:
        RegExpMacroAssemblerX64::go_to((*this).this_, (*(*this).args).fallthrough_jump_target);
        RegExpMacroAssemblerX64::bind((*this).this_, &raw mut pop_and_goto_bc5_on_equal);
        RegExpMacroAssemblerX64::go_to((*this).this_, (*(*this).args).bc5_on_equal);
        RegExpMacroAssemblerX64::bind((*this).this_, &raw mut pop_and_goto_bc6_on_equal);
        RegExpMacroAssemblerX64::go_to((*this).this_, (*(*this).args).bc6_on_equal);
        RegExpMacroAssemblerX64::bind((*this).this_, &raw mut continue_outer_loop);
        // Restore the previous current position before continuing.
        Assembler::movq::<Register, Register>(&raw mut (*(*this).this_).masm as *mut Assembler, callee_saved, R9);
        Assembler::movq::<Register, Register>(&raw mut (*(*this).this_).masm as *mut Assembler, RDI, R10);
    }
}

impl Call<Register, Register> for SkipUntilOneOfMasked3Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: Register, callee_saved: Register) {
        SkipUntilOneOfMasked3Closure::call(this, index, callee_saved)
    }
}

impl RegExpMacroAssemblerX64 {
    pub unsafe fn check_special_class_ranges(this: *mut Self, type_: StandardCharacterSet, on_no_match: *mut Label) {
        // Range checks (c in min..max) are generally implemented by an unsigned
        // (c - min) <= (max - min) check, using the sequence:
        //   leal(rax, Operand(current_character(), -min)) or sub(rax, Immediate(min))
        //   cmpl(rax, Immediate(max - min))
        // TODO(jgruber): No custom implementation (yet): s(UC16), S(UC16).
        match type_ {
            standard_character_set::WHITESPACE => {
                // Match space-characters.
                // One byte space characters are '\t'..'\r', ' ' and \u00a0.
                let mut success = Label::new();
                Assembler::cmpl::<Register, Immediate>(
                    &raw mut (*this).masm as *mut Assembler,
                    Self::current_character(),
                    Immediate::new(b' ' as i32),
                );
                Assembler::j(
                    &raw mut (*this).masm as *mut Assembler,
                    Condition::equal,
                    &raw mut success,
                    LabelDistance::Near,
                );
                // Check range 0x09..0x0D.
                Assembler::leal(&raw mut (*this).masm as *mut Assembler, RAX, {
                    rt::local!(v = Operand::construct(Self::current_character(), -9));
                    *v
                });
                Assembler::cmpl::<Register, Immediate>(
                    &raw mut (*this).masm as *mut Assembler,
                    RAX,
                    Immediate::new(13 - 9),
                );
                Assembler::j(
                    &raw mut (*this).masm as *mut Assembler,
                    Condition::below_equal,
                    &raw mut success,
                    LabelDistance::Near,
                );
                // \u00a0 (NBSP).
                Assembler::cmpl::<Register, Immediate>(
                    &raw mut (*this).masm as *mut Assembler,
                    RAX,
                    Immediate::new(0x00A0 - 9),
                );
                Self::branch_or_backtrack(this, Condition::not_equal, on_no_match);
                Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut success);
            }
            standard_character_set::NOT_WHITESPACE => {
                unreachable!();
            }
            standard_character_set::DIGIT => {
                // Match ASCII digits ('0'..'9').
                Assembler::leal(&raw mut (*this).masm as *mut Assembler, RAX, {
                    rt::local!(v = Operand::construct(Self::current_character(), -(b'0' as i32)));
                    *v
                });
                Assembler::cmpl::<Register, Immediate>(
                    &raw mut (*this).masm as *mut Assembler,
                    RAX,
                    Immediate::new(b'9' as i32 - b'0' as i32),
                );
                Self::branch_or_backtrack(this, Condition::above, on_no_match);
            }
            standard_character_set::NOT_DIGIT => {
                // Match non ASCII-digits.
                Assembler::leal(&raw mut (*this).masm as *mut Assembler, RAX, {
                    rt::local!(v = Operand::construct(Self::current_character(), -(b'0' as i32)));
                    *v
                });
                Assembler::cmpl::<Register, Immediate>(
                    &raw mut (*this).masm as *mut Assembler,
                    RAX,
                    Immediate::new(b'9' as i32 - b'0' as i32),
                );
                Self::branch_or_backtrack(this, Condition::below_equal, on_no_match);
            }
            standard_character_set::NOT_LINE_TERMINATOR => {
                // Match non-newlines (not 0x0A('\n'), 0x0D('\r'), 0x2028 and 0x2029).
                Assembler::movl::<Register, Register>(
                    &raw mut (*this).masm as *mut Assembler,
                    RAX,
                    Self::current_character(),
                );
                Assembler::xorl_register::<Immediate>(&raw mut (*this).masm as *mut Assembler, RAX, Immediate::new(1));
                // See if current character is '\n'^1 or '\r'^1, i.e., 0x0B or 0x0C.
                Assembler::subl::<Register, Immediate>(
                    &raw mut (*this).masm as *mut Assembler,
                    RAX,
                    Immediate::new(0x0B),
                );
                Assembler::cmpl::<Register, Immediate>(
                    &raw mut (*this).masm as *mut Assembler,
                    RAX,
                    Immediate::new(0x0C - 0x0B),
                );
                Self::branch_or_backtrack(this, Condition::below_equal, on_no_match);
                if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) == RegExpMacroAssembler::UC16 {
                    // Compare original value to 0x2028 and 0x2029, using the already
                    // computed (current_char ^ 0x01 - 0x0B). I.e., check for
                    // 0x201D (0x2028 - 0x0B) or 0x201E.
                    Assembler::subl::<Register, Immediate>(
                        &raw mut (*this).masm as *mut Assembler,
                        RAX,
                        Immediate::new(0x2028 - 0x0B),
                    );
                    Assembler::cmpl::<Register, Immediate>(
                        &raw mut (*this).masm as *mut Assembler,
                        RAX,
                        Immediate::new(0x2029 - 0x2028),
                    );
                    Self::branch_or_backtrack(this, Condition::below_equal, on_no_match);
                }
            }
            standard_character_set::LINE_TERMINATOR => {
                // Match newlines (0x0A('\n'), 0x0D('\r'), 0x2028 and 0x2029).
                Assembler::movl::<Register, Register>(
                    &raw mut (*this).masm as *mut Assembler,
                    RAX,
                    Self::current_character(),
                );
                Assembler::xorl_register::<Immediate>(&raw mut (*this).masm as *mut Assembler, RAX, Immediate::new(1));
                // See if current character is '\n'^1 or '\r'^1, i.e., 0x0B or 0x0C.
                Assembler::subl::<Register, Immediate>(
                    &raw mut (*this).masm as *mut Assembler,
                    RAX,
                    Immediate::new(0x0B),
                );
                Assembler::cmpl::<Register, Immediate>(
                    &raw mut (*this).masm as *mut Assembler,
                    RAX,
                    Immediate::new(0x0C - 0x0B),
                );
                if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) == RegExpMacroAssembler::LATIN1 {
                    Self::branch_or_backtrack(this, Condition::above, on_no_match);
                } else {
                    let mut done = Label::new();
                    Self::branch_or_backtrack(this, Condition::below_equal, &raw mut done);
                    // Compare original value to 0x2028 and 0x2029, using the already
                    // computed (current_char ^ 0x01 - 0x0B). I.e., check for
                    // 0x201D (0x2028 - 0x0B) or 0x201E.
                    Assembler::subl::<Register, Immediate>(
                        &raw mut (*this).masm as *mut Assembler,
                        RAX,
                        Immediate::new(0x2028 - 0x0B),
                    );
                    Assembler::cmpl::<Register, Immediate>(
                        &raw mut (*this).masm as *mut Assembler,
                        RAX,
                        Immediate::new(0x2029 - 0x2028),
                    );
                    Self::branch_or_backtrack(this, Condition::above, on_no_match);
                    Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut done);
                }
            }
            standard_character_set::WORD => {
                if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) != RegExpMacroAssembler::LATIN1 {
                    // Table is 256 entries, so all Latin1 characters can be tested.
                    Assembler::cmpl::<Register, Immediate>(
                        &raw mut (*this).masm as *mut Assembler,
                        Self::current_character(),
                        Immediate::new(b'z' as i32),
                    );
                    Self::branch_or_backtrack(this, Condition::above, on_no_match);
                }
                MacroAssembler::move_external_reference(
                    &raw mut (*this).masm,
                    RCX,
                    ExternalReference::re_word_character_map(),
                );
                Assembler::testb_operand_register(
                    &raw mut (*this).masm as *mut Assembler,
                    {
                        rt::local!(
                            v = Operand::construct_with_index(RCX, Self::current_character(), ScaleFactor::times_1, 0)
                        );
                        *v
                    },
                    Self::current_character(),
                );
                Self::branch_or_backtrack(this, Condition::zero, on_no_match);
            }
            standard_character_set::NOT_WORD => {
                let mut done = Label::new();
                if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) != RegExpMacroAssembler::LATIN1 {
                    // Table is 256 entries, so all Latin1 characters can be tested.
                    Assembler::cmpl::<Register, Immediate>(
                        &raw mut (*this).masm as *mut Assembler,
                        Self::current_character(),
                        Immediate::new(b'z' as i32),
                    );
                    Assembler::j(
                        &raw mut (*this).masm as *mut Assembler,
                        Condition::above,
                        &raw mut done,
                        LabelDistance::Near,
                    );
                }
                MacroAssembler::move_external_reference(
                    &raw mut (*this).masm,
                    RCX,
                    ExternalReference::re_word_character_map(),
                );
                Assembler::testb_operand_register(
                    &raw mut (*this).masm as *mut Assembler,
                    {
                        rt::local!(
                            v = Operand::construct_with_index(RCX, Self::current_character(), ScaleFactor::times_1, 0)
                        );
                        *v
                    },
                    Self::current_character(),
                );
                Self::branch_or_backtrack(this, Condition::not_zero, on_no_match);
                if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) != RegExpMacroAssembler::LATIN1 {
                    Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut done);
                }
            }
            standard_character_set::EVERYTHING => {
                // Match any character.
            }
            _ => {}
        }
    }

    pub unsafe fn bind_jump_target(this: *mut Self, label: *mut Label) {
        Self::bind(this, label);
        // TODO(sroettger): There should be an endbr64 instruction here, but it needs
        // more thought how to avoid perf regressions.
    }

    pub unsafe fn can_table_switch_on_bits(this: *mut Self) -> bool { true }

    pub unsafe fn table_switch_on_bits(this: *mut Self, shift: i32, table_size: i32, table: *mut Label) {
        Assembler::movl::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RAX, Self::current_character());
        if shift > 0 {
            Assembler::shrl_register(&raw mut (*this).masm as *mut Assembler, RAX, Immediate::new(shift));
        }
        Assembler::andl_register::<Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            RAX,
            Immediate::new(table_size.wrapping_sub(1)),
        );
        // The entries are table-relative (target minus the table's own position, as
        // written by write_builtin_jump_table_entry), so the target is reconstructed by
        // adding the table's runtime address rather than the InstructionStream base.
        Assembler::leaq(&raw mut (*this).masm as *mut Assembler, RCX, Operand::new(table, 0));
        Assembler::movsxlq_operand(&raw mut (*this).masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct_with_index(RCX, RAX, ScaleFactor::times_4, 0));
            *v
        });
        Assembler::addq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RCX, RAX);
        // TODO(sroettger): This jump needs an endbr64 instruction but the code is
        // performance sensitive. Needs more thought how to do this in a fast way.
        Assembler::jmp_register(&raw mut (*this).masm as *mut Assembler, RCX, /* notrack= */ true);
    }

    pub unsafe fn emit_table_switch_table(this: *mut Self, table: *mut Label, targets: ConstVector<*mut Label>) {
        // The table is emitted straight into the instruction stream; the caller
        // guarantees the preceding code ends with an unconditional control
        // transfer and that every target is already bound.
        //
        // The entries are raw offset words, not instructions. Bracket them with
        // traps so that a stray fall-through or a jump into the data (rather than
        // through the indirect dispatch) faults instead of executing the offsets
        // as code. The entry trap precedes the alignment so the table itself
        // stays aligned for the indexed load.
        Assembler::int3(&raw mut (*this).masm as *mut Assembler);
        Assembler::align(&raw mut (*this).masm as *mut Assembler, INT_SIZE);
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, table);
        // write_builtin_jump_table_entry emits each table-relative offset and records it
        // in the jump table info, which lets the generated-code validator skip the
        // data instead of decoding it as instructions.
        let table_pos = (*table).pos();
        for target in rt::values(targets.begin(), targets.end()) {
            Assembler::write_builtin_jump_table_entry(&raw mut (*this).masm as *mut Assembler, target, table_pos);
        }
        Assembler::int3(&raw mut (*this).masm as *mut Assembler);
    }

    pub unsafe fn fail(this: *mut Self) {
        // Return value for failure is zero.
        const { assert!(NativeRegExpMacroAssemblerResult::FAILURE as i32 == 0) };
        if !RegExpMacroAssembler::global(this as *const RegExpMacroAssembler) {
            MacroAssembler::move_(&raw mut (*this).masm, RAX, NativeRegExpMacroAssemblerResult::FAILURE as isize);
        }
        Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut (*this).exit_label, LabelDistance::Far);
    }

    pub unsafe fn load_regexp_stack_pointer_from_memory(this: *mut Self, dst: Register) {
        Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, dst, {
            rt::local!(v = Operand::construct(Self::regexp_stack(), Stack::STACK_POINTER_OFFSET));
            *v
        });
    }

    pub unsafe fn store_regexp_stack_pointer_to_memory(this: *mut Self, src: Register) {
        Assembler::movq::<Operand, Register>(
            &raw mut (*this).masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(Self::regexp_stack(), Stack::STACK_POINTER_OFFSET));
                *v
            },
            src,
        );
    }

    pub unsafe fn push_regexp_base_pointer(this: *mut Self, stack_pointer: Register, scratch: Register) {
        Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, scratch, {
            rt::local!(v = Operand::construct(Self::regexp_stack(), Stack::MEMORY_TOP_OFFSET));
            *v
        });
        Assembler::subq_ps::<Register, Register>(&raw mut (*this).masm as *mut Assembler, scratch, stack_pointer);
        Assembler::movq::<Operand, Register>(
            &raw mut (*this).masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RBP, Self::REGEXP_STACK_BASE_POINTER_OFFSET));
                *v
            },
            scratch,
        );
    }

    pub unsafe fn pop_regexp_base_pointer(this: *mut Self, stack_pointer_out: Register, scratch: Register) {
        Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, scratch, {
            rt::local!(v = Operand::construct(RBP, Self::REGEXP_STACK_BASE_POINTER_OFFSET));
            *v
        });
        Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, stack_pointer_out, {
            rt::local!(v = Operand::construct(Self::regexp_stack(), Stack::MEMORY_TOP_OFFSET));
            *v
        });
        Assembler::subq_ps::<Register, Register>(&raw mut (*this).masm as *mut Assembler, stack_pointer_out, scratch);
        Self::store_regexp_stack_pointer_to_memory(this, stack_pointer_out);
    }

    pub unsafe fn get_code(
        this: *mut Self,
        re_data: DirectHandle<RegExpData>,
        flags: FlagsPropertyHandlerFlags,
    ) -> DirectHandle<HeapObject> {
        let mut return_rax = Label::new();
        // Finalize code - write the entry point code now we know how many registers
        // we need.
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut (*this).entry_label);
        // Tell the system that we have a stack frame. Because the type is MANUAL, no
        // physical frame is generated.
        let _scope = rt::scoped(FrameScope::new(&raw mut (*this).masm, StackFrame::MANUAL));
        // Actually emit code to start a new stack frame. This pushes the frame type
        // marker into the stack slot at FRAME_TYPE_OFFSET.
        const { assert!(Self::FRAME_TYPE_OFFSET == -1 * SYSTEM_POINTER_SIZE) };
        MacroAssembler::enter_frame(&raw mut (*this).masm, StackFrame::IRREGEXP);
        // GCC passes arguments in rdi, rsi, rdx, rcx, r8, r9 (and then on stack).
        // Push register parameters on stack for reference.
        const { assert!(Self::INPUT_STRING_OFFSET == -2 * SYSTEM_POINTER_SIZE) };
        const { assert!(Self::START_INDEX_OFFSET == -3 * SYSTEM_POINTER_SIZE) };
        const { assert!(Self::INPUT_START_OFFSET == -4 * SYSTEM_POINTER_SIZE) };
        const { assert!(Self::INPUT_END_OFFSET == -5 * SYSTEM_POINTER_SIZE) };
        const { assert!(Self::REGISTER_OUTPUT_OFFSET == -6 * SYSTEM_POINTER_SIZE) };
        const { assert!(Self::NUM_OUTPUT_REGISTERS_OFFSET == -7 * SYSTEM_POINTER_SIZE) };
        Assembler::pushq(&raw mut (*this).masm as *mut Assembler, (*C_ARG_REGS.p())[0]);
        Assembler::pushq(&raw mut (*this).masm as *mut Assembler, (*C_ARG_REGS.p())[1]);
        Assembler::pushq(&raw mut (*this).masm as *mut Assembler, (*C_ARG_REGS.p())[2]);
        Assembler::pushq(&raw mut (*this).masm as *mut Assembler, (*C_ARG_REGS.p())[3]);
        Assembler::pushq(&raw mut (*this).masm as *mut Assembler, R8);
        Assembler::pushq(&raw mut (*this).masm as *mut Assembler, R9);
        const { assert!(Self::BACKUP_RBX_OFFSET == -8 * SYSTEM_POINTER_SIZE) };
        const { assert!(Self::BACKUP_R12_OFFSET == -9 * SYSTEM_POINTER_SIZE) };
        Assembler::pushq(&raw mut (*this).masm as *mut Assembler, RBX);
        Assembler::pushq(&raw mut (*this).masm as *mut Assembler, R12);
        const { assert!(Self::SUCCESSFUL_CAPTURES_OFFSET == Self::LAST_CALLEE_SAVE_REGISTER - SYSTEM_POINTER_SIZE) };
        MacroAssembler::push_immediate(&raw mut (*this).masm, Immediate::new(0)); // Number of successful matches in a global regexp.
        const { assert!(Self::STRING_START_MINUS_ONE_OFFSET == Self::SUCCESSFUL_CAPTURES_OFFSET - SYSTEM_POINTER_SIZE) };
        MacroAssembler::push_immediate(&raw mut (*this).masm, Immediate::new(0)); // Make room for "string start - 1" constant.
        // The body has been fully emitted, so backtrack_stack_used() is now final: it
        // is true iff some op pushed, popped, or transferred the backtrack stack
        // pointer. Patterns that never do skip the backtrack stack setup, the fail
        // label, and the teardown below. Either way these two slots follow "string
        // start - 1": the branch pushes them, the else reserves them.
        const { assert!(Self::BACKTRACK_COUNT_OFFSET == Self::STRING_START_MINUS_ONE_OFFSET - SYSTEM_POINTER_SIZE) };
        const { assert!(Self::REGEXP_STACK_BASE_POINTER_OFFSET == Self::BACKTRACK_COUNT_OFFSET - SYSTEM_POINTER_SIZE) };
        if RegExpMacroAssembler::backtrack_stack_used(this as *const RegExpMacroAssembler) {
            MacroAssembler::push_immediate(&raw mut (*this).masm, Immediate::new(0)); // The backtrack counter.
            MacroAssembler::push_immediate(&raw mut (*this).masm, Immediate::new(0)); // The regexp stack base ptr.
            MacroAssembler::move_external_reference(
                &raw mut (*this).masm,
                Self::regexp_stack(),
                ExternalReference::address_of_regexp_stack_thread_local(Self::isolate(this)),
            );
            // Initialize backtrack stack pointer. It must not be clobbered from here
            // on. Note the backtrack_stackpointer is callee-saved.
            Self::load_regexp_stack_pointer_from_memory(this, Self::backtrack_stackpointer());
            // Store the regexp base pointer - we'll later restore it / write it to
            // memory when returning from this irregexp code object. Captured with an
            // empty stack (delta 0), before the fail label is pushed below, so the
            // teardown on exit and between global iterations restores to the same
            // point (regexp::StackScope verifies this delta is unchanged).
            Self::push_regexp_base_pointer(this, Self::backtrack_stackpointer(), SCRATCH_REGISTER);
        } else {
            Assembler::subq_ps::<Register, Immediate>(
                &raw mut (*this).masm as *mut Assembler,
                RSP,
                Immediate::new(2 * SYSTEM_POINTER_SIZE),
            );
        }
        // Skip the JS stack guard check for patterns whose register file fits within
        // the stack limit's guaranteed slack: allocating it then can never push the
        // stack past the point the check would catch, so the check is pure overhead
        // on every match. This is the same slack that lets optimized JS elide the
        // entry stack check for small leaf frames (see the static_assert and
        // CodeGenerator::should_apply_offset_to_stack_check).
        const { assert!(32 * SYSTEM_POINTER_SIZE <= STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES) };
        if (*this).num_registers > MAX_REGISTERS_WITHOUT_STACK_CHECK {
            // Check if we have space on the stack for registers.
            let mut stack_limit_hit = Label::new();
            let mut stack_ok = Label::new();
            let stack_limit = ExternalReference::address_of_jslimit(Self::isolate(this));
            // Use rax as scratch here to keep the parameter registers (input_end is
            // r9 under the Windows ABI) live for the input position setup after
            // stack_ok.
            Assembler::movq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RAX, RSP);
            MacroAssembler::move_external_reference(&raw mut (*this).masm, SCRATCH_REGISTER, stack_limit);
            Assembler::subq_ps::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RAX, {
                rt::local!(v = Operand::construct(SCRATCH_REGISTER, 0));
                *v
            });
            let extra_space_for_variables = Immediate::new((*this).num_registers.wrapping_mul(SYSTEM_POINTER_SIZE));
            // Handle it if the stack pointer is already below the stack limit.
            Assembler::j(
                &raw mut (*this).masm as *mut Assembler,
                Condition::below_equal,
                &raw mut stack_limit_hit,
                LabelDistance::Near,
            );
            // Check if there is room for the variable number of registers above
            // the stack limit.
            Assembler::cmpq::<Register, Immediate>(
                &raw mut (*this).masm as *mut Assembler,
                RAX,
                extra_space_for_variables,
            );
            Assembler::j(
                &raw mut (*this).masm as *mut Assembler,
                Condition::above_equal,
                &raw mut stack_ok,
                LabelDistance::Far,
            );
            // Exit with OutOfMemory exception. There is not enough space on the stack
            // for our working registers.
            MacroAssembler::move_(&raw mut (*this).masm, RAX, NativeRegExpMacroAssemblerResult::EXCEPTION as isize);
            Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut return_rax, LabelDistance::Far);
            Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut stack_limit_hit);
            MacroAssembler::move_heap_object(
                &raw mut (*this).masm,
                Self::code_object_pointer(),
                MacroAssemblerBase::code_object(&raw const (*this).masm.base.base.base),
                RelocInfoMode::FULL_EMBEDDED_OBJECT,
            );
            // Without a backtrack stack, backtrack_stackpointer() was never
            // initialized above; storing it would corrupt the saved stack pointer
            // (regexp::StackScope verifies it is unchanged across the exec call).
            if RegExpMacroAssembler::backtrack_stack_used(this as *const RegExpMacroAssembler) {
                Self::store_regexp_stack_pointer_to_memory(this, Self::backtrack_stackpointer());
            }
            // call_check_stack_guard_state preserves no registers beside rbp and rsp.
            Self::call_check_stack_guard_state(this, extra_space_for_variables);
            Assembler::testq_register::<Register>(&raw mut (*this).masm as *mut Assembler, RAX, RAX);
            // If returned value is non-zero, we exit with the returned value as result.
            Assembler::j(
                &raw mut (*this).masm as *mut Assembler,
                Condition::not_zero,
                &raw mut return_rax,
                LabelDistance::Far,
            );
            if RegExpMacroAssembler::backtrack_stack_used(this as *const RegExpMacroAssembler) {
                Self::load_regexp_stack_pointer_from_memory(this, Self::backtrack_stackpointer());
            }
            // The stack guard call clobbered all registers. Reload the parameter
            // registers used below for the input position setup.
            Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, (*C_ARG_REGS.p())[1], {
                rt::local!(v = Operand::construct(RBP, Self::START_INDEX_OFFSET));
                *v
            });
            Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, (*C_ARG_REGS.p())[2], {
                rt::local!(v = Operand::construct(RBP, Self::INPUT_START_OFFSET));
                *v
            });
            Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, (*C_ARG_REGS.p())[3], {
                rt::local!(v = Operand::construct(RBP, Self::INPUT_END_OFFSET));
                *v
            });
            Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut stack_ok);
        }
        // Allocate space on stack for registers.
        MacroAssembler::allocate_stack_space_i32(
            &raw mut (*this).masm,
            (*this).num_registers.wrapping_mul(SYSTEM_POINTER_SIZE),
        );
        Assembler::movq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RAX, (*C_ARG_REGS.p())[1]);
        Assembler::movq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RSI, (*C_ARG_REGS.p())[3]);
        Assembler::movq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDI, (*C_ARG_REGS.p())[2]);
        Assembler::subq_ps::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDI, RSI);
        // Initialize the code object pointer here, ahead of the flag-sensitive region
        // below: Move may expand to more than a single flag-neutral instruction.
        MacroAssembler::move_heap_object(
            &raw mut (*this).masm,
            Self::code_object_pointer(),
            MacroAssemblerBase::code_object(&raw const (*this).masm.base.base.base),
            RelocInfoMode::FULL_EMBEDDED_OBJECT,
        );
        // Set rax to the address of the char before the start of the string
        // (effectively string position -1). negq also sets ZF iff start_index == 0.
        // Only leaq and movq follow before the at-start branch consumes ZF, and both
        // are flag-neutral on x86-64, so the flag survives.
        Assembler::negq(&raw mut (*this).masm as *mut Assembler, RAX);
        Assembler::leaq(&raw mut (*this).masm as *mut Assembler, RAX, {
            rt::local!(
                v = Operand::construct_with_index(
                    RDI,
                    RAX,
                    Self::char_size_scale_factor(this),
                    RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler).wrapping_neg()
                )
            );
            *v
        });
        // Store this value in a local variable, for use when clearing
        // position registers.
        Assembler::movq::<Operand, Register>(
            &raw mut (*this).masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
                *v
            },
            RAX,
        );
        let mut load_char_start_regexp = Label::new(); // Execution restarts here for global regexps.
        let mut start_regexp = Label::new();
        // Load newline if index is at start, previous character otherwise.
        // ZF is still set from the negq of start_index above.
        Assembler::j(
            &raw mut (*this).masm as *mut Assembler,
            Condition::not_zero,
            &raw mut load_char_start_regexp,
            LabelDistance::Near,
        );
        MacroAssembler::move_(&raw mut (*this).masm, Self::current_character(), b'\n' as isize);
        Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut start_regexp, LabelDistance::Near);
        // Global regexp restarts matching here.
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut load_char_start_regexp);
        // Load previous char as initial value of current character register.
        Self::load_current_character_unchecked(this, -1, 1);
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut start_regexp);
        // Initialize on-stack registers.
        if (*this).num_saved_registers > 0 {
            // Fill saved registers with initial value = start offset - 1.
            // Fill in stack push order (high to low) to avoid touching an unwritten
            // guard page before the previous one, which is a problem on Windows.
            if (*this).num_saved_registers > 8 {
                let mut start_offset = Self::REGISTER_ZERO_OFFSET;
                let mut remaining = (*this).num_saved_registers;
                // Emit individual stores for the remainder to align to 4.
                let mut i = remaining % 4;
                while i > 0 {
                    Assembler::movq::<Operand, Register>(
                        &raw mut (*this).masm as *mut Assembler,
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
                MacroAssembler::move_(&raw mut (*this).masm, R9, start_offset as isize);
                let mut init_loop = Label::new();
                Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut init_loop);
                Assembler::movq::<Operand, Register>(
                    &raw mut (*this).masm as *mut Assembler,
                    {
                        rt::local!(v = Operand::construct_with_index(RBP, R9, ScaleFactor::times_1, 0));
                        *v
                    },
                    RAX,
                );
                Assembler::movq::<Operand, Register>(
                    &raw mut (*this).masm as *mut Assembler,
                    {
                        rt::local!(
                            v = Operand::construct_with_index(RBP, R9, ScaleFactor::times_1, -SYSTEM_POINTER_SIZE)
                        );
                        *v
                    },
                    RAX,
                );
                Assembler::movq::<Operand, Register>(
                    &raw mut (*this).masm as *mut Assembler,
                    {
                        rt::local!(
                            v = Operand::construct_with_index(RBP, R9, ScaleFactor::times_1, -2 * SYSTEM_POINTER_SIZE)
                        );
                        *v
                    },
                    RAX,
                );
                Assembler::movq::<Operand, Register>(
                    &raw mut (*this).masm as *mut Assembler,
                    {
                        rt::local!(
                            v = Operand::construct_with_index(RBP, R9, ScaleFactor::times_1, -3 * SYSTEM_POINTER_SIZE)
                        );
                        *v
                    },
                    RAX,
                );
                Assembler::subq_ps::<Register, Immediate>(
                    &raw mut (*this).masm as *mut Assembler,
                    R9,
                    Immediate::new(4 * SYSTEM_POINTER_SIZE),
                );
                Assembler::cmpq::<Register, Immediate>(
                    &raw mut (*this).masm as *mut Assembler,
                    R9,
                    Immediate::new(start_offset.wrapping_sub(remaining.wrapping_mul(SYSTEM_POINTER_SIZE))),
                );
                Assembler::j(
                    &raw mut (*this).masm as *mut Assembler,
                    Condition::greater,
                    &raw mut init_loop,
                    LabelDistance::Near,
                );
            } else {
                // Unroll the loop.
                for i in 0..(*this).num_saved_registers {
                    Assembler::movq::<Operand, Register>(
                        &raw mut (*this).masm as *mut Assembler,
                        Self::register_location(this, i),
                        RAX,
                    );
                }
            }
        }
        if RegExpMacroAssembler::backtrack_stack_used(this as *const RegExpMacroAssembler)
            && !RegExpMacroAssembler::fail_label(this as *const RegExpMacroAssembler).is_null()
        {
            // Push the fail label (see set_fail_label / prologue_pushes_fail_label).
            // Global matches re-enter here per iteration, each having restored the
            // stack to base via pop_regexp_base_pointer first, so it is refreshed.
            Self::push_backtrack(this, RegExpMacroAssembler::fail_label(this as *const RegExpMacroAssembler));
        }
        Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut (*this).start_label, LabelDistance::Far);
        // Exit code:
        if (*this).success_label.is_linked() {
            // Save captures when successful.
            Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut (*this).success_label);
            if (*this).num_saved_registers > 0 {
                // copy captures to output
                Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RDX, {
                    rt::local!(v = Operand::construct(RBP, Self::START_INDEX_OFFSET));
                    *v
                });
                Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RBX, {
                    rt::local!(v = Operand::construct(RBP, Self::REGISTER_OUTPUT_OFFSET));
                    *v
                });
                Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RCX, {
                    rt::local!(v = Operand::construct(RBP, Self::INPUT_END_OFFSET));
                    *v
                });
                Assembler::subq_ps::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RCX, {
                    rt::local!(v = Operand::construct(RBP, Self::INPUT_START_OFFSET));
                    *v
                });
                if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) == RegExpMacroAssembler::UC16 {
                    Assembler::leaq(&raw mut (*this).masm as *mut Assembler, RCX, {
                        rt::local!(v = Operand::construct_with_index(RCX, RDX, Self::char_size_scale_factor(this), 0));
                        *v
                    });
                } else {
                    Assembler::addq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RCX, RDX);
                }
                for i in 0..(*this).num_saved_registers {
                    Assembler::movq::<Register, Operand>(
                        &raw mut (*this).masm as *mut Assembler,
                        RAX,
                        Self::register_location(this, i),
                    );
                    if i == 0
                        && RegExpMacroAssembler::global_with_zero_length_check(this as *const RegExpMacroAssembler)
                    {
                        // Keep capture start in rdx for the zero-length check later.
                        Assembler::movq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDX, RAX);
                    }
                    Assembler::addq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RAX, RCX); // Convert to index from start, not end.
                    if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) == RegExpMacroAssembler::UC16 {
                        Assembler::sarq_register(&raw mut (*this).masm as *mut Assembler, RAX, Immediate::new(1)); // Convert byte index to character index.
                    }
                    Assembler::movl::<Operand, Register>(
                        &raw mut (*this).masm as *mut Assembler,
                        {
                            rt::local!(v = Operand::construct(RBX, i.wrapping_mul(INT_SIZE)));
                            *v
                        },
                        RAX,
                    );
                }
            }
            if RegExpMacroAssembler::global(this as *const RegExpMacroAssembler) {
                // Restart matching if the regular expression is flagged as global.
                // Increment success counter.
                Assembler::incq::<Operand>(&raw mut (*this).masm as *mut Assembler, {
                    rt::local!(v = Operand::construct(RBP, Self::SUCCESSFUL_CAPTURES_OFFSET));
                    *v
                });
                // Capture results have been stored, so the number of remaining global
                // output registers is reduced by the number of stored captures.
                Assembler::movsxlq_operand(&raw mut (*this).masm as *mut Assembler, RCX, {
                    rt::local!(v = Operand::construct(RBP, Self::NUM_OUTPUT_REGISTERS_OFFSET));
                    *v
                });
                Assembler::subq_ps::<Register, Immediate>(
                    &raw mut (*this).masm as *mut Assembler,
                    RCX,
                    Immediate::new((*this).num_saved_registers),
                );
                // Check whether we have enough room for another set of capture results.
                Assembler::cmpq::<Register, Immediate>(
                    &raw mut (*this).masm as *mut Assembler,
                    RCX,
                    Immediate::new((*this).num_saved_registers),
                );
                Assembler::j(
                    &raw mut (*this).masm as *mut Assembler,
                    Condition::less,
                    &raw mut (*this).exit_label,
                    LabelDistance::Far,
                );
                Assembler::movq::<Operand, Register>(
                    &raw mut (*this).masm as *mut Assembler,
                    {
                        rt::local!(v = Operand::construct(RBP, Self::NUM_OUTPUT_REGISTERS_OFFSET));
                        *v
                    },
                    RCX,
                );
                // Advance the location for output.
                Assembler::addq::<Operand, Immediate>(
                    &raw mut (*this).masm as *mut Assembler,
                    {
                        rt::local!(v = Operand::construct(RBP, Self::REGISTER_OUTPUT_OFFSET));
                        *v
                    },
                    Immediate::new((*this).num_saved_registers.wrapping_mul(INT_SIZE)),
                );
                if RegExpMacroAssembler::backtrack_stack_used(this as *const RegExpMacroAssembler) {
                    // Restore the original regexp stack pointer value (effectively, pop the
                    // stored base pointer).
                    Self::pop_regexp_base_pointer(this, Self::backtrack_stackpointer(), SCRATCH_REGISTER);
                }
                let mut reload_string_start_minus_one = Label::new();
                if RegExpMacroAssembler::global_with_zero_length_check(this as *const RegExpMacroAssembler) {
                    // Special case for zero-length matches.
                    // rdx: capture start index
                    Assembler::cmpq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RDI, RDX);
                    // Not a zero-length match, restart.
                    Assembler::j(
                        &raw mut (*this).masm as *mut Assembler,
                        Condition::not_equal,
                        &raw mut reload_string_start_minus_one,
                        LabelDistance::Near,
                    );
                    // rdi (offset from the end) is zero if we already reached the end.
                    Assembler::testq_register::<Register>(&raw mut (*this).masm as *mut Assembler, RDI, RDI);
                    Assembler::j(
                        &raw mut (*this).masm as *mut Assembler,
                        Condition::zero,
                        &raw mut (*this).exit_label,
                        LabelDistance::Near,
                    );
                    // Advance current position after a zero-length match.
                    let mut advance = Label::new();
                    Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut advance);
                    if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) == RegExpMacroAssembler::UC16 {
                        Assembler::addq::<Register, Immediate>(
                            &raw mut (*this).masm as *mut Assembler,
                            RDI,
                            Immediate::new(2),
                        );
                    } else {
                        Assembler::incq::<Register>(&raw mut (*this).masm as *mut Assembler, RDI);
                    }
                    if RegExpMacroAssembler::global_unicode(this as *const RegExpMacroAssembler) {
                        RegExpMacroAssembler::check_not_in_surrogate_pair(
                            this as *mut RegExpMacroAssembler,
                            0,
                            &raw mut advance,
                        );
                    }
                }
                Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut reload_string_start_minus_one);
                // Prepare rax to initialize registers with its value in the next run.
                // Must be immediately before the jump to avoid clobbering.
                Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RAX, {
                    rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
                    *v
                });
                Assembler::jmp(
                    &raw mut (*this).masm as *mut Assembler,
                    &raw mut load_char_start_regexp,
                    LabelDistance::Far,
                );
            } else {
                MacroAssembler::move_(&raw mut (*this).masm, RAX, NativeRegExpMacroAssemblerResult::SUCCESS as isize);
            }
        }
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut (*this).exit_label);
        if RegExpMacroAssembler::global(this as *const RegExpMacroAssembler) {
            // Return the number of successful captures.
            Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RAX, {
                rt::local!(v = Operand::construct(RBP, Self::SUCCESSFUL_CAPTURES_OFFSET));
                *v
            });
        }
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut return_rax);
        if RegExpMacroAssembler::backtrack_stack_used(this as *const RegExpMacroAssembler) {
            // Restore the original regexp stack pointer value (effectively, pop the
            // stored base pointer).
            Self::pop_regexp_base_pointer(this, Self::backtrack_stackpointer(), SCRATCH_REGISTER);
        }
        // Restore callee save register.
        Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, R12, {
            rt::local!(v = Operand::construct(RBP, Self::BACKUP_R12_OFFSET));
            *v
        });
        Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RBX, {
            rt::local!(v = Operand::construct(RBP, Self::BACKUP_RBX_OFFSET));
            *v
        });
        MacroAssembler::leave_frame(&raw mut (*this).masm, StackFrame::IRREGEXP);
        Assembler::ret(&raw mut (*this).masm as *mut Assembler, 0);
        // Backtrack code (branch target for conditional backtracks).
        if (*this).backtrack_label.is_linked() {
            Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut (*this).backtrack_label);
            if RegExpMacroAssembler::backtrack_stack_used(this as *const RegExpMacroAssembler) {
                Self::emit_backtrack(this);
            } else {
                // Nothing was pushed, so the only possible backtrack target is the fail
                // label. Fail directly instead of popping a stack that was never set
                // up. Reached e.g. by the bounds check of a single character class like
                // /[abc]/.
                Self::fail(this);
            }
        }
        let mut exit_with_exception = Label::new();
        // Preempt-code.
        if (*this).check_preempt_label.is_linked() {
            Self::safe_call_target(this, &raw mut (*this).check_preempt_label);
            // Only emit_backtrack() (which pops the backtrack stack) links this label,
            // so a linked preempt target implies the backtrack stack is live and its
            // pointer is initialized for the store/reload below.
            Assembler::pushq(&raw mut (*this).masm as *mut Assembler, RDI);
            Self::store_regexp_stack_pointer_to_memory(this, Self::backtrack_stackpointer());
            Self::call_check_stack_guard_state(this, Immediate::new(0));
            Assembler::testq_register::<Register>(&raw mut (*this).masm as *mut Assembler, RAX, RAX);
            // If returning non-zero, we should end execution with the given
            // result as return value.
            Assembler::j(
                &raw mut (*this).masm as *mut Assembler,
                Condition::not_zero,
                &raw mut return_rax,
                LabelDistance::Far,
            );
            // Restore registers.
            MacroAssembler::move_heap_object(
                &raw mut (*this).masm,
                Self::code_object_pointer(),
                MacroAssemblerBase::code_object(&raw const (*this).masm.base.base.base),
                RelocInfoMode::FULL_EMBEDDED_OBJECT,
            );
            Assembler::popq(&raw mut (*this).masm as *mut Assembler, RDI);
            Self::load_regexp_stack_pointer_from_memory(this, Self::backtrack_stackpointer());
            // String might have moved: Reload esi from frame.
            Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RSI, {
                rt::local!(v = Operand::construct(RBP, Self::INPUT_END_OFFSET));
                *v
            });
            Self::safe_return(this);
        }
        // Backtrack stack overflow code.
        if (*this).stack_overflow_label.is_linked() {
            Self::safe_call_target(this, &raw mut (*this).stack_overflow_label);
            // Reached if the backtrack-stack limit has been hit.

            Self::push_caller_saved_registers(this);
            // Call grow_stack(isolate).

            Self::store_regexp_stack_pointer_to_memory(this, Self::backtrack_stackpointer());
            MacroAssembler::prepare_call_c_function(&raw mut (*this).masm, GET_CODE_NUM_ARGUMENTS);
            MacroAssembler::load_address(
                &raw mut (*this).masm,
                (*C_ARG_REGS.p())[0],
                ExternalReference::isolate_address_with_isolate(Self::isolate(this)),
            );
            let grow_stack = ExternalReference::re_grow_stack();
            Self::call_c_function_from_irregexp_code(this, grow_stack, GET_CODE_NUM_ARGUMENTS);
            // If nullptr is returned, we have failed to grow the stack, and must exit
            // with a stack-overflow exception.
            Assembler::testq_register::<Register>(&raw mut (*this).masm as *mut Assembler, RAX, RAX);
            Assembler::j(
                &raw mut (*this).masm as *mut Assembler,
                Condition::equal,
                &raw mut exit_with_exception,
                LabelDistance::Far,
            );
            Self::pop_caller_saved_registers(this);
            // Otherwise use return value as new stack pointer.
            Assembler::movq::<Register, Register>(
                &raw mut (*this).masm as *mut Assembler,
                Self::backtrack_stackpointer(),
                RAX,
            );
            // Restore saved registers and continue.
            MacroAssembler::move_heap_object(
                &raw mut (*this).masm,
                Self::code_object_pointer(),
                MacroAssemblerBase::code_object(&raw const (*this).masm.base.base.base),
                RelocInfoMode::FULL_EMBEDDED_OBJECT,
            );
            Self::safe_return(this);
        }
        if exit_with_exception.is_linked() {
            // If any of the code above needed to exit with an exception.
            Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut exit_with_exception);
            // Exit with Result EXCEPTION(-1) to signal thrown exception.
            MacroAssembler::move_(&raw mut (*this).masm, RAX, NativeRegExpMacroAssemblerResult::EXCEPTION as isize);
            Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut return_rax, LabelDistance::Far);
        }
        if (*this).fallback_label.is_linked() {
            Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut (*this).fallback_label);
            MacroAssembler::move_(
                &raw mut (*this).masm,
                RAX,
                NativeRegExpMacroAssemblerResult::FALLBACK_TO_EXPERIMENTAL as isize,
            );
            Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut return_rax, LabelDistance::Far);
        }
        Self::fixup_code_relative_positions(this);
        let mut code_desc = CodeDesc::new();
        let isolate = Self::isolate(this);
        Assembler::get_code_isolate(&raw mut (*this).masm.base.base.base.base, isolate, &raw mut code_desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const code_desc, CodeKind::REGEXP));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(CodeBuilder::set_empty_source_position_table(
                CodeBuilder::set_self_reference(
                    t,
                    Handle::<Object>::from_handle::<HeapObject>(MacroAssemblerBase::code_object(
                        &raw const (*this).masm.base.base.base,
                    )),
                ),
            )))
        };
        RegExpMacroAssembler::log_code(this as *mut RegExpMacroAssembler, isolate, code, re_data, flags);
        cast::<DirectHandle<Code>, DirectHandle<HeapObject>, HeapObject, Code>(code)
    }
}

/// Skip the JS stack guard check for patterns whose register file fits within
/// the stack limit's guaranteed slack: allocating it then can never push the
/// stack past the point the check would catch, so the check is pure overhead
/// on every match. This is the same slack that lets optimized JS elide the
/// entry stack check for small leaf frames (see the static_assert and
/// CodeGenerator::should_apply_offset_to_stack_check).
pub const MAX_REGISTERS_WITHOUT_STACK_CHECK: i32 = 32;

pub const GET_CODE_NUM_ARGUMENTS: i32 = 1;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn go_to(this: *mut Self, to: *mut Label) {
        Assembler::jmp(
            &raw mut (*this).masm as *mut Assembler,
            if !to.is_null() { to } else { &raw mut (*this).backtrack_label },
            LabelDistance::Far,
        );
    }

    pub unsafe fn if_register_ge(this: *mut Self, reg: i32, comparand: i32, if_ge: *mut Label) {
        Assembler::cmpq::<Operand, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            Self::register_location(this, reg),
            Immediate::new(comparand),
        );
        Self::branch_or_backtrack(this, Condition::greater_equal, if_ge);
    }

    pub unsafe fn if_register_lt(this: *mut Self, reg: i32, comparand: i32, if_lt: *mut Label) {
        Assembler::cmpq::<Operand, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            Self::register_location(this, reg),
            Immediate::new(comparand),
        );
        Self::branch_or_backtrack(this, Condition::less, if_lt);
    }

    pub unsafe fn if_register_eq_pos(this: *mut Self, reg: i32, if_eq: *mut Label) {
        Assembler::cmpq::<Register, Operand>(
            &raw mut (*this).masm as *mut Assembler,
            RDI,
            Self::register_location(this, reg),
        );
        Self::branch_or_backtrack(this, Condition::equal, if_eq);
    }

    pub unsafe fn implementation(this: *mut Self) -> IrregexpImplementation {
        IrregexpImplementation::X64Implementation
    }

    pub unsafe fn pop_current_position(this: *mut Self) { Self::pop(this, RDI); }

    pub unsafe fn pop_register(this: *mut Self, register_index: i32) {
        Self::pop(this, RAX);
        Assembler::movq::<Operand, Register>(
            &raw mut (*this).masm as *mut Assembler,
            Self::register_location(this, register_index),
            RAX,
        );
    }

    pub unsafe fn push_backtrack(this: *mut Self, label: *mut Label) {
        Self::push_label(this, label);
        Self::check_stack_limit(this);
    }

    pub unsafe fn push_current_position(this: *mut Self) {
        Self::push(this, RDI);
        Self::check_stack_limit(this);
    }

    pub unsafe fn push_register(this: *mut Self, register_index: i32, check_stack_limit: StackCheckFlag) {
        Assembler::movq::<Register, Operand>(
            &raw mut (*this).masm as *mut Assembler,
            RAX,
            Self::register_location(this, register_index),
        );
        Self::push(this, RAX);
        if matches!(check_stack_limit, StackCheckFlag::CheckStackLimit) {
            Self::check_stack_limit(this);
        } else if FlagValues::SLOW_DEBUG_CODE.to_bool() {
            Self::assert_above_stack_limit_minus_slack(this);
        }
    }

    pub unsafe fn read_current_position_from_register(this: *mut Self, reg: i32) {
        Assembler::movq::<Register, Operand>(
            &raw mut (*this).masm as *mut Assembler,
            RDI,
            Self::register_location(this, reg),
        );
    }

    #[inline]
    pub unsafe fn read_position_from_register(this: *mut Self, dst: Register, reg: i32) {
        Assembler::movq::<Register, Operand>(
            &raw mut (*this).masm as *mut Assembler,
            dst,
            Self::register_location(this, reg),
        );
    }

    /// Preserves a position-independent representation of the stack pointer in reg:
    /// reg = top - sp.
    pub unsafe fn write_stack_pointer_to_register(this: *mut Self, reg: i32) {
        RegExpMacroAssembler::set_backtrack_stack_used(this as *mut RegExpMacroAssembler);
        Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct(Self::regexp_stack(), Stack::MEMORY_TOP_OFFSET));
            *v
        });
        Assembler::subq_ps::<Register, Register>(
            &raw mut (*this).masm as *mut Assembler,
            RAX,
            Self::backtrack_stackpointer(),
        );
        Assembler::movq::<Operand, Register>(
            &raw mut (*this).masm as *mut Assembler,
            Self::register_location(this, reg),
            RAX,
        );
    }

    pub unsafe fn read_stack_pointer_from_register(this: *mut Self, reg: i32) {
        RegExpMacroAssembler::set_backtrack_stack_used(this as *mut RegExpMacroAssembler);
        Assembler::movq::<Register, Operand>(
            &raw mut (*this).masm as *mut Assembler,
            Self::backtrack_stackpointer(),
            {
                rt::local!(v = Operand::construct(Self::regexp_stack(), Stack::MEMORY_TOP_OFFSET));
                *v
            },
        );
        Assembler::subq_ps::<Register, Operand>(
            &raw mut (*this).masm as *mut Assembler,
            Self::backtrack_stackpointer(),
            Self::register_location(this, reg),
        );
    }

    pub unsafe fn set_current_position_from_end(this: *mut Self, by: i32) {
        let mut after_position = Label::new();
        MacroAssembler::cmpq(
            &raw mut (*this).masm,
            RDI,
            by.wrapping_neg().wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
        );
        Assembler::j(
            &raw mut (*this).masm as *mut Assembler,
            Condition::greater_equal,
            &raw mut after_position,
            LabelDistance::Near,
        );
        MacroAssembler::move_(
            &raw mut (*this).masm,
            RDI,
            by.wrapping_neg().wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler))
                as isize,
        );
        // On RegExp code entry (where this operation is used), the character before
        // the current position is expected to be already loaded.
        // We have advanced the position, so it's safe to read backwards.
        Self::load_current_character_unchecked(this, -1, 1);
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut after_position);
    }

    pub unsafe fn set_register(this: *mut Self, register_index: i32, to: i32) {
        Assembler::movq::<Operand, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            Self::register_location(this, register_index),
            Immediate::new(to),
        );
    }

    pub unsafe fn succeed(this: *mut Self) -> bool {
        Assembler::jmp(&raw mut (*this).masm as *mut Assembler, &raw mut (*this).success_label, LabelDistance::Far);
        RegExpMacroAssembler::global(this as *const RegExpMacroAssembler)
    }

    pub unsafe fn write_current_position_to_register(this: *mut Self, reg: i32, cp_offset: i32) {
        if cp_offset == 0 {
            Assembler::movq::<Operand, Register>(
                &raw mut (*this).masm as *mut Assembler,
                Self::register_location(this, reg),
                RDI,
            );
        } else {
            Assembler::leaq(&raw mut (*this).masm as *mut Assembler, RAX, {
                rt::local!(
                    v = Operand::construct(
                        RDI,
                        cp_offset.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler))
                    )
                );
                *v
            });
            Assembler::movq::<Operand, Register>(
                &raw mut (*this).masm as *mut Assembler,
                Self::register_location(this, reg),
                RAX,
            );
        }
    }

    pub unsafe fn clear_registers(this: *mut Self, reg_from: i32, reg_to: i32) {
        Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
            *v
        });
        let mut reg = reg_from;
        while reg <= reg_to {
            Assembler::movq::<Operand, Register>(
                &raw mut (*this).masm as *mut Assembler,
                Self::register_location(this, reg),
                RAX,
            );
            reg = reg.wrapping_add(1);
        }
    }

    // Private methods:

    pub unsafe fn call_check_stack_guard_state(this: *mut Self, extra_space: Immediate) {
        // This function call preserves no register values. Caller should
        // store anything volatile in a C call or overwritten by this function.
        MacroAssembler::prepare_call_c_function(&raw mut (*this).masm, CALL_CHECK_STACK_GUARD_STATE_NUM_ARGUMENTS);
        // Fourth argument: Extra space for variables.
        Assembler::movq::<Register, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            (*C_ARG_REGS.p())[3],
            extra_space,
        );
        // Third argument: RegExp code frame pointer.
        Assembler::movq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, (*C_ARG_REGS.p())[2], RBP);
        // Second argument: InstructionStream of self.
        Assembler::movq::<Register, Register>(
            &raw mut (*this).masm as *mut Assembler,
            (*C_ARG_REGS.p())[1],
            Self::code_object_pointer(),
        );
        // First argument: Next address on the stack (will be address of
        // return address).
        Assembler::leaq(&raw mut (*this).masm as *mut Assembler, (*C_ARG_REGS.p())[0], {
            rt::local!(v = Operand::construct(RSP, -SYSTEM_POINTER_SIZE));
            *v
        });
        let stack_check = ExternalReference::re_check_stack_guard_state();
        Self::call_c_function_from_irregexp_code(this, stack_check, CALL_CHECK_STACK_GUARD_STATE_NUM_ARGUMENTS);
    }
}

/// This function call preserves no register values. Caller should
/// store anything volatile in a C call or overwritten by this function.
pub const CALL_CHECK_STACK_GUARD_STATE_NUM_ARGUMENTS: i32 = 4;

/// Helper function for reading a value out of a stack frame.
pub unsafe fn frame_entry_i32(re_frame: usize, frame_offset: i32) -> *mut i32 {
    memory::<i32>(re_frame.wrapping_add(frame_offset as usize))
}

pub unsafe fn frame_entry_isolate(re_frame: usize, frame_offset: i32) -> *mut *mut Isolate {
    memory::<i32>(re_frame.wrapping_add(frame_offset as usize)) as *mut *mut Isolate
}

pub unsafe fn frame_entry_address<T: Copy>(re_frame: usize, frame_offset: i32) -> *mut T {
    re_frame.wrapping_add(frame_offset as usize) as *mut T
}

impl RegExpMacroAssemblerX64 {
    /// Called from RegExp if the stack-guard is triggered.
    /// If the code object is relocated, the return address is fixed before
    /// returning.
    /// {raw_code} is an Address because this is called via ExternalReference.
    pub unsafe fn check_stack_guard_state(
        return_address: *mut usize,
        raw_code: usize,
        re_frame: usize,
        extra_space: usize,
    ) -> i32 {
        let re_code = sbx_cast::<TrustedObject, InstructionStream, CastTraitsInstructionStream>(trusted_cast::<
            TaggedObject,
            Tagged<TrustedObject>,
            TrustedObject,
            Object,
        >(
            TaggedObject::with_o(raw_code),
        ));
        NativeRegExpMacroAssembler::check_stack_guard_state(
            *frame_entry_isolate(re_frame, Self::ISOLATE_OFFSET),
            *frame_entry_i32(re_frame, Self::START_INDEX_OFFSET),
            RegExpCallOrigin::call_origin(*frame_entry_i32(re_frame, Self::DIRECT_CALL_OFFSET)),
            return_address,
            re_code,
            frame_entry_address::<usize>(re_frame, Self::INPUT_STRING_OFFSET),
            frame_entry_address::<*const u8>(re_frame, Self::INPUT_START_OFFSET),
            frame_entry_address::<*const u8>(re_frame, Self::INPUT_END_OFFSET),
            extra_space,
        )
    }

    /// The rbp-relative location of a regexp register.
    pub unsafe fn register_location(this: *mut Self, register_index: i32) -> Operand {
        if (*this).num_registers <= register_index {
            (*this).num_registers = register_index.wrapping_add(1);
        }
        {
            rt::local!(
                v = Operand::construct(
                    RBP,
                    Self::REGISTER_ZERO_OFFSET.wrapping_sub(register_index.wrapping_mul(SYSTEM_POINTER_SIZE))
                )
            );
            *v
        }
    }

    /// Checks whether the given offset from the current position is before
    /// the end of the string.
    pub unsafe fn check_position(this: *mut Self, cp_offset: i32, on_outside_input: *mut Label) {
        if cp_offset >= 0 {
            MacroAssembler::cmp(
                &raw mut (*this).masm,
                RDI,
                (-cp_offset).wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
            );
            Self::branch_or_backtrack(this, Condition::greater_equal, on_outside_input);
        } else {
            Assembler::leaq(&raw mut (*this).masm as *mut Assembler, RAX, {
                rt::local!(
                    v = Operand::construct(
                        RDI,
                        cp_offset.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler))
                    )
                );
                *v
            });
            Assembler::cmpq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RAX, {
                rt::local!(v = Operand::construct(RBP, Self::STRING_START_MINUS_ONE_OFFSET));
                *v
            });
            Self::branch_or_backtrack(this, Condition::less_equal, on_outside_input);
        }
    }

    /// Equivalent to a conditional branch to the label, unless the label
    /// is nullptr, in which case it is a conditional Backtrack.
    pub unsafe fn branch_or_backtrack(this: *mut Self, condition: Condition, to: *mut Label) {
        Assembler::j(
            &raw mut (*this).masm as *mut Assembler,
            condition,
            if !to.is_null() { to } else { &raw mut (*this).backtrack_label },
            LabelDistance::Far,
        );
    }

    /// Call and return internally in the generated code in a way that
    /// is GC-safe (i.e., doesn't leave absolute code addresses on the stack)
    #[inline]
    pub unsafe fn safe_call(this: *mut Self, to: *mut Label) {
        Assembler::call(&raw mut (*this).masm as *mut Assembler, to);
    }

    #[inline]
    pub unsafe fn safe_call_target(this: *mut Self, label: *mut Label) {
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, label);
        Assembler::subq_ps::<Operand, Register>(
            &raw mut (*this).masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            Self::code_object_pointer(),
        );
    }

    #[inline]
    pub unsafe fn safe_return(this: *mut Self) {
        Assembler::addq::<Operand, Register>(
            &raw mut (*this).masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            Self::code_object_pointer(),
        );
        Assembler::ret(&raw mut (*this).masm as *mut Assembler, 0);
    }

    /// Pushes the value of a register on the backtrack stack. Decrements the
    /// backtrack_stackpointer by a word size and stores the register's value
    /// there.
    #[inline]
    pub unsafe fn push(this: *mut Self, source: Register) {
        RegExpMacroAssembler::set_backtrack_stack_used(this as *mut RegExpMacroAssembler);
        // Notice: This updates flags, unlike normal Push.
        Assembler::subq_ps::<Register, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            Self::backtrack_stackpointer(),
            Immediate::new(INT_SIZE),
        );
        Assembler::movl::<Operand, Register>(
            &raw mut (*this).masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(Self::backtrack_stackpointer(), 0));
                *v
            },
            source,
        );
    }

    pub unsafe fn fixup_code_relative_positions(this: *mut Self) {
        for position in rt::values(
            ZoneVector::<i32>::begin(&raw mut (*this).code_relative_fixup_positions),
            ZoneVector::<i32>::end(&raw mut (*this).code_relative_fixup_positions),
        ) {
            // The position succeeds a relative label offset from position.
            // Patch the relative offset to be relative to the InstructionStream object
            // pointer instead.
            let patch_position = position.wrapping_sub(INT_SIZE);
            let offset = Assembler::long_at(&raw mut (*this).masm.base.base.base.base, patch_position) as i32;
            Assembler::long_at_put(
                &raw mut (*this).masm.base.base.base.base,
                patch_position,
                offset
                    .wrapping_add(position)
                    .wrapping_add(InstructionStream::HEADER_SIZE as i32)
                    .wrapping_sub(HEAP_OBJECT_TAG) as u32,
            );
        }
        ZoneVector::<i32>::clear(&raw mut (*this).code_relative_fixup_positions);
    }

    /// Pushes the InstructionStream object relative offset of a label on the
    /// backtrack stack (i.e., a backtrack target). Decrements the
    /// backtrace_stackpointer by a word size and stores the value there.
    #[inline]
    pub unsafe fn push_label(this: *mut Self, backtrack_target: *mut Label) {
        RegExpMacroAssembler::set_backtrack_stack_used(this as *mut RegExpMacroAssembler);
        Assembler::subq_ps::<Register, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            Self::backtrack_stackpointer(),
            Immediate::new(INT_SIZE),
        );
        Assembler::movl_operand(
            &raw mut (*this).masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(Self::backtrack_stackpointer(), 0));
                *v
            },
            backtrack_target,
        );
        Self::mark_position_for_code_relative_fixup(this);
    }

    /// Pops a value from the backtrack stack. Reads the word at the
    /// backtrack_stackpointer and increments it by a word size.
    #[inline]
    pub unsafe fn pop(this: *mut Self, target: Register) {
        RegExpMacroAssembler::set_backtrack_stack_used(this as *mut RegExpMacroAssembler);
        Assembler::movsxlq_operand(&raw mut (*this).masm as *mut Assembler, target, {
            rt::local!(v = Operand::construct(Self::backtrack_stackpointer(), 0));
            *v
        });
        // Notice: This updates flags, unlike normal Pop.
        Assembler::addq::<Register, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            Self::backtrack_stackpointer(),
            Immediate::new(INT_SIZE),
        );
    }

    /// Drops the top value from the backtrack stack without reading it.
    /// Increments the backtrack_stackpointer by a word size.
    #[inline]
    pub unsafe fn drop(this: *mut Self) {
        RegExpMacroAssembler::set_backtrack_stack_used(this as *mut RegExpMacroAssembler);
        Assembler::addq::<Register, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            Self::backtrack_stackpointer(),
            Immediate::new(INT_SIZE),
        );
    }

    /// Check whether preemption has been requested.
    pub unsafe fn check_preemption(this: *mut Self) {
        // Check for preemption.
        let mut no_preempt = Label::new();
        let stack_limit = ExternalReference::address_of_jslimit(Self::isolate(this));
        Assembler::load_rax(&raw mut (*this).masm as *mut Assembler, stack_limit);
        Assembler::cmpq::<Register, Register>(&raw mut (*this).masm as *mut Assembler, RSP, RAX);
        Assembler::j(
            &raw mut (*this).masm as *mut Assembler,
            Condition::above,
            &raw mut no_preempt,
            LabelDistance::Near,
        );
        Self::safe_call(this, &raw mut (*this).check_preempt_label);
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut no_preempt);
    }

    /// Check whether we are exceeding the stack limit on the backtrack stack.
    pub unsafe fn check_stack_limit(this: *mut Self) {
        let mut no_stack_overflow = Label::new();
        Assembler::cmpq::<Register, Operand>(
            &raw mut (*this).masm as *mut Assembler,
            Self::backtrack_stackpointer(),
            {
                rt::local!(v = Operand::construct(Self::regexp_stack(), Stack::LIMIT_OFFSET));
                *v
            },
        );
        Assembler::j(
            &raw mut (*this).masm as *mut Assembler,
            Condition::above,
            &raw mut no_stack_overflow,
            LabelDistance::Near,
        );
        Self::safe_call(this, &raw mut (*this).stack_overflow_label);
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut no_stack_overflow);
    }

    pub unsafe fn assert_above_stack_limit_minus_slack(this: *mut Self) {
        let mut no_stack_overflow = Label::new();
        Assembler::movq::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct(Self::regexp_stack(), Stack::LIMIT_OFFSET));
            *v
        });
        Assembler::subq_ps::<Register, Immediate>(
            &raw mut (*this).masm as *mut Assembler,
            RAX,
            Immediate::new(Stack::STACK_LIMIT_SLACK_SIZE),
        );
        Assembler::cmpq::<Register, Register>(
            &raw mut (*this).masm as *mut Assembler,
            Self::backtrack_stackpointer(),
            RAX,
        );
        Assembler::j(
            &raw mut (*this).masm as *mut Assembler,
            Condition::above,
            &raw mut no_stack_overflow,
            LabelDistance::Near,
        );
        Assembler::int3(&raw mut (*this).masm as *mut Assembler);
        Assembler::bind(&raw mut (*this).masm as *mut Assembler, &raw mut no_stack_overflow);
    }

    pub unsafe fn load_current_character_unchecked(this: *mut Self, cp_offset: i32, characters: i32) {
        if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) == RegExpMacroAssembler::LATIN1 {
            if characters == 4 {
                Assembler::movl::<Register, Operand>(
                    &raw mut (*this).masm as *mut Assembler,
                    Self::current_character(),
                    {
                        rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::times_1, cp_offset));
                        *v
                    },
                );
            } else if characters == 2 {
                Assembler::movzxwl(&raw mut (*this).masm as *mut Assembler, Self::current_character(), {
                    rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::times_1, cp_offset));
                    *v
                });
            } else {
                Assembler::movzxbl::<Operand>(&raw mut (*this).masm as *mut Assembler, Self::current_character(), {
                    rt::local!(v = Operand::construct_with_index(RSI, RDI, ScaleFactor::times_1, cp_offset));
                    *v
                });
            }
        } else if characters == 2 {
            Assembler::movl::<Register, Operand>(&raw mut (*this).masm as *mut Assembler, Self::current_character(), {
                rt::local!(
                    v = Operand::construct_with_index(
                        RSI,
                        RDI,
                        ScaleFactor::times_1,
                        cp_offset.wrapping_mul(size_of::<u16>() as i32)
                    )
                );
                *v
            });
        } else {
            Assembler::movzxwl(&raw mut (*this).masm as *mut Assembler, Self::current_character(), {
                rt::local!(
                    v = Operand::construct_with_index(
                        RSI,
                        RDI,
                        ScaleFactor::times_1,
                        cp_offset.wrapping_mul(size_of::<u16>() as i32)
                    )
                );
                *v
            });
        }
    }
}
