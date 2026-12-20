// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/x64/regexp-macro-assembler-x64.cc, src/regexp/x64/regexp-macro-assembler-x64.h

use crate::include::v8_internal::kHeapObjectTag;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::{__Cr_source_location___impl_value_80493, source_location};
use crate::lib::string_view::string_view;
use crate::src::base::functional::function_ref::base_FunctionRef_fn_a13bc;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::Memory_i32;
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::base::vector::Vector_const_Label_ptr;
use crate::src::codegen::assembler::{AssemblerBase, CpuFeatureScope, NewAssemblerBuffer};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::cpu_features::{AVX, BMI1, CpuFeatures, SSE3, SSE4_1, SSSE3};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::label::Label;
use crate::src::codegen::macro_assembler::{
    AllowExternalCallThatCantCauseGC, FrameScope, NoRootArrayScope, set_isolate_data_slots,
};
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::SharedMacroAssemblerBase;
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Condition, Immediate, Operand, ScaleFactor, above, above_equal, below, below_equal, equal, greater,
    greater_equal, less, less_equal, not_equal, not_zero, times_1, times_2, times_4, zero,
};
use crate::src::codegen::x64::macro_assembler_x64::{FieldOperand, FieldOperand_Register, MacroAssembler};
use crate::src::codegen::x64::register_x64::{
    ReassignRegister_XMMRegister, Register, XMMRegister, kCArgRegs, kScratchRegister, r10, r11, r12, r8, r9, rax, rbp,
    rbx, rcx, rdi, rdx, rsi, rsp, xmm0, xmm1, xmm10, xmm11, xmm2, xmm3, xmm4, xmm5, xmm6, xmm7, xmm8, xmm9,
};
use crate::src::common::globals::{kIntSize, kSystemPointerSize};
use crate::src::copies::base::flags::Flags;
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_Code, DirectHandle_HeapObject, DirectHandle_RegExpData, Handle_ByteArray, Handle_HeapObject,
    Handle_Object,
};
use crate::src::heap::factory::Factory_CodeBuilder;
use crate::src::objects::casting::{
    Cast_HeapObject_Code_DirectHandle, SbxCast_71c5, TrustedCast_TrustedObject_Object_Tagged,
};
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::regexp::regexp_ast::{StandardCharacterSet, standard_character_set};
use crate::src::regexp::regexp_macro_assembler::{
    NativeRegExpMacroAssembler, RegExpMacroAssembler, RegExpMacroAssembler_GlobalMode,
    RegExpMacroAssembler_IrregexpImplementation, RegExpMacroAssembler_Mode,
    RegExpMacroAssembler_SkipUntilOneOfMasked3Args, RegExpMacroAssembler_StackCheckFlag,
    reg_exp_macro_assembler_stack_check_flag,
};
use crate::src::regexp::regexp_stack::Stack;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::IntVector;
use crate::src::zone::zone_list::ZoneList_CharacterRange;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        mode: RegExpMacroAssembler_Mode,
        registers_to_save: i32,
    ) {
        NativeRegExpMacroAssembler::ctor(this as *mut NativeRegExpMacroAssembler, isolate, zone, mode);
        (*this).base.base.vptr = &raw const RegExpMacroAssemblerX64_VTABLE.0.0.slots as *const rt::Table;
        MacroAssembler::ctor(
            &raw mut (*this).masm_,
            isolate,
            CodeObjectRequired::new(true),
            NewAssemblerBuffer(Self::kRegExpCodeSize),
        );
        (*this).no_root_array_scope_ = NoRootArrayScope::new(&raw mut (*this).masm_);
        (*this).code_relative_fixup_positions_ = IntVector::new(zone);
        (*this).num_registers_ = registers_to_save;
        (*this).num_saved_registers_ = registers_to_save;
        (*this).entry_label_ = Label::new();
        (*this).start_label_ = Label::new();
        (*this).success_label_ = Label::new();
        (*this).backtrack_label_ = Label::new();
        (*this).exit_label_ = Label::new();
        (*this).check_preempt_label_ = Label::new();
        (*this).stack_overflow_label_ = Label::new();
        (*this).fallback_label_ = Label::new();
        MacroAssembler::CodeEntry(&raw mut (*this).masm_);
        Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, &raw mut (*this).entry_label_, Label::kFar);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut (*this).start_label_);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const RegExpMacroAssemblerX64_VTABLE.0.0.slots as *const rt::Table;
        // Unuse labels in case we throw away the assembler without calling GetCode.
        Label::Unuse(&raw mut (*this).entry_label_);
        Label::Unuse(&raw mut (*this).start_label_);
        Label::Unuse(&raw mut (*this).success_label_);
        Label::Unuse(&raw mut (*this).backtrack_label_);
        Label::Unuse(&raw mut (*this).exit_label_);
        Label::Unuse(&raw mut (*this).check_preempt_label_);
        Label::Unuse(&raw mut (*this).stack_overflow_label_);
        Label::Unuse(&raw mut (*this).fallback_label_);
        NoRootArrayScope::dtor(&raw mut (*this).no_root_array_scope_);
        MacroAssembler::dtor(&raw mut (*this).masm_);
        NativeRegExpMacroAssembler::dtor(this as *mut NativeRegExpMacroAssembler);
    }

    pub unsafe fn AdvanceCurrentPosition(this: *mut Self, by: i32) {
        if by != 0 {
            Assembler::addq_Register_Immediate(
                &raw mut (*this).masm_ as *mut Assembler,
                rdi,
                Immediate::new(by.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler))),
            );
        }
    }

    pub unsafe fn AdvanceRegister(this: *mut Self, reg: i32, by: i32) {
        if by != 0 {
            Assembler::addq_Operand_Immediate(
                &raw mut (*this).masm_ as *mut Assembler,
                Self::register_location(this, reg),
                Immediate::new(by),
            );
        }
    }

    pub unsafe fn Backtrack(this: *mut Self) {
        Assembler::jmp_Label_ptr(
            &raw mut (*this).masm_ as *mut Assembler,
            &raw mut (*this).backtrack_label_,
            Label::kFar,
        );
    }

    pub unsafe fn EmitBacktrack(this: *mut Self) {
        Self::CheckPreemption(this);
        if RegExpMacroAssembler::has_backtrack_limit(this as *const RegExpMacroAssembler) {
            let mut next = Label::new();
            Assembler::incq_Operand(&raw mut (*this).masm_ as *mut Assembler, {
                rt::large!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rbp, Self::kBacktrackCountOffset);
                *v_1
            });
            Assembler::cmpq_Operand_Immediate(
                &raw mut (*this).masm_ as *mut Assembler,
                {
                    rt::large!(v_2, Operand);
                    Operand::ctor_Register_i32(v_2, rbp, Self::kBacktrackCountOffset);
                    *v_2
                },
                Immediate::new(RegExpMacroAssembler::backtrack_limit(this as *const RegExpMacroAssembler) as i32),
            );
            Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, not_equal, &raw mut next, Label::kNear);
            // Backtrack limit exceeded.
            if RegExpMacroAssembler::can_fallback(this as *const RegExpMacroAssembler) {
                Assembler::jmp_Label_ptr(
                    &raw mut (*this).masm_ as *mut Assembler,
                    &raw mut (*this).fallback_label_,
                    Label::kFar,
                );
            } else {
                // Can't fallback, so we treat it as a failed match.
                Self::Fail(this);
            }
            Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut next);
        }
        // Pop InstructionStream offset from backtrack stack, add InstructionStream
        // and jump to location.
        Self::Pop(this, rcx);
        Assembler::addq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rcx, Self::code_object_pointer());
        Assembler::jmp_Register(&raw mut (*this).masm_ as *mut Assembler, rcx, true);
    }

    pub unsafe fn Bind(this: *mut Self, label: *mut Label) {
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, label);
    }

    pub unsafe fn CheckCharacter(this: *mut Self, c: u32, on_equal: *mut Label) {
        Assembler::cmpl_Register_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            Self::current_character(),
            Immediate::new(c as i32),
        );
        Self::BranchOrBacktrack(this, equal, on_equal);
    }

    pub unsafe fn CheckCharacterGT(this: *mut Self, limit: u16, on_greater: *mut Label) {
        Assembler::cmpl_Register_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            Self::current_character(),
            Immediate::new(limit as i32),
        );
        Self::BranchOrBacktrack(this, greater, on_greater);
    }

    pub unsafe fn CheckAtStart(this: *mut Self, cp_offset: i32, on_at_start: *mut Label) {
        Assembler::leaq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(
                v_1,
                rdi,
                RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler).wrapping_neg().wrapping_add(
                    cp_offset.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
                ),
            );
            *v_1
        });
        Assembler::cmpq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
            rt::large!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, Self::kStringStartMinusOneOffset);
            *v_2
        });
        Self::BranchOrBacktrack(this, equal, on_at_start);
    }

    pub unsafe fn CheckNotAtStart(this: *mut Self, cp_offset: i32, on_not_at_start: *mut Label) {
        Assembler::leaq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(
                v_1,
                rdi,
                RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler).wrapping_neg().wrapping_add(
                    cp_offset.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
                ),
            );
            *v_1
        });
        Assembler::cmpq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
            rt::large!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, Self::kStringStartMinusOneOffset);
            *v_2
        });
        Self::BranchOrBacktrack(this, not_equal, on_not_at_start);
    }

    pub unsafe fn CheckCharacterLT(this: *mut Self, limit: u16, on_less: *mut Label) {
        Assembler::cmpl_Register_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            Self::current_character(),
            Immediate::new(limit as i32),
        );
        Self::BranchOrBacktrack(this, less, on_less);
    }

    pub unsafe fn CheckFixedLengthLoop(this: *mut Self, on_equal: *mut Label) {
        RegExpMacroAssembler::set_backtrack_stack_used(this as *mut RegExpMacroAssembler);
        let mut fallthrough = Label::new();
        Assembler::cmpl_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rdi, {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, Self::backtrack_stackpointer(), 0);
            *v_1
        });
        Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, not_equal, &raw mut fallthrough, Label::kNear);
        Self::Drop_(this);
        Self::GoTo(this, on_equal);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut fallthrough);
    }

    pub unsafe fn CallCFunctionFromIrregexpCode(this: *mut Self, function: ExternalReference, num_arguments: i32) {
        MacroAssembler::CallCFunction(
            &raw mut (*this).masm_,
            function,
            num_arguments,
            set_isolate_data_slots::kNo,
            std::ptr::null_mut::<Label>(),
        );
    }

    // Push (pop) caller-saved registers used by irregexp.
    pub unsafe fn PushCallerSavedRegisters(this: *mut Self) {
        Assembler::pushq_Register(&raw mut (*this).masm_ as *mut Assembler, rsi);
        Assembler::pushq_Register(&raw mut (*this).masm_ as *mut Assembler, rdi);
    }

    pub unsafe fn PopCallerSavedRegisters(this: *mut Self) {
        Assembler::popq_Register(&raw mut (*this).masm_ as *mut Assembler, rdi);
        Assembler::popq_Register(&raw mut (*this).masm_ as *mut Assembler, rsi);
    }

    pub unsafe fn CheckNotBackReferenceIgnoreCase(
        this: *mut Self,
        start_reg: i32,
        read_backward: bool,
        unicode: bool,
        mut on_no_match: *mut Label,
    ) {
        let mut fallthrough = Label::new();
        Self::ReadPositionFromRegister(this, rdx, start_reg);
        Self::ReadPositionFromRegister(this, rcx, start_reg.wrapping_add(1));
        Assembler::subq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rcx, rdx);
        Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, equal, &raw mut fallthrough, Label::kFar);
        // -----------------------
        // rdx - Start of capture
        // rcx - length of capture
        // Check that there are sufficient characters left in the input.
        if read_backward {
            Assembler::movl_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                rt::large!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rbp, Self::kStringStartMinusOneOffset);
                *v_1
            });
            Assembler::addl_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rcx);
            Assembler::cmpl_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdi, rax);
            Self::BranchOrBacktrack(this, less_equal, on_no_match);
        } else {
            Assembler::movl_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rdi);
            Assembler::addl_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rcx);
            Self::BranchOrBacktrack(this, greater, on_no_match);
        }
        if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) as i32 == RegExpMacroAssembler::LATIN1 as i32
        {
            let mut loop_increment = Label::new();
            if on_no_match.is_null() {
                on_no_match = &raw mut (*this).backtrack_label_;
            }
            Assembler::leaq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, r9, {
                rt::large!(v_2, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_2, rsi, rdx, times_1, 0);
                *v_2
            });
            Assembler::leaq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, r11, {
                rt::large!(v_3, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_3, rsi, rdi, times_1, 0);
                *v_3
            });
            if read_backward {
                Assembler::subq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, r11, rcx);
            }
            Assembler::addq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rcx, r9);
            let mut loop_ = Label::new();
            Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut loop_);
            Assembler::movzxbl_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rdx, {
                rt::large!(v_4, Operand);
                Operand::ctor_Register_i32(v_4, r9, 0);
                *v_4
            });
            Assembler::movzxbl_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                rt::large!(v_5, Operand);
                Operand::ctor_Register_i32(v_5, r11, 0);
                *v_5
            });
            Assembler::cmpb_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rdx);
            Assembler::j_Label_ptr(
                &raw mut (*this).masm_ as *mut Assembler,
                equal,
                &raw mut loop_increment,
                Label::kNear,
            );
            Assembler::orq_Register_Immediate(&raw mut (*this).masm_ as *mut Assembler, rax, Immediate::new(0x20));
            Assembler::orq_Register_Immediate(&raw mut (*this).masm_ as *mut Assembler, rdx, Immediate::new(0x20));
            Assembler::cmpb_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rdx);
            Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, not_equal, on_no_match, Label::kFar);
            Assembler::subb(&raw mut (*this).masm_ as *mut Assembler, rax, Immediate::new(b'a' as i32));
            Assembler::cmpb_Register_Immediate(
                &raw mut (*this).masm_ as *mut Assembler,
                rax,
                Immediate::new(b'z' as i32 - b'a' as i32),
            );
            Assembler::j_Label_ptr(
                &raw mut (*this).masm_ as *mut Assembler,
                below_equal,
                &raw mut loop_increment,
                Label::kNear,
            );
            Assembler::subb(&raw mut (*this).masm_ as *mut Assembler, rax, Immediate::new(224 - b'a' as i32));
            Assembler::cmpb_Register_Immediate(
                &raw mut (*this).masm_ as *mut Assembler,
                rax,
                Immediate::new(254 - 224),
            );
            Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, above, on_no_match, Label::kFar);
            Assembler::cmpb_Register_Immediate(
                &raw mut (*this).masm_ as *mut Assembler,
                rax,
                Immediate::new(247 - 224),
            );
            Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, equal, on_no_match, Label::kFar);
            Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut loop_increment);
            Assembler::addq_Register_Immediate(&raw mut (*this).masm_ as *mut Assembler, r11, Immediate::new(1));
            Assembler::addq_Register_Immediate(&raw mut (*this).masm_ as *mut Assembler, r9, Immediate::new(1));
            Assembler::cmpq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, r9, rcx);
            Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, below, &raw mut loop_, Label::kNear);
            Assembler::movq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdi, r11);
            Assembler::subq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdi, rsi);
            if read_backward {
                Assembler::addq_Register_Operand(
                    &raw mut (*this).masm_ as *mut Assembler,
                    rdi,
                    Self::register_location(this, start_reg),
                );
                Assembler::subq_Register_Operand(
                    &raw mut (*this).masm_ as *mut Assembler,
                    rdi,
                    Self::register_location(this, start_reg.wrapping_add(1)),
                );
            }
        } else {
            Self::PushCallerSavedRegisters(this);
            Assembler::pushq_Register(&raw mut (*this).masm_ as *mut Assembler, rcx);
            MacroAssembler::PrepareCallCFunction(
                &raw mut (*this).masm_,
                RegExpMacroAssemblerX64_CheckNotBackReferenceIgnoreCase_num_arguments,
            );
            Assembler::leaq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                rt::large!(v_6, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_6, rsi, rdi, times_1, 0);
                *v_6
            });
            Assembler::leaq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rdi, {
                rt::large!(v_7, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_7, rsi, rdx, times_1, 0);
                *v_7
            });
            Assembler::movq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdx, rcx);
            Assembler::movq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rsi, rax);
            if read_backward {
                Assembler::subq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rsi, rdx);
            }
            MacroAssembler::LoadAddress(
                &raw mut (*this).masm_,
                (*kCArgRegs.p())[3],
                ExternalReference::isolate_address_Isolate_ptr(Self::isolate(this)),
            );
            {
                let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(&raw mut (*this).masm_));
                let compare: ExternalReference = if unicode {
                    ExternalReference::re_case_insensitive_compare_unicode()
                } else {
                    ExternalReference::re_case_insensitive_compare_non_unicode()
                };
                Self::CallCFunctionFromIrregexpCode(
                    this,
                    compare,
                    RegExpMacroAssemblerX64_CheckNotBackReferenceIgnoreCase_num_arguments,
                );
            }
            MacroAssembler::Move_Register_Handle_HeapObject_Mode(
                &raw mut (*this).masm_,
                Self::code_object_pointer(),
                MacroAssemblerBase::CodeObject(&raw const (*this).masm_.base.base.base),
                RelocInfo::FULL_EMBEDDED_OBJECT,
            );
            Assembler::popq_Register(&raw mut (*this).masm_ as *mut Assembler, rcx);
            Self::PopCallerSavedRegisters(this);
            Assembler::testq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rax);
            Self::BranchOrBacktrack(this, zero, on_no_match);
            // On success, advance position by length of capture.
            if read_backward {
                Assembler::subq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdi, rcx);
            } else {
                Assembler::addq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdi, rcx);
            }
        }
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut fallthrough);
    }
}

pub const RegExpMacroAssemblerX64_CheckNotBackReferenceIgnoreCase_num_arguments: i32 = 4;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn CheckNotBackReference(this: *mut Self, start_reg: i32, read_backward: bool, on_no_match: *mut Label) {
        let mut fallthrough = Label::new();
        // Find length of back-referenced capture.
        Self::ReadPositionFromRegister(this, rdx, start_reg);
        Self::ReadPositionFromRegister(this, rax, start_reg.wrapping_add(1));
        Assembler::subq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rdx);
        Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, equal, &raw mut fallthrough, Label::kFar);
        // -----------------------
        // rdx - Start of capture
        // rax - length of capture
        // Check that there are sufficient characters left in the input.
        if read_backward {
            Assembler::movl_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rcx, {
                rt::large!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rbp, Self::kStringStartMinusOneOffset);
                *v_1
            });
            Assembler::addl_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rcx, rax);
            Assembler::cmpl_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdi, rcx);
            Self::BranchOrBacktrack(this, less_equal, on_no_match);
        } else {
            Assembler::movl_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rcx, rdi);
            Assembler::addl_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rcx, rax);
            Self::BranchOrBacktrack(this, greater, on_no_match);
        }
        Assembler::leaq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rcx, {
            rt::large!(v_2, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_2, rsi, rdi, times_1, 0);
            *v_2
        });
        if read_backward {
            Assembler::subq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rcx, rax);
        }
        Assembler::addq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdx, rsi);
        Assembler::leaq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, r9, {
            rt::large!(v_3, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_3, rdx, rax, times_1, 0);
            *v_3
        });
        let mut loop_ = Label::new();
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut loop_);
        if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) as i32 == RegExpMacroAssembler::LATIN1 as i32
        {
            Assembler::movzxbl_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                rt::large!(v_4, Operand);
                Operand::ctor_Register_i32(v_4, rdx, 0);
                *v_4
            });
            Assembler::cmpb_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                rt::large!(v_5, Operand);
                Operand::ctor_Register_i32(v_5, rcx, 0);
                *v_5
            });
        } else {
            Assembler::movzxwl_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                rt::large!(v_6, Operand);
                Operand::ctor_Register_i32(v_6, rdx, 0);
                *v_6
            });
            Assembler::cmpw_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                rt::large!(v_7, Operand);
                Operand::ctor_Register_i32(v_7, rcx, 0);
                *v_7
            });
        }
        Self::BranchOrBacktrack(this, not_equal, on_no_match);
        Assembler::addq_Register_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            rcx,
            Immediate::new(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
        );
        Assembler::addq_Register_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            rdx,
            Immediate::new(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
        );
        Assembler::cmpq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdx, r9);
        Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, below, &raw mut loop_, Label::kNear);
        Assembler::movq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdi, rcx);
        Assembler::subq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdi, rsi);
        if read_backward {
            Assembler::addq_Register_Operand(
                &raw mut (*this).masm_ as *mut Assembler,
                rdi,
                Self::register_location(this, start_reg),
            );
            Assembler::subq_Register_Operand(
                &raw mut (*this).masm_ as *mut Assembler,
                rdi,
                Self::register_location(this, start_reg.wrapping_add(1)),
            );
        }
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut fallthrough);
    }

    pub unsafe fn CheckNotCharacter(this: *mut Self, c: u32, on_not_equal: *mut Label) {
        Assembler::cmpl_Register_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            Self::current_character(),
            Immediate::new(c as i32),
        );
        Self::BranchOrBacktrack(this, not_equal, on_not_equal);
    }

    pub unsafe fn CheckCharacterAfterAnd(this: *mut Self, c: u32, mask: u32, on_equal: *mut Label) {
        if c == 0 {
            Assembler::testl_Register_Immediate(
                &raw mut (*this).masm_ as *mut Assembler,
                Self::current_character(),
                Immediate::new(mask as i32),
            );
        } else {
            MacroAssembler::Move_Register_isize(&raw mut (*this).masm_, rax, mask as isize);
            Assembler::andq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, Self::current_character());
            Assembler::cmpl_Register_Immediate(&raw mut (*this).masm_ as *mut Assembler, rax, Immediate::new(c as i32));
        }
        Self::BranchOrBacktrack(this, equal, on_equal);
    }

    pub unsafe fn CheckNotCharacterAfterAnd(this: *mut Self, c: u32, mask: u32, on_not_equal: *mut Label) {
        if c == 0 {
            Assembler::testl_Register_Immediate(
                &raw mut (*this).masm_ as *mut Assembler,
                Self::current_character(),
                Immediate::new(mask as i32),
            );
        } else {
            MacroAssembler::Move_Register_isize(&raw mut (*this).masm_, rax, mask as isize);
            Assembler::andq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, Self::current_character());
            Assembler::cmpl_Register_Immediate(&raw mut (*this).masm_ as *mut Assembler, rax, Immediate::new(c as i32));
        }
        Self::BranchOrBacktrack(this, not_equal, on_not_equal);
    }

    pub unsafe fn CheckNotCharacterAfterMinusAnd(
        this: *mut Self,
        c: u16,
        minus: u16,
        mask: u16,
        on_not_equal: *mut Label,
    ) {
        Assembler::leal_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, Self::current_character(), (minus as i32).wrapping_neg());
            *v_1
        });
        Assembler::andl_Register_Immediate(&raw mut (*this).masm_ as *mut Assembler, rax, Immediate::new(mask as i32));
        Assembler::cmpl_Register_Immediate(&raw mut (*this).masm_ as *mut Assembler, rax, Immediate::new(c as i32));
        Self::BranchOrBacktrack(this, not_equal, on_not_equal);
    }

    pub unsafe fn CheckCharacterInRange(this: *mut Self, from: u16, to: u16, on_in_range: *mut Label) {
        Assembler::leal_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, Self::current_character(), (from as i32).wrapping_neg());
            *v_1
        });
        Assembler::cmpl_Register_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            rax,
            Immediate::new((to as i32).wrapping_sub(from as i32)),
        );
        Self::BranchOrBacktrack(this, below_equal, on_in_range);
    }

    pub unsafe fn CheckCharacterNotInRange(this: *mut Self, from: u16, to: u16, on_not_in_range: *mut Label) {
        Assembler::leal_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, Self::current_character(), (from as i32).wrapping_neg());
            *v_1
        });
        Assembler::cmpl_Register_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            rax,
            Immediate::new((to as i32).wrapping_sub(from as i32)),
        );
        Self::BranchOrBacktrack(this, above, on_not_in_range);
    }

    pub unsafe fn CallIsCharacterInRangeArray(this: *mut Self, ranges: *const ZoneList_CharacterRange) {
        Self::PushCallerSavedRegisters(this);
        MacroAssembler::PrepareCallCFunction(
            &raw mut (*this).masm_,
            RegExpMacroAssemblerX64_CallIsCharacterInRangeArray_kNumArguments,
        );
        MacroAssembler::Move_Register_Register(&raw mut (*this).masm_, (*kCArgRegs.p())[0], Self::current_character());
        MacroAssembler::Move_Register_Handle_HeapObject_Mode(
            &raw mut (*this).masm_,
            (*kCArgRegs.p())[1],
            Handle_HeapObject::new_ByteArray(NativeRegExpMacroAssembler::GetOrAddRangeArray(
                this as *mut NativeRegExpMacroAssembler,
                ranges,
            )),
            RelocInfo::FULL_EMBEDDED_OBJECT,
        );
        {
            // We have a frame (set up in GetCode), but the assembler doesn't know.
            let _scope = rt::scoped(FrameScope::new(&raw mut (*this).masm_, StackFrame::MANUAL, SourceLocation::new()));
            Self::CallCFunctionFromIrregexpCode(
                this,
                ExternalReference::re_is_character_in_range_array(),
                RegExpMacroAssemblerX64_CallIsCharacterInRangeArray_kNumArguments,
            );
        }
        Self::PopCallerSavedRegisters(this);
        MacroAssembler::Move_Register_Handle_HeapObject_Mode(
            &raw mut (*this).masm_,
            Self::code_object_pointer(),
            MacroAssemblerBase::CodeObject(&raw const (*this).masm_.base.base.base),
            RelocInfo::FULL_EMBEDDED_OBJECT,
        );
    }
}

pub const RegExpMacroAssemblerX64_CallIsCharacterInRangeArray_kNumArguments: i32 = 2;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn CheckCharacterInRangeArray(
        this: *mut Self,
        ranges: *const ZoneList_CharacterRange,
        on_in_range: *mut Label,
    ) -> bool {
        Self::CallIsCharacterInRangeArray(this, ranges);
        Assembler::testq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rax);
        Self::BranchOrBacktrack(this, not_zero, on_in_range);
        true
    }

    pub unsafe fn CheckCharacterNotInRangeArray(
        this: *mut Self,
        ranges: *const ZoneList_CharacterRange,
        on_not_in_range: *mut Label,
    ) -> bool {
        Self::CallIsCharacterInRangeArray(this, ranges);
        Assembler::testq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rax);
        Self::BranchOrBacktrack(this, zero, on_not_in_range);
        true
    }

    pub unsafe fn CheckBitInTable(this: *mut Self, table: Handle_ByteArray, on_bit_set: *mut Label) {
        MacroAssembler::Move_Register_Handle_HeapObject_Mode(
            &raw mut (*this).masm_,
            rax,
            Handle_HeapObject::new_ByteArray(table),
            RelocInfo::FULL_EMBEDDED_OBJECT,
        );
        let mut index = Self::current_character();
        if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) as i32 != RegExpMacroAssembler::LATIN1 as i32
            || RegExpMacroAssembler::kTableMask != String_::kMaxOneByteCharCode
        {
            Assembler::movq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rcx, Self::current_character());
            Assembler::andq_Register_Immediate(
                &raw mut (*this).masm_ as *mut Assembler,
                rcx,
                Immediate::new(RegExpMacroAssembler::kTableMask),
            );
            index = rcx;
        }
        Assembler::cmpb_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            FieldOperand_Register(rax, index, times_1, ByteArray::OffsetOfDataStart_ByteArray()),
            Immediate::new(0),
        );
        Self::BranchOrBacktrack(this, not_equal, on_bit_set);
    }

    pub unsafe fn EmitSkipUntilBitInTableSimdHelper(
        this: *mut Self,
        cp_offset: i32,
        advance_by: i32,
        nibble_table_handle: Handle_ByteArray,
        bounds_check_offset: i32,
        scalar_fallback: *mut Label,
        on_match: base_FunctionRef_fn_a13bc,
    ) {
        let mut simd_loop = Label::new();
        let mut advance_vector = Label::new();
        let mut process_next_bit = Label::new();
        let kCharsPerVector: i32 = rt::div(
            RegExpMacroAssemblerX64_EmitSkipUntilBitInTableSimdHelper_kVectorSize,
            RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
        );
        // Hoist the bounds check, there is one more copy before the loop backedge.
        //
        // Fallback to scalar version if there are less than kCharsPerVector chars
        // left in the subject. We subtract 1 because CheckPosition assumes we are
        // reading 1 character plus cp_offset. So the -1 is the character that is
        // assumed to be read by default.
        Self::CheckPosition(
            this,
            bounds_check_offset
                .wrapping_add(kCharsPerVector)
                .wrapping_add(RegExpMacroAssemblerX64_EmitSkipUntilBitInTableSimdHelper_kCheckPositionOffset),
            scalar_fallback,
        );
        // Hoist constants.
        let nibble_table: XMMRegister = xmm0;
        MacroAssembler::Move_Register_Handle_HeapObject_Mode(
            &raw mut (*this).masm_,
            r11,
            Handle_HeapObject::new_ByteArray(nibble_table_handle),
            RelocInfo::FULL_EMBEDDED_OBJECT,
        );
        SharedMacroAssemblerBase::Movdqu_XMMRegister_Operand(
            &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
            nibble_table,
            FieldOperand(r11, ByteArray::OffsetOfDataStart_ByteArray()),
        );
        let nibble_mask: XMMRegister = xmm1;
        Self::SplatToXMM(this, nibble_mask, 0x0f0f0f0f_0f0f0f0f, r11);
        let hi_nibble_lookup_mask: XMMRegister = xmm2;
        Self::SplatToXMM(this, hi_nibble_lookup_mask, 0x80402010_08040201, r11);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut simd_loop);
        // Load next characters into vector.
        let mut input_vec: XMMRegister = xmm3;
        SharedMacroAssemblerBase::Movdqu_XMMRegister_Operand(
            &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
            input_vec,
            {
                rt::large!(v_1, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_1, rsi, rdi, times_1, cp_offset);
                *v_1
            },
        );
        // Extract low nibbles.
        // lo_nibbles = input & 0x0f
        let mut lo_nibbles: XMMRegister = xmm4;
        if CpuFeatures::IsSupported(AVX) {
            SharedMacroAssemblerBase::Andps_XMMRegister_0264(
                &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
                lo_nibbles,
                nibble_mask,
                input_vec,
            );
        } else {
            SharedMacroAssemblerBase::Movdqa_XMMRegister_XMMRegister(
                &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
                lo_nibbles,
                nibble_mask,
            );
            SharedMacroAssemblerBase::Andps_XMMRegister_0264(
                &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
                lo_nibbles,
                lo_nibbles,
                input_vec,
            );
        }
        SharedMacroAssemblerBase::Psrlw_XMMRegister_u8(
            &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
            input_vec,
            4,
        );
        let hi_nibbles = ReassignRegister_XMMRegister(&raw mut input_vec);
        SharedMacroAssemblerBase::Andps_XMMRegister_0264(
            &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
            hi_nibbles,
            hi_nibbles,
            nibble_mask,
        );
        // Get rows of nibbles table based on low nibbles.
        // row = nibble_table[lo_nibbles]
        let mut row: XMMRegister = xmm5;
        SharedMacroAssemblerBase::Pshufb_XMMRegister_XMMRegister(
            &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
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
        let bitmask = ReassignRegister_XMMRegister(&raw mut lo_nibbles);
        SharedMacroAssemblerBase::Pshufb_XMMRegister_XMMRegister(
            &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
            bitmask,
            hi_nibble_lookup_mask,
            hi_nibbles,
        );
        // result = row & bitmask == bitmask
        let result = ReassignRegister_XMMRegister(&raw mut row);
        SharedMacroAssemblerBase::Andps_XMMRegister_0264(
            &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
            result,
            result,
            bitmask,
        );
        SharedMacroAssemblerBase::Pcmpeqb_XMMRegister_50c6(
            &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
            result,
            result,
            bitmask,
        );
        SharedMacroAssemblerBase::Pmovmskb_Register_XMMRegister(
            &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
            r11,
            result,
        );
        Assembler::testl_Register_Register(&raw mut (*this).masm_ as *mut Assembler, r11, r11);
        Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, zero, &raw mut advance_vector, Label::kFar);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut process_next_bit);
        Assembler::bsfl_Register(&raw mut (*this).masm_ as *mut Assembler, rax, r11);
        if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) as i32 == RegExpMacroAssembler::UC16 as i32 {
            Assembler::andl_Register_Immediate(&raw mut (*this).masm_ as *mut Assembler, rax, Immediate::new(0xfffe));
        }
        // We've found a match and loaded the bit position into rax. r11 MUST be
        // preserved across this call if execution continues in the fallthrough path.
        on_match.call(rax, r11);
        // Clear the lowest set bit.
        if AssemblerBase::IsEnabled(&raw mut (*this).masm_ as *mut AssemblerBase, BMI1) {
            Assembler::blsrl_Register(&raw mut (*this).masm_ as *mut Assembler, r11, r11);
        } else {
            Assembler::leal_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                rt::large!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, r11, -1);
                *v_2
            });
            Assembler::andl_Register_Register(&raw mut (*this).masm_ as *mut Assembler, r11, rax);
        }
        Assembler::j_Label_ptr(
            &raw mut (*this).masm_ as *mut Assembler,
            not_zero,
            &raw mut process_next_bit,
            Label::kNear,
        );
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut advance_vector);
        Self::AdvanceCurrentPosition(this, kCharsPerVector);
        Self::CheckPosition(
            this,
            bounds_check_offset
                .wrapping_add(kCharsPerVector)
                .wrapping_add(RegExpMacroAssemblerX64_EmitSkipUntilBitInTableSimdHelper_kCheckPositionOffset),
            scalar_fallback,
        );
        Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, &raw mut simd_loop, Label::kNear);
    }
}

pub const RegExpMacroAssemblerX64_EmitSkipUntilBitInTableSimdHelper_kVectorSize: i32 = 16;

// Hoist the bounds check, there is one more copy before the loop backedge.
//
// Fallback to scalar version if there are less than kCharsPerVector chars
// left in the subject. We subtract 1 because CheckPosition assumes we are
// reading 1 character plus cp_offset. So the -1 is the character that is
// assumed to be read by default.
pub const RegExpMacroAssemblerX64_EmitSkipUntilBitInTableSimdHelper_kCheckPositionOffset: i32 = -1;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn SkipUntilBitInTable(
        this: *mut Self,
        mut cp_offset: i32,
        table: Handle_ByteArray,
        nibble_table_array: Handle_ByteArray,
        mut advance_by: i32,
        mut bounds_check_offset: i32,
        mut on_match: *mut Label,
        mut on_no_match: *mut Label,
    ) {
        let mut scalar_repeat = Label::new();
        let mut table_reg: Register = r9;
        MacroAssembler::Move_Register_Handle_HeapObject_Mode(
            &raw mut (*this).masm_,
            table_reg,
            Handle_HeapObject::new_ByteArray(table),
            RelocInfo::FULL_EMBEDDED_OBJECT,
        );
        let emit_scalar_check = RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_730 {
            this_: this,
            bounds_check_offset: &raw mut bounds_check_offset,
            on_no_match: &raw mut on_no_match,
            cp_offset: &raw mut cp_offset,
            table_reg: &raw mut table_reg,
            on_match: &raw mut on_match,
            advance_by: &raw mut advance_by,
        };
        let use_simd: bool = Self::SkipUntilBitInTableUseSimd(this, advance_by);
        if use_simd {
            // Scalar check for the first position to avoid SIMD setup overhead if we
            // find a potential match immediately.
            RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_730::call(&raw const emit_scalar_check);
            let mut scalar = Label::new();
            Self::EmitSkipUntilBitInTableSimdHelper(
                this,
                cp_offset,
                advance_by,
                nibble_table_array,
                bounds_check_offset,
                &raw mut scalar,
                base_FunctionRef_fn_a13bc::base_new_Lambda_Lambda_ref_102_9376e(
                    &RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_756 {
                        this_: this,
                        cp_offset: &raw mut cp_offset,
                        on_match: &raw mut on_match,
                    },
                ),
            );
            Self::Bind(this, &raw mut scalar);
        }
        // Scalar version.
        Self::Bind(this, &raw mut scalar_repeat);
        RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_730::call(&raw const emit_scalar_check);
        Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, &raw mut scalar_repeat, Label::kNear);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_730 {
    pub this_: *mut RegExpMacroAssemblerX64,
    pub bounds_check_offset: *mut i32,
    pub on_no_match: *mut *mut Label,
    pub cp_offset: *mut i32,
    pub table_reg: *mut Register,
    pub on_match: *mut *mut Label,
    pub advance_by: *mut i32,
}

impl RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_730 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        RegExpMacroAssemblerX64::CheckPosition((*this).this_, *(*this).bounds_check_offset, *(*this).on_no_match);
        RegExpMacroAssemblerX64::LoadCurrentCharacterUnchecked((*this).this_, *(*this).cp_offset, 1);
        let mut index = RegExpMacroAssemblerX64::current_character();
        if RegExpMacroAssembler::mode((*this).this_ as *const RegExpMacroAssembler) as i32
            != RegExpMacroAssembler::LATIN1 as i32
            || RegExpMacroAssembler::kTableMask != String_::kMaxOneByteCharCode
        {
            index = rcx;
            Assembler::movq_Register_Register(
                &raw mut (*(*this).this_).masm_ as *mut Assembler,
                index,
                RegExpMacroAssemblerX64::current_character(),
            );
            Assembler::andq_Register_Immediate(
                &raw mut (*(*this).this_).masm_ as *mut Assembler,
                index,
                Immediate::new(RegExpMacroAssembler::kTableMask),
            );
        }
        Assembler::cmpb_Immediate(
            &raw mut (*(*this).this_).masm_ as *mut Assembler,
            FieldOperand_Register(*(*this).table_reg, index, times_1, ByteArray::OffsetOfDataStart_ByteArray()),
            Immediate::new(0),
        );
        Assembler::j_Label_ptr(
            &raw mut (*(*this).this_).masm_ as *mut Assembler,
            not_equal,
            *(*this).on_match,
            Label::kFar,
        );
        RegExpMacroAssemblerX64::AdvanceCurrentPosition((*this).this_, *(*this).advance_by);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_756 {
    pub this_: *mut RegExpMacroAssemblerX64,
    pub cp_offset: *mut i32,
    pub on_match: *mut *mut Label,
}

impl RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_756 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: Register, callee_saved: Register) {
        Assembler::addq_Register_Register(&raw mut (*(*this).this_).masm_ as *mut Assembler, rdi, index);
        RegExpMacroAssemblerX64::LoadCurrentCharacterUnchecked((*this).this_, *(*this).cp_offset, 1);
        Assembler::jmp_Label_ptr(&raw mut (*(*this).this_).masm_ as *mut Assembler, *(*this).on_match, Label::kFar);
    }
}

impl RegExpMacroAssemblerX64 {
    pub unsafe fn SkipUntilBitInTableUseSimd(this: *mut Self, advance_by: i32) -> bool {
        // To use the SIMD variant we require SSSE3 as there is no shuffle equivalent
        // in older extensions.
        // In addition we only use SIMD instead of the scalar version if we advance by
        // 1 byte in each iteration. For higher values the scalar version performs
        // better.
        // We only implemented the SIMD version in one-byte mode.
        (*v8_flags.p()).regexp_simd.to_bool()
            && advance_by.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)) == 1
            && CpuFeatures::IsSupported(SSSE3)
    }
}

pub unsafe fn Pcmpeq(masm: *mut MacroAssembler, dest: XMMRegister, src1: XMMRegister, src2: XMMRegister, width: i32) {
    match width {
        1 => {
            SharedMacroAssemblerBase::Pcmpeqb_XMMRegister_50c6(masm as *mut SharedMacroAssemblerBase, dest, src1, src2);
        }
        2 => {
            SharedMacroAssemblerBase::Pcmpeqw_XMMRegister_efed(masm as *mut SharedMacroAssemblerBase, dest, src1, src2);
        }
        4 => {
            SharedMacroAssemblerBase::Pcmpeqd_XMMRegister_701a(masm as *mut SharedMacroAssemblerBase, dest, src1, src2);
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}

impl RegExpMacroAssemblerX64 {
    pub unsafe fn SkipUntilCharAndUseSimd(this: *mut Self, advance_by: i32) -> bool {
        (*v8_flags.p()).regexp_simd.to_bool() && advance_by == 1
    }

    pub unsafe fn SkipUntilCharAndSimd(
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
        let kCharsPerVector: i32 = rt::div(
            RegExpMacroAssemblerX64_SkipUntilCharAndSimd_kVectorSize,
            RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
        );
        let check_offset: i32 = bounds_check_offset
            .wrapping_add(kCharsPerVector)
            .wrapping_add(RegExpMacroAssemblerX64_SkipUntilCharAndSimd_kCheckPositionOffset);
        Self::CheckPosition(this, check_offset, &raw mut scalar);
        let mask_vec: XMMRegister = xmm0;
        let char_vec: XMMRegister = xmm1;
        // Splat character & mask.
        Self::SplatCharactersToXMM(
            this,
            char_vec,
            character & RegExpMacroAssembler::char_mask(this as *const RegExpMacroAssembler),
            1,
            r11,
        );
        Self::SplatCharactersToXMM(
            this,
            mask_vec,
            mask & RegExpMacroAssembler::char_mask(this as *const RegExpMacroAssembler),
            1,
            r11,
        );
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut simd_loop);
        let input_vec: XMMRegister = xmm2;
        SharedMacroAssemblerBase::Movdqu_XMMRegister_Operand(
            &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
            input_vec,
            {
                rt::large!(v_1, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(
                    v_1,
                    rsi,
                    rdi,
                    times_1,
                    cp_offset.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
                );
                *v_1
            },
        );
        SharedMacroAssemblerBase::Pand_XMMRegister_XMMRegister(
            &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
            input_vec,
            mask_vec,
        );
        Pcmpeq(
            Self::masm(this),
            input_vec,
            input_vec,
            char_vec,
            RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
        );
        SharedMacroAssemblerBase::Pmovmskb_Register_XMMRegister(
            &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
            rax,
            input_vec,
        );
        Assembler::testl_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rax);
        Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, not_zero, &raw mut found, Label::kNear);
        Self::AdvanceCurrentPosition(this, kCharsPerVector);
        MacroAssembler::Cmp(
            &raw mut (*this).masm_,
            rdi,
            check_offset
                .wrapping_neg()
                .wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
        );
        Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, less, &raw mut simd_loop, Label::kNear);
        Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, &raw mut scalar, Label::kNear);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut found);
        Assembler::bsfl_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rax);
        Assembler::addq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdi, rax);
        Self::LoadCurrentCharacterUnchecked(this, cp_offset, 1);
        Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, on_match, Label::kFar);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut scalar);
    }
}

pub const RegExpMacroAssemblerX64_SkipUntilCharAndSimd_kVectorSize: i32 = 16;

pub const RegExpMacroAssemblerX64_SkipUntilCharAndSimd_kCheckPositionOffset: i32 = -1;

impl RegExpMacroAssemblerX64 {
    // Replicates a 64-bit immediate value to all lanes of a 128-bit vector.
    pub unsafe fn SplatToXMM(this: *mut Self, dst: XMMRegister, splat_value: usize, scratch: Register) {
        MacroAssembler::Move_Register_isize(&raw mut (*this).masm_, scratch, splat_value as isize);
        Assembler::movq_XMMRegister_Register(&raw mut (*this).masm_ as *mut Assembler, dst, scratch);
        if CpuFeatures::IsSupported(SSE3) {
            let sse3_scope =
                CpuFeatureScope::new(Self::masm(this) as *mut AssemblerBase, SSE3, CpuFeatureScope::kCheckSupported);
            SharedMacroAssemblerBase::Movddup_XMMRegister_XMMRegister(
                &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
                dst,
                dst,
            );
        } else {
            Assembler::shufpd(&raw mut (*this).masm_ as *mut Assembler, dst, dst, 0);
        }
    }

    // Replicates a packed character pattern (containing character_count characters
    // of size char_size()) to all lanes of a 128-bit vector.
    pub unsafe fn SplatCharactersToXMM(
        this: *mut Self,
        dst: XMMRegister,
        value: u32,
        character_count: i32,
        scratch: Register,
    ) {
        let pattern_size: i32 =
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
        Self::SplatToXMM(this, dst, val64, scratch);
    }

    pub unsafe fn SkipUntilCharUseSimd(this: *mut Self, advance_by: i32) -> bool {
        (*v8_flags.p()).regexp_simd.to_bool() && advance_by == 1
    }

    pub unsafe fn SkipUntilCharSimd(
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
        let kCharsPerVector: i32 = rt::div(
            RegExpMacroAssemblerX64_SkipUntilCharSimd_kVectorSize,
            RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
        );
        let check_offset: i32 = bounds_check_offset
            .wrapping_add(kCharsPerVector)
            .wrapping_add(RegExpMacroAssemblerX64_SkipUntilCharSimd_kCheckPositionOffset);
        Self::CheckPosition(this, check_offset, &raw mut scalar);
        let char_vec: XMMRegister = xmm0;
        Self::SplatCharactersToXMM(this, char_vec, character, 1, r11);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut simd_loop);
        let input_vec: XMMRegister = xmm1;
        SharedMacroAssemblerBase::Movdqu_XMMRegister_Operand(
            &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
            input_vec,
            {
                rt::large!(v_1, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(
                    v_1,
                    rsi,
                    rdi,
                    times_1,
                    cp_offset.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
                );
                *v_1
            },
        );
        Pcmpeq(
            Self::masm(this),
            input_vec,
            input_vec,
            char_vec,
            RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
        );
        SharedMacroAssemblerBase::Pmovmskb_Register_XMMRegister(
            &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
            rax,
            input_vec,
        );
        Assembler::testl_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rax);
        Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, not_zero, &raw mut found, Label::kNear);
        Self::AdvanceCurrentPosition(this, kCharsPerVector);
        MacroAssembler::Cmp(
            &raw mut (*this).masm_,
            rdi,
            check_offset
                .wrapping_neg()
                .wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
        );
        Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, less, &raw mut simd_loop, Label::kNear);
        Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, &raw mut scalar, Label::kNear);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut found);
        Assembler::bsfl_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rax);
        Assembler::addq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdi, rax);
        Self::LoadCurrentCharacterUnchecked(this, cp_offset, 1);
        Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, on_match, Label::kFar);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut scalar);
    }
}

pub const RegExpMacroAssemblerX64_SkipUntilCharSimd_kVectorSize: i32 = 16;

pub const RegExpMacroAssemblerX64_SkipUntilCharSimd_kCheckPositionOffset: i32 = -1;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn SkipUntilCharOrCharUseSimd(this: *mut Self, advance_by: i32) -> bool {
        (*v8_flags.p()).regexp_simd.to_bool() && advance_by == 1
    }

    pub unsafe fn SkipUntilCharOrCharSimd(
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
        let kCharsPerVector: i32 = rt::div(
            RegExpMacroAssemblerX64_SkipUntilCharOrCharSimd_kVectorSize,
            RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
        );
        let check_offset: i32 = bounds_check_offset
            .wrapping_add(kCharsPerVector)
            .wrapping_add(RegExpMacroAssemblerX64_SkipUntilCharOrCharSimd_kCheckPositionOffset);
        Self::CheckPosition(this, check_offset, &raw mut scalar);
        let char1_vec: XMMRegister = xmm0;
        let char2_vec: XMMRegister = xmm1;
        Self::SplatCharactersToXMM(this, char1_vec, char1, 1, r11);
        Self::SplatCharactersToXMM(this, char2_vec, char2, 1, r11);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut simd_loop);
        let input_vec: XMMRegister = xmm2;
        SharedMacroAssemblerBase::Movdqu_XMMRegister_Operand(
            &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
            input_vec,
            {
                rt::large!(v_1, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(
                    v_1,
                    rsi,
                    rdi,
                    times_1,
                    cp_offset.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
                );
                *v_1
            },
        );
        let eq1: XMMRegister = xmm4;
        let eq2: XMMRegister = xmm3;
        if CpuFeatures::IsSupported(AVX) {
            let avx_scope =
                CpuFeatureScope::new(Self::masm(this) as *mut AssemblerBase, AVX, CpuFeatureScope::kCheckSupported);
            Pcmpeq(
                Self::masm(this),
                eq1,
                input_vec,
                char1_vec,
                RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
            );
            Pcmpeq(
                Self::masm(this),
                eq2,
                input_vec,
                char2_vec,
                RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
            );
            SharedMacroAssemblerBase::Orps_XMMRegister_13ff(
                &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
                eq1,
                eq1,
                eq2,
            );
        } else {
            SharedMacroAssemblerBase::Movdqa_XMMRegister_XMMRegister(
                &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
                eq1,
                input_vec,
            );
            SharedMacroAssemblerBase::Movdqa_XMMRegister_XMMRegister(
                &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
                eq2,
                input_vec,
            );
            Pcmpeq(
                Self::masm(this),
                eq1,
                eq1,
                char1_vec,
                RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
            );
            Pcmpeq(
                Self::masm(this),
                eq2,
                eq2,
                char2_vec,
                RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
            );
            SharedMacroAssemblerBase::Por_XMMRegister_XMMRegister(
                &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
                eq1,
                eq2,
            );
        }
        SharedMacroAssemblerBase::Pmovmskb_Register_XMMRegister(
            &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
            rax,
            eq1,
        );
        Assembler::testl_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rax);
        Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, not_zero, &raw mut found, Label::kNear);
        Self::AdvanceCurrentPosition(this, kCharsPerVector);
        MacroAssembler::Cmp(
            &raw mut (*this).masm_,
            rdi,
            check_offset
                .wrapping_neg()
                .wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
        );
        Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, less, &raw mut simd_loop, Label::kNear);
        Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, &raw mut scalar, Label::kNear);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut found);
        Assembler::bsfl_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rax);
        Assembler::addq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdi, rax);
        Self::LoadCurrentCharacterUnchecked(this, cp_offset, 1);
        Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, on_match, Label::kFar);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut scalar);
    }
}

pub const RegExpMacroAssemblerX64_SkipUntilCharOrCharSimd_kVectorSize: i32 = 16;

pub const RegExpMacroAssemblerX64_SkipUntilCharOrCharSimd_kCheckPositionOffset: i32 = -1;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn SkipUntilOneOfMasked(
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
        let use_simd = Self::SkipUntilOneOfMaskedUseSimd(this, advance_by);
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
            let kCharsPerVector: i32 = rt::div(
                RegExpMacroAssemblerX64_SkipUntilOneOfMasked_kVectorSize,
                RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler),
            );
            // Fallback to scalar version if there are less than kCharsPerVector +
            // character_count - 1 chars left in the subject. We subtract 1 from
            // kCharsPerVector because CheckPosition assumes we are reading 1 character
            // plus max_offset. So the -1 is the character that is assumed to be
            // read by default.
            let max_stride_offset: i32 = max_offset
                .wrapping_add(kCharsPerVector)
                .wrapping_sub(1)
                .wrapping_add(RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count)
                .wrapping_sub(1);
            Self::CheckPosition(this, max_stride_offset, &raw mut scalar);
            Assembler::subq_Register_Immediate(
                &raw mut (*this).masm_ as *mut Assembler,
                rsp,
                Immediate::new(6 * RegExpMacroAssemblerX64_SkipUntilOneOfMasked_kVectorSize),
            );
            Assembler::movupd(
                &raw mut (*this).masm_ as *mut Assembler,
                {
                    rt::large!(v_1, Operand);
                    Operand::ctor_Register_i32(v_1, rsp, 0);
                    *v_1
                },
                xmm6,
            );
            Assembler::movupd(
                &raw mut (*this).masm_ as *mut Assembler,
                {
                    rt::large!(v_2, Operand);
                    Operand::ctor_Register_i32(v_2, rsp, 1 * RegExpMacroAssemblerX64_SkipUntilOneOfMasked_kVectorSize);
                    *v_2
                },
                xmm7,
            );
            Assembler::movupd(
                &raw mut (*this).masm_ as *mut Assembler,
                {
                    rt::large!(v_3, Operand);
                    Operand::ctor_Register_i32(v_3, rsp, 2 * RegExpMacroAssemblerX64_SkipUntilOneOfMasked_kVectorSize);
                    *v_3
                },
                xmm8,
            );
            Assembler::movupd(
                &raw mut (*this).masm_ as *mut Assembler,
                {
                    rt::large!(v_4, Operand);
                    Operand::ctor_Register_i32(v_4, rsp, 3 * RegExpMacroAssemblerX64_SkipUntilOneOfMasked_kVectorSize);
                    *v_4
                },
                xmm9,
            );
            Assembler::movupd(
                &raw mut (*this).masm_ as *mut Assembler,
                {
                    rt::large!(v_5, Operand);
                    Operand::ctor_Register_i32(v_5, rsp, 4 * RegExpMacroAssemblerX64_SkipUntilOneOfMasked_kVectorSize);
                    *v_5
                },
                xmm10,
            );
            Assembler::movupd(
                &raw mut (*this).masm_ as *mut Assembler,
                {
                    rt::large!(v_6, Operand);
                    Operand::ctor_Register_i32(v_6, rsp, 5 * RegExpMacroAssemblerX64_SkipUntilOneOfMasked_kVectorSize);
                    *v_6
                },
                xmm11,
            );
            // Load constants.
            let both_mask_vec: XMMRegister = xmm0;
            Self::SplatCharactersToXMM(
                this,
                both_mask_vec,
                both_mask,
                RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count,
                r11,
            );
            let both_chars_vec: XMMRegister = xmm1;
            Self::SplatCharactersToXMM(
                this,
                both_chars_vec,
                both_chars,
                RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count,
                r11,
            );
            let mask1_vec: XMMRegister = xmm2;
            Self::SplatCharactersToXMM(
                this,
                mask1_vec,
                mask1,
                RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count,
                r11,
            );
            let chars1_vec: XMMRegister = xmm3;
            Self::SplatCharactersToXMM(
                this,
                chars1_vec,
                chars1,
                RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count,
                r11,
            );
            let mask2_vec: XMMRegister = xmm4;
            Self::SplatCharactersToXMM(
                this,
                mask2_vec,
                mask2,
                RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count,
                r11,
            );
            let chars2_vec: XMMRegister = xmm5;
            Self::SplatCharactersToXMM(
                this,
                chars2_vec,
                chars2,
                RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count,
                r11,
            );
            Self::Bind(this, &raw mut simd_repeat);
            // Load next characters into vectors.
            let input_vec1: XMMRegister = xmm6;
            let input_vec2: XMMRegister = xmm7;
            let input_vec3: XMMRegister = xmm8;
            let input_vec4: XMMRegister = xmm9;
            SharedMacroAssemblerBase::Movdqu_XMMRegister_Operand(
                &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
                input_vec1,
                {
                    rt::large!(v_7, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(v_7, rsi, rdi, times_1, cp_offset);
                    *v_7
                },
            );
            SharedMacroAssemblerBase::Movdqu_XMMRegister_Operand(
                &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
                input_vec2,
                {
                    rt::large!(v_8, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(v_8, rsi, rdi, times_1, cp_offset.wrapping_add(1));
                    *v_8
                },
            );
            SharedMacroAssemblerBase::Movdqu_XMMRegister_Operand(
                &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
                input_vec3,
                {
                    rt::large!(v_9, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(v_9, rsi, rdi, times_1, cp_offset.wrapping_add(2));
                    *v_9
                },
            );
            SharedMacroAssemblerBase::Movdqu_XMMRegister_Operand(
                &raw mut (*this).masm_ as *mut SharedMacroAssemblerBase,
                input_vec4,
                {
                    rt::large!(v_10, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(v_10, rsi, rdi, times_1, cp_offset.wrapping_add(3));
                    *v_10
                },
            );
            // Helper to check if any of 4 input vectors matches. I.e. computes (input &
            // mask) == characters for each input. If any input matched, |result| is set
            // to a value != 0. We don't try to compute the exact match index, as this
            // is rather expensive. Instead we use the scalar version to find the exact
            // match index within a block.
            let result: XMMRegister = xmm10;
            let AndCheck4CharsSimd = RegExpMacroAssemblerX64_SkipUntilOneOfMasked_Lambda_1081 {
                this_: this,
                input_vec1,
                input_vec2,
                input_vec3,
                input_vec4,
            };
            // Tests if any bit was set. Sets ZF to 0 if any bit was set.
            let TestAnySet = RegExpMacroAssemblerX64_SkipUntilOneOfMasked_Lambda_1117 { this_: this };
            // Check both_chars with both_mask.
            RegExpMacroAssemblerX64_SkipUntilOneOfMasked_Lambda_1081::call(
                &raw const AndCheck4CharsSimd,
                result,
                both_chars_vec,
                both_mask_vec,
            );
            RegExpMacroAssemblerX64_SkipUntilOneOfMasked_Lambda_1117::call(&raw const TestAnySet, result);
            Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, not_zero, &raw mut found, Label::kNear);
            Self::AdvanceCurrentPosition(this, kCharsPerVector);
            Self::CheckPosition(this, max_stride_offset, &raw mut scalar_after_simd);
            Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, &raw mut simd_repeat, Label::kFar);
            Self::Bind(this, &raw mut found);
            // Check chars1 with mask1.
            RegExpMacroAssemblerX64_SkipUntilOneOfMasked_Lambda_1081::call(
                &raw const AndCheck4CharsSimd,
                result,
                chars1_vec,
                mask1_vec,
            );
            RegExpMacroAssemblerX64_SkipUntilOneOfMasked_Lambda_1117::call(&raw const TestAnySet, result);
            Assembler::j_Label_ptr(
                &raw mut (*this).masm_ as *mut Assembler,
                not_zero,
                &raw mut scalar_after_simd,
                Label::kNear,
            );
            // Check chars2 with mask2.
            RegExpMacroAssemblerX64_SkipUntilOneOfMasked_Lambda_1081::call(
                &raw const AndCheck4CharsSimd,
                result,
                chars2_vec,
                mask2_vec,
            );
            RegExpMacroAssemblerX64_SkipUntilOneOfMasked_Lambda_1117::call(&raw const TestAnySet, result);
            Assembler::j_Label_ptr(
                &raw mut (*this).masm_ as *mut Assembler,
                not_zero,
                &raw mut scalar_after_simd,
                Label::kNear,
            );
            Self::AdvanceCurrentPosition(this, kCharsPerVector);
            Self::CheckPosition(this, max_stride_offset, &raw mut scalar_after_simd);
            Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, &raw mut simd_repeat, Label::kFar);
            Self::Bind(this, &raw mut scalar_after_simd);
            Assembler::movupd_XMMRegister(&raw mut (*this).masm_ as *mut Assembler, xmm11, {
                rt::large!(v_11, Operand);
                Operand::ctor_Register_i32(v_11, rsp, 5 * RegExpMacroAssemblerX64_SkipUntilOneOfMasked_kVectorSize);
                *v_11
            });
            Assembler::movupd_XMMRegister(&raw mut (*this).masm_ as *mut Assembler, xmm10, {
                rt::large!(v_12, Operand);
                Operand::ctor_Register_i32(v_12, rsp, 4 * RegExpMacroAssemblerX64_SkipUntilOneOfMasked_kVectorSize);
                *v_12
            });
            Assembler::movupd_XMMRegister(&raw mut (*this).masm_ as *mut Assembler, xmm9, {
                rt::large!(v_13, Operand);
                Operand::ctor_Register_i32(v_13, rsp, 3 * RegExpMacroAssemblerX64_SkipUntilOneOfMasked_kVectorSize);
                *v_13
            });
            Assembler::movupd_XMMRegister(&raw mut (*this).masm_ as *mut Assembler, xmm8, {
                rt::large!(v_14, Operand);
                Operand::ctor_Register_i32(v_14, rsp, 2 * RegExpMacroAssemblerX64_SkipUntilOneOfMasked_kVectorSize);
                *v_14
            });
            Assembler::movupd_XMMRegister(&raw mut (*this).masm_ as *mut Assembler, xmm7, {
                rt::large!(v_15, Operand);
                Operand::ctor_Register_i32(v_15, rsp, 1 * RegExpMacroAssemblerX64_SkipUntilOneOfMasked_kVectorSize);
                *v_15
            });
            Assembler::movupd_XMMRegister(&raw mut (*this).masm_ as *mut Assembler, xmm6, {
                rt::large!(v_16, Operand);
                Operand::ctor_Register_i32(v_16, rsp, 0);
                *v_16
            });
            Assembler::addq_Register_Immediate(
                &raw mut (*this).masm_ as *mut Assembler,
                rsp,
                Immediate::new(6 * RegExpMacroAssemblerX64_SkipUntilOneOfMasked_kVectorSize),
            );
            Self::Bind(this, &raw mut scalar);
        }
        // Scalar version.
        let mut found = Label::new();
        Self::Bind(this, &raw mut scalar_repeat);
        Self::CheckPosition(this, max_offset, on_failure);
        Self::LoadCurrentCharacterUnchecked(
            this,
            cp_offset,
            RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count,
        );
        if both_chars == 0 {
            Assembler::testl_Register_Immediate(
                &raw mut (*this).masm_ as *mut Assembler,
                Self::current_character(),
                Immediate::new(both_mask as i32),
            );
        } else {
            MacroAssembler::Move_Register_isize(&raw mut (*this).masm_, rax, both_mask as isize);
            Assembler::andq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, Self::current_character());
            Assembler::cmpl_Register_Immediate(
                &raw mut (*this).masm_ as *mut Assembler,
                rax,
                Immediate::new(both_chars as i32),
            );
        }
        Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, equal, &raw mut found, Label::kNear);
        Self::AdvanceCurrentPosition(this, advance_by);
        Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, &raw mut scalar_repeat, Label::kNear);
        Self::Bind(this, &raw mut found);
        MacroAssembler::Move_Register_isize(&raw mut (*this).masm_, rax, mask1 as isize);
        Assembler::andq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, Self::current_character());
        Assembler::cmpl_Register_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            rax,
            Immediate::new(chars1 as i32),
        );
        Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, equal, on_match1, Label::kFar);
        MacroAssembler::Move_Register_isize(&raw mut (*this).masm_, rax, mask2 as isize);
        Assembler::andq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, Self::current_character());
        Assembler::cmpl_Register_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            rax,
            Immediate::new(chars2 as i32),
        );
        Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, equal, on_match2, Label::kFar);
        Self::AdvanceCurrentPosition(this, advance_by);
        Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, &raw mut scalar_repeat, Label::kNear);
    }
}

// Number of characters loaded and width of mask/chars to check.
// TODO(pthier): Support/optimize other variants.
pub const RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count: i32 = 4;

pub const RegExpMacroAssemblerX64_SkipUntilOneOfMasked_kVectorSize: i32 = 16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssemblerX64_SkipUntilOneOfMasked_Lambda_1081 {
    pub this_: *mut RegExpMacroAssemblerX64,
    pub input_vec1: XMMRegister,
    pub input_vec2: XMMRegister,
    pub input_vec3: XMMRegister,
    pub input_vec4: XMMRegister,
}

impl RegExpMacroAssemblerX64_SkipUntilOneOfMasked_Lambda_1081 {
    #[inline]
    pub unsafe fn call(this: *const Self, res: XMMRegister, characters: XMMRegister, mask: XMMRegister) {
        let tmp: XMMRegister = xmm11;
        if CpuFeatures::IsSupported(AVX) {
            let avx_scope = CpuFeatureScope::new(
                RegExpMacroAssemblerX64::masm((*this).this_) as *mut AssemblerBase,
                AVX,
                CpuFeatureScope::kCheckSupported,
            );
            SharedMacroAssemblerBase::Andps_XMMRegister_0264(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                res,
                mask,
                (*this).input_vec1,
            );
            Pcmpeq(
                RegExpMacroAssemblerX64::masm((*this).this_),
                res,
                res,
                characters,
                RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count,
            );
            SharedMacroAssemblerBase::Andps_XMMRegister_0264(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                tmp,
                mask,
                (*this).input_vec2,
            );
            Pcmpeq(
                RegExpMacroAssemblerX64::masm((*this).this_),
                tmp,
                tmp,
                characters,
                RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count,
            );
            SharedMacroAssemblerBase::Orps_XMMRegister_13ff(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                res,
                res,
                tmp,
            );
            SharedMacroAssemblerBase::Andps_XMMRegister_0264(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                tmp,
                mask,
                (*this).input_vec3,
            );
            Pcmpeq(
                RegExpMacroAssemblerX64::masm((*this).this_),
                tmp,
                tmp,
                characters,
                RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count,
            );
            SharedMacroAssemblerBase::Orps_XMMRegister_13ff(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                res,
                res,
                tmp,
            );
            SharedMacroAssemblerBase::Andps_XMMRegister_0264(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                tmp,
                mask,
                (*this).input_vec4,
            );
            Pcmpeq(
                RegExpMacroAssemblerX64::masm((*this).this_),
                tmp,
                tmp,
                characters,
                RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count,
            );
            SharedMacroAssemblerBase::Orps_XMMRegister_13ff(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                res,
                res,
                tmp,
            );
        } else {
            SharedMacroAssemblerBase::Movdqa_XMMRegister_XMMRegister(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                res,
                mask,
            );
            SharedMacroAssemblerBase::Andps_XMMRegister_0264(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                res,
                res,
                (*this).input_vec1,
            );
            Pcmpeq(
                RegExpMacroAssemblerX64::masm((*this).this_),
                res,
                res,
                characters,
                RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count,
            );
            SharedMacroAssemblerBase::Movdqa_XMMRegister_XMMRegister(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                tmp,
                mask,
            );
            SharedMacroAssemblerBase::Andps_XMMRegister_0264(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                tmp,
                tmp,
                (*this).input_vec2,
            );
            Pcmpeq(
                RegExpMacroAssemblerX64::masm((*this).this_),
                tmp,
                tmp,
                characters,
                RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count,
            );
            SharedMacroAssemblerBase::Orps_XMMRegister_13ff(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                res,
                res,
                tmp,
            );
            SharedMacroAssemblerBase::Movdqa_XMMRegister_XMMRegister(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                tmp,
                mask,
            );
            SharedMacroAssemblerBase::Andps_XMMRegister_0264(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                tmp,
                tmp,
                (*this).input_vec3,
            );
            Pcmpeq(
                RegExpMacroAssemblerX64::masm((*this).this_),
                tmp,
                tmp,
                characters,
                RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count,
            );
            SharedMacroAssemblerBase::Orps_XMMRegister_13ff(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                res,
                res,
                tmp,
            );
            SharedMacroAssemblerBase::Movdqa_XMMRegister_XMMRegister(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                tmp,
                mask,
            );
            SharedMacroAssemblerBase::Andps_XMMRegister_0264(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                tmp,
                tmp,
                (*this).input_vec4,
            );
            Pcmpeq(
                RegExpMacroAssemblerX64::masm((*this).this_),
                tmp,
                tmp,
                characters,
                RegExpMacroAssemblerX64_SkipUntilOneOfMasked_character_count,
            );
            SharedMacroAssemblerBase::Orps_XMMRegister_13ff(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                res,
                res,
                tmp,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssemblerX64_SkipUntilOneOfMasked_Lambda_1117 {
    pub this_: *mut RegExpMacroAssemblerX64,
}

impl RegExpMacroAssemblerX64_SkipUntilOneOfMasked_Lambda_1117 {
    #[inline]
    pub unsafe fn call(this: *const Self, reg: XMMRegister) {
        let scratch: Register = r11;
        if CpuFeatures::IsSupported(SSE4_1) {
            let sse4_scope = CpuFeatureScope::new(
                RegExpMacroAssemblerX64::masm((*this).this_) as *mut AssemblerBase,
                SSE4_1,
                CpuFeatureScope::kCheckSupported,
            );
            SharedMacroAssemblerBase::Ptest_XMMRegister_XMMRegister(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                reg,
                reg,
            );
        } else {
            SharedMacroAssemblerBase::Pmovmskb_Register_XMMRegister(
                &raw mut (*(*this).this_).masm_ as *mut SharedMacroAssemblerBase,
                scratch,
                reg,
            );
            Assembler::testl_Register_Register(&raw mut (*(*this).this_).masm_ as *mut Assembler, scratch, scratch);
        }
    }
}

impl RegExpMacroAssemblerX64 {
    pub unsafe fn SkipUntilOneOfMaskedUseSimd(this: *mut Self, advance_by: i32) -> bool {
        // We only use SIMD instead of the scalar version if we advance by 1 byte
        // in each iteration. For higher values the scalar version performs better.
        (*v8_flags.p()).regexp_simd.to_bool()
            && advance_by.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)) == 1
    }

    pub unsafe fn SkipUntilOneOfMasked3UseSimd(
        this: *mut Self,
        args: *const RegExpMacroAssembler_SkipUntilOneOfMasked3Args,
    ) -> bool {
        (*v8_flags.p()).regexp_simd.to_bool()
            && RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler) == 1
            && CpuFeatures::IsSupported(SSSE3)
    }

    pub unsafe fn SkipUntilOneOfMasked3(this: *mut Self, args: *const RegExpMacroAssembler_SkipUntilOneOfMasked3Args) {
        if !Self::SkipUntilOneOfMasked3UseSimd(this, args) {
            // If we cannot optimize the entire sequence, fall back to the generic
            // implementation. Note we may still use simd to optimize a subsequence
            // there.
            RegExpMacroAssembler::SkipUntilOneOfMasked3(this as *mut RegExpMacroAssembler, args);
            return;
        }
        let mut scalar_fallback = Label::new();
        // We need to load 4 chars at bc1 and bc4.
        let bounds_check_offset: i32 = (*args).bc1_bounds_check_offset.max((*args).bc4_bounds_check_offset);
        Self::EmitSkipUntilBitInTableSimdHelper(
            this,
            (*args).bc0_cp_offset,
            (*args).bc0_advance_by,
            (*args).bc0_nibble_table,
            bounds_check_offset,
            &raw mut scalar_fallback,
            base_FunctionRef_fn_a13bc::base_new_Lambda_Lambda_ref_102_159f3(
                &RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_Lambda { this_: this, args },
            ),
        );
        Self::Bind(this, &raw mut scalar_fallback);
        // TODO(jgruber): The fallback is only reached when close to the end of the
        // subject string, and simd can no longer be used. Jump directly to the scalar
        // path.
        RegExpMacroAssembler::SkipUntilOneOfMasked3(this as *mut RegExpMacroAssembler, args);
    }
}

// We need to load 4 chars at bc1 and bc4.
pub const RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_kCharsPerLoad: i32 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_Lambda {
    pub this_: *mut RegExpMacroAssemblerX64,
    pub args: *const RegExpMacroAssembler_SkipUntilOneOfMasked3Args,
}

impl RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: Register, callee_saved: Register) {
        // SkipUntilBitInTable has matched at offset `index`. Bounds checks
        // have ensured we can safely perform the below loads without checks.
        //
        // The following inner checks are done using simple scalar code.
        let mut bc4_load = Label::new();
        let mut continue_outer_loop = Label::new();
        let mut pop_and_goto_bc5_on_equal = Label::new();
        let mut pop_and_goto_bc6_on_equal = Label::new();
        Assembler::movq_Register_Register(&raw mut (*(*this).this_).masm_ as *mut Assembler, r10, rdi);
        Assembler::movq_Register_Register(&raw mut (*(*this).this_).masm_ as *mut Assembler, r9, callee_saved);
        Assembler::addq_Register_Register(&raw mut (*(*this).this_).masm_ as *mut Assembler, rdi, index);
        // bc1: Load.
        RegExpMacroAssembler::LoadCurrentCharacter(
            (*this).this_ as *mut RegExpMacroAssembler,
            (*(*this).args).bc1_cp_offset,
            std::ptr::null_mut::<Label>(),
            false,
            RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_kCharsPerLoad,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        // bc2: Check. (using bc2_characters / bc2_mask operands)
        RegExpMacroAssemblerX64::CheckCharacterAfterAnd(
            (*this).this_,
            (*(*this).args).bc2_characters,
            (*(*this).args).bc2_mask,
            &raw mut bc4_load,
        );
        RegExpMacroAssemblerX64::GoTo((*this).this_, &raw mut continue_outer_loop);
        RegExpMacroAssemblerX64::Bind((*this).this_, &raw mut bc4_load);
        // bc4: Load.
        RegExpMacroAssembler::LoadCurrentCharacter(
            (*this).this_ as *mut RegExpMacroAssembler,
            (*(*this).args).bc4_cp_offset,
            std::ptr::null_mut::<Label>(),
            false,
            RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_kCharsPerLoad,
            RegExpMacroAssembler::kDefaultBoundsCheckOffset,
        );
        // bc5, bc6, bc7. (using bc5_*, bc6_*, bc7_* operands)
        RegExpMacroAssemblerX64::CheckCharacterAfterAnd(
            (*this).this_,
            (*(*this).args).bc5_characters,
            (*(*this).args).bc5_mask,
            &raw mut pop_and_goto_bc5_on_equal,
        );
        RegExpMacroAssemblerX64::CheckCharacterAfterAnd(
            (*this).this_,
            (*(*this).args).bc6_characters,
            (*(*this).args).bc6_mask,
            &raw mut pop_and_goto_bc6_on_equal,
        );
        RegExpMacroAssemblerX64::CheckNotCharacterAfterAnd(
            (*this).this_,
            (*(*this).args).bc7_characters,
            (*(*this).args).bc7_mask,
            &raw mut continue_outer_loop,
        );
        // Success cases:
        RegExpMacroAssemblerX64::GoTo((*this).this_, (*(*this).args).fallthrough_jump_target);
        RegExpMacroAssemblerX64::Bind((*this).this_, &raw mut pop_and_goto_bc5_on_equal);
        RegExpMacroAssemblerX64::GoTo((*this).this_, (*(*this).args).bc5_on_equal);
        RegExpMacroAssemblerX64::Bind((*this).this_, &raw mut pop_and_goto_bc6_on_equal);
        RegExpMacroAssemblerX64::GoTo((*this).this_, (*(*this).args).bc6_on_equal);
        RegExpMacroAssemblerX64::Bind((*this).this_, &raw mut continue_outer_loop);
        Assembler::movq_Register_Register(&raw mut (*(*this).this_).masm_ as *mut Assembler, callee_saved, r9);
        Assembler::movq_Register_Register(&raw mut (*(*this).this_).masm_ as *mut Assembler, rdi, r10);
    }
}

impl RegExpMacroAssemblerX64 {
    pub unsafe fn CheckSpecialClassRanges(this: *mut Self, type_: StandardCharacterSet, on_no_match: *mut Label) {
        // Range checks (c in min..max) are generally implemented by an unsigned
        // (c - min) <= (max - min) check, using the sequence:
        //   leal(rax, Operand(current_character(), -min)) or sub(rax, Immediate(min))
        //   cmpl(rax, Immediate(max - min))
        // TODO(jgruber): No custom implementation (yet): s(UC16), S(UC16).
        match type_ {
            standard_character_set::kWhitespace => {
                // One byte space characters are '\t'..'\r', ' ' and \u00a0.
                let mut success = Label::new();
                Assembler::cmpl_Register_Immediate(
                    &raw mut (*this).masm_ as *mut Assembler,
                    Self::current_character(),
                    Immediate::new(b' ' as i32),
                );
                Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, equal, &raw mut success, Label::kNear);
                Assembler::leal_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                    rt::large!(v_1, Operand);
                    Operand::ctor_Register_i32(v_1, Self::current_character(), -9);
                    *v_1
                });
                Assembler::cmpl_Register_Immediate(
                    &raw mut (*this).masm_ as *mut Assembler,
                    rax,
                    Immediate::new(13 - 9),
                );
                Assembler::j_Label_ptr(
                    &raw mut (*this).masm_ as *mut Assembler,
                    below_equal,
                    &raw mut success,
                    Label::kNear,
                );
                Assembler::cmpl_Register_Immediate(
                    &raw mut (*this).masm_ as *mut Assembler,
                    rax,
                    Immediate::new(0x00A0 - 9),
                );
                Self::BranchOrBacktrack(this, not_equal, on_no_match);
                Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut success);
            }
            standard_character_set::kNotWhitespace => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            standard_character_set::kDigit => {
                Assembler::leal_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                    rt::large!(v_2, Operand);
                    Operand::ctor_Register_i32(v_2, Self::current_character(), -(b'0' as i32));
                    *v_2
                });
                Assembler::cmpl_Register_Immediate(
                    &raw mut (*this).masm_ as *mut Assembler,
                    rax,
                    Immediate::new(b'9' as i32 - b'0' as i32),
                );
                Self::BranchOrBacktrack(this, above, on_no_match);
            }
            standard_character_set::kNotDigit => {
                Assembler::leal_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                    rt::large!(v_3, Operand);
                    Operand::ctor_Register_i32(v_3, Self::current_character(), -(b'0' as i32));
                    *v_3
                });
                Assembler::cmpl_Register_Immediate(
                    &raw mut (*this).masm_ as *mut Assembler,
                    rax,
                    Immediate::new(b'9' as i32 - b'0' as i32),
                );
                Self::BranchOrBacktrack(this, below_equal, on_no_match);
            }
            standard_character_set::kNotLineTerminator => {
                Assembler::movl_Register_Register(
                    &raw mut (*this).masm_ as *mut Assembler,
                    rax,
                    Self::current_character(),
                );
                Assembler::xorl_Register_Immediate(&raw mut (*this).masm_ as *mut Assembler, rax, Immediate::new(1));
                Assembler::subl_Register_Immediate(&raw mut (*this).masm_ as *mut Assembler, rax, Immediate::new(0x0B));
                Assembler::cmpl_Register_Immediate(
                    &raw mut (*this).masm_ as *mut Assembler,
                    rax,
                    Immediate::new(0x0C - 0x0B),
                );
                Self::BranchOrBacktrack(this, below_equal, on_no_match);
                if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) as i32
                    == RegExpMacroAssembler::UC16 as i32
                {
                    Assembler::subl_Register_Immediate(
                        &raw mut (*this).masm_ as *mut Assembler,
                        rax,
                        Immediate::new(0x2028 - 0x0B),
                    );
                    Assembler::cmpl_Register_Immediate(
                        &raw mut (*this).masm_ as *mut Assembler,
                        rax,
                        Immediate::new(0x2029 - 0x2028),
                    );
                    Self::BranchOrBacktrack(this, below_equal, on_no_match);
                }
            }
            standard_character_set::kLineTerminator => {
                Assembler::movl_Register_Register(
                    &raw mut (*this).masm_ as *mut Assembler,
                    rax,
                    Self::current_character(),
                );
                Assembler::xorl_Register_Immediate(&raw mut (*this).masm_ as *mut Assembler, rax, Immediate::new(1));
                Assembler::subl_Register_Immediate(&raw mut (*this).masm_ as *mut Assembler, rax, Immediate::new(0x0B));
                Assembler::cmpl_Register_Immediate(
                    &raw mut (*this).masm_ as *mut Assembler,
                    rax,
                    Immediate::new(0x0C - 0x0B),
                );
                if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) as i32
                    == RegExpMacroAssembler::LATIN1 as i32
                {
                    Self::BranchOrBacktrack(this, above, on_no_match);
                } else {
                    let mut done = Label::new();
                    Self::BranchOrBacktrack(this, below_equal, &raw mut done);
                    Assembler::subl_Register_Immediate(
                        &raw mut (*this).masm_ as *mut Assembler,
                        rax,
                        Immediate::new(0x2028 - 0x0B),
                    );
                    Assembler::cmpl_Register_Immediate(
                        &raw mut (*this).masm_ as *mut Assembler,
                        rax,
                        Immediate::new(0x2029 - 0x2028),
                    );
                    Self::BranchOrBacktrack(this, above, on_no_match);
                    Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut done);
                }
            }
            standard_character_set::kWord => {
                if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) as i32
                    != RegExpMacroAssembler::LATIN1 as i32
                {
                    Assembler::cmpl_Register_Immediate(
                        &raw mut (*this).masm_ as *mut Assembler,
                        Self::current_character(),
                        Immediate::new(b'z' as i32),
                    );
                    Self::BranchOrBacktrack(this, above, on_no_match);
                }
                MacroAssembler::Move_Register_ExternalReference(
                    &raw mut (*this).masm_,
                    rcx,
                    ExternalReference::re_word_character_map(),
                );
                Assembler::testb(
                    &raw mut (*this).masm_ as *mut Assembler,
                    {
                        rt::large!(v_4, Operand);
                        Operand::ctor_Register_Register_ScaleFactor_i32(
                            v_4,
                            rcx,
                            Self::current_character(),
                            times_1,
                            0,
                        );
                        *v_4
                    },
                    Self::current_character(),
                );
                Self::BranchOrBacktrack(this, zero, on_no_match);
            }
            standard_character_set::kNotWord => {
                let mut done = Label::new();
                if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) as i32
                    != RegExpMacroAssembler::LATIN1 as i32
                {
                    Assembler::cmpl_Register_Immediate(
                        &raw mut (*this).masm_ as *mut Assembler,
                        Self::current_character(),
                        Immediate::new(b'z' as i32),
                    );
                    Assembler::j_Label_ptr(
                        &raw mut (*this).masm_ as *mut Assembler,
                        above,
                        &raw mut done,
                        Label::kNear,
                    );
                }
                MacroAssembler::Move_Register_ExternalReference(
                    &raw mut (*this).masm_,
                    rcx,
                    ExternalReference::re_word_character_map(),
                );
                Assembler::testb(
                    &raw mut (*this).masm_ as *mut Assembler,
                    {
                        rt::large!(v_5, Operand);
                        Operand::ctor_Register_Register_ScaleFactor_i32(
                            v_5,
                            rcx,
                            Self::current_character(),
                            times_1,
                            0,
                        );
                        *v_5
                    },
                    Self::current_character(),
                );
                Self::BranchOrBacktrack(this, not_zero, on_no_match);
                if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) as i32
                    != RegExpMacroAssembler::LATIN1 as i32
                {
                    Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut done);
                }
            }
            standard_character_set::kEverything => {
                // Match any character.
            }
            _ => {}
        }
    }

    pub unsafe fn BindJumpTarget(this: *mut Self, label: *mut Label) { Self::Bind(this, label); }

    pub unsafe fn CanTableSwitchOnBits(this: *mut Self) -> bool { true }

    pub unsafe fn TableSwitchOnBits(this: *mut Self, shift: i32, table_size: i32, table: *mut Label) {
        Assembler::movl_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, Self::current_character());
        if shift > 0 {
            Assembler::shrl_Register(&raw mut (*this).masm_ as *mut Assembler, rax, Immediate::new(shift));
        }
        Assembler::andl_Register_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            rax,
            Immediate::new(table_size.wrapping_sub(1)),
        );
        Assembler::leaq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rcx, Operand::new(table, 0));
        Assembler::movsxlq(&raw mut (*this).masm_ as *mut Assembler, rax, {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_1, rcx, rax, times_4, 0);
            *v_1
        });
        Assembler::addq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rcx, rax);
        Assembler::jmp_Register(&raw mut (*this).masm_ as *mut Assembler, rcx, true);
    }

    pub unsafe fn EmitTableSwitchTable(this: *mut Self, table: *mut Label, targets: Vector_const_Label_ptr) {
        Assembler::int3(&raw mut (*this).masm_ as *mut Assembler);
        Assembler::Align(&raw mut (*this).masm_ as *mut Assembler, kIntSize);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, table);
        // WriteBuiltinJumpTableEntry emits each table-relative offset and records it
        // in the jump table info, which lets the generated-code validator skip the
        // data instead of decoding it as instructions.
        let table_pos: i32 = (*table).pos();
        for target in rt::values(targets.begin(), targets.end()) {
            Assembler::WriteBuiltinJumpTableEntry(&raw mut (*this).masm_ as *mut Assembler, target, table_pos);
        }
        Assembler::int3(&raw mut (*this).masm_ as *mut Assembler);
    }

    pub unsafe fn Fail(this: *mut Self) {
        if !RegExpMacroAssembler::global(this as *const RegExpMacroAssembler) {
            MacroAssembler::Move_Register_isize(
                &raw mut (*this).masm_,
                rax,
                NativeRegExpMacroAssembler::FAILURE as isize,
            );
        }
        Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, &raw mut (*this).exit_label_, Label::kFar);
    }

    pub unsafe fn LoadRegExpStackPointerFromMemory(this: *mut Self, dst: Register) {
        Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, dst, {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, Self::regexp_stack(), Stack::kStackPointerOffset);
            *v_1
        });
    }

    pub unsafe fn StoreRegExpStackPointerToMemory(this: *mut Self, src: Register) {
        Assembler::movq_Operand_Register(
            &raw mut (*this).masm_ as *mut Assembler,
            {
                rt::large!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, Self::regexp_stack(), Stack::kStackPointerOffset);
                *v_1
            },
            src,
        );
    }

    pub unsafe fn PushRegExpBasePointer(this: *mut Self, stack_pointer: Register, scratch: Register) {
        Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, scratch, {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, Self::regexp_stack(), Stack::kMemoryTopOffset);
            *v_1
        });
        Assembler::subq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, scratch, stack_pointer);
        Assembler::movq_Operand_Register(
            &raw mut (*this).masm_ as *mut Assembler,
            {
                rt::large!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, rbp, Self::kRegExpStackBasePointerOffset);
                *v_2
            },
            scratch,
        );
    }

    pub unsafe fn PopRegExpBasePointer(this: *mut Self, stack_pointer_out: Register, scratch: Register) {
        Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, scratch, {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, Self::kRegExpStackBasePointerOffset);
            *v_1
        });
        Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, stack_pointer_out, {
            rt::large!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, Self::regexp_stack(), Stack::kMemoryTopOffset);
            *v_2
        });
        Assembler::subq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, stack_pointer_out, scratch);
        Self::StoreRegExpStackPointerToMemory(this, stack_pointer_out);
    }

    pub unsafe fn GetCode(this: *mut Self, re_data: DirectHandle_RegExpData, flags: Flags) -> DirectHandle_HeapObject {
        let mut return_rax = Label::new();
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut (*this).entry_label_);
        // Tell the system that we have a stack frame. Because the type is MANUAL, no
        // physical frame is generated.
        let _scope = rt::scoped(FrameScope::new(&raw mut (*this).masm_, StackFrame::MANUAL, SourceLocation::new()));
        // Actually emit code to start a new stack frame. This pushes the frame type
        // marker into the stack slot at kFrameTypeOffset.
        MacroAssembler::EnterFrame(&raw mut (*this).masm_, StackFrame::IRREGEXP);
        // GCC passes arguments in rdi, rsi, rdx, rcx, r8, r9 (and then on stack).
        // Push register parameters on stack for reference.
        Assembler::pushq_Register(&raw mut (*this).masm_ as *mut Assembler, (*kCArgRegs.p())[0]);
        Assembler::pushq_Register(&raw mut (*this).masm_ as *mut Assembler, (*kCArgRegs.p())[1]);
        Assembler::pushq_Register(&raw mut (*this).masm_ as *mut Assembler, (*kCArgRegs.p())[2]);
        Assembler::pushq_Register(&raw mut (*this).masm_ as *mut Assembler, (*kCArgRegs.p())[3]);
        Assembler::pushq_Register(&raw mut (*this).masm_ as *mut Assembler, r8);
        Assembler::pushq_Register(&raw mut (*this).masm_ as *mut Assembler, r9);
        Assembler::pushq_Register(&raw mut (*this).masm_ as *mut Assembler, rbx);
        Assembler::pushq_Register(&raw mut (*this).masm_ as *mut Assembler, r12);
        MacroAssembler::Push_Immediate(&raw mut (*this).masm_, Immediate::new(0));
        MacroAssembler::Push_Immediate(&raw mut (*this).masm_, Immediate::new(0));
        // The body has been fully emitted, so backtrack_stack_used() is now final: it
        // is true iff some op pushed, popped, or transferred the backtrack stack
        // pointer. Patterns that never do skip the backtrack stack setup, the fail
        // label, and the teardown below. Either way these two slots follow "string
        // start - 1": the branch pushes them, the else reserves them.
        if RegExpMacroAssembler::backtrack_stack_used(this as *const RegExpMacroAssembler) {
            MacroAssembler::Push_Immediate(&raw mut (*this).masm_, Immediate::new(0));
            MacroAssembler::Push_Immediate(&raw mut (*this).masm_, Immediate::new(0));
            MacroAssembler::Move_Register_ExternalReference(
                &raw mut (*this).masm_,
                Self::regexp_stack(),
                ExternalReference::address_of_regexp_stack_thread_local(Self::isolate(this)),
            );
            // Initialize backtrack stack pointer. It must not be clobbered from here
            // on. Note the backtrack_stackpointer is callee-saved.
            Self::LoadRegExpStackPointerFromMemory(this, Self::backtrack_stackpointer());
            // Store the regexp base pointer - we'll later restore it / write it to
            // memory when returning from this irregexp code object. Captured with an
            // empty stack (delta 0), before the fail label is pushed below, so the
            // teardown on exit and between global iterations restores to the same
            // point (regexp::StackScope verifies this delta is unchanged).
            Self::PushRegExpBasePointer(this, Self::backtrack_stackpointer(), kScratchRegister);
        } else {
            Assembler::subq_Register_Immediate(
                &raw mut (*this).masm_ as *mut Assembler,
                rsp,
                Immediate::new(2 * kSystemPointerSize),
            );
        }
        // Skip the JS stack guard check for patterns whose register file fits within
        // the stack limit's guaranteed slack: allocating it then can never push the
        // stack past the point the check would catch, so the check is pure overhead
        // on every match. This is the same slack that lets optimized JS elide the
        // entry stack check for small leaf frames (see the static_assert and
        // CodeGenerator::ShouldApplyOffsetToStackCheck).
        if (*this).num_registers_ > RegExpMacroAssemblerX64_GetCode_kMaxRegistersWithoutStackCheck {
            // Check if we have space on the stack for registers.
            let mut stack_limit_hit = Label::new();
            let mut stack_ok = Label::new();
            let stack_limit = ExternalReference::address_of_jslimit(Self::isolate(this));
            Assembler::movq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rsp);
            MacroAssembler::Move_Register_ExternalReference(&raw mut (*this).masm_, kScratchRegister, stack_limit);
            Assembler::subq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                rt::large!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, kScratchRegister, 0);
                *v_1
            });
            let extra_space_for_variables = Immediate::new((*this).num_registers_.wrapping_mul(kSystemPointerSize));
            Assembler::j_Label_ptr(
                &raw mut (*this).masm_ as *mut Assembler,
                below_equal,
                &raw mut stack_limit_hit,
                Label::kNear,
            );
            Assembler::cmpq_Register_Immediate(
                &raw mut (*this).masm_ as *mut Assembler,
                rax,
                extra_space_for_variables,
            );
            Assembler::j_Label_ptr(
                &raw mut (*this).masm_ as *mut Assembler,
                above_equal,
                &raw mut stack_ok,
                Label::kFar,
            );
            MacroAssembler::Move_Register_isize(
                &raw mut (*this).masm_,
                rax,
                NativeRegExpMacroAssembler::EXCEPTION as isize,
            );
            Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, &raw mut return_rax, Label::kFar);
            Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut stack_limit_hit);
            MacroAssembler::Move_Register_Handle_HeapObject_Mode(
                &raw mut (*this).masm_,
                Self::code_object_pointer(),
                MacroAssemblerBase::CodeObject(&raw const (*this).masm_.base.base.base),
                RelocInfo::FULL_EMBEDDED_OBJECT,
            );
            // Without a backtrack stack, backtrack_stackpointer() was never
            // initialized above; storing it would corrupt the saved stack pointer
            // (regexp::StackScope verifies it is unchanged across the exec call).
            if RegExpMacroAssembler::backtrack_stack_used(this as *const RegExpMacroAssembler) {
                Self::StoreRegExpStackPointerToMemory(this, Self::backtrack_stackpointer());
            }
            // CallCheckStackGuardState preserves no registers beside rbp and rsp.
            Self::CallCheckStackGuardState(this, extra_space_for_variables);
            Assembler::testq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rax);
            Assembler::j_Label_ptr(
                &raw mut (*this).masm_ as *mut Assembler,
                not_zero,
                &raw mut return_rax,
                Label::kFar,
            );
            if RegExpMacroAssembler::backtrack_stack_used(this as *const RegExpMacroAssembler) {
                Self::LoadRegExpStackPointerFromMemory(this, Self::backtrack_stackpointer());
            }
            Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, (*kCArgRegs.p())[1], {
                rt::large!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, rbp, Self::kStartIndexOffset);
                *v_2
            });
            Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, (*kCArgRegs.p())[2], {
                rt::large!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, rbp, Self::kInputStartOffset);
                *v_3
            });
            Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, (*kCArgRegs.p())[3], {
                rt::large!(v_4, Operand);
                Operand::ctor_Register_i32(v_4, rbp, Self::kInputEndOffset);
                *v_4
            });
            Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut stack_ok);
        }
        MacroAssembler::AllocateStackSpace(
            &raw mut (*this).masm_,
            (*this).num_registers_.wrapping_mul(kSystemPointerSize),
        );
        Assembler::movq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, (*kCArgRegs.p())[1]);
        Assembler::movq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rsi, (*kCArgRegs.p())[3]);
        Assembler::movq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdi, (*kCArgRegs.p())[2]);
        Assembler::subq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdi, rsi);
        MacroAssembler::Move_Register_Handle_HeapObject_Mode(
            &raw mut (*this).masm_,
            Self::code_object_pointer(),
            MacroAssemblerBase::CodeObject(&raw const (*this).masm_.base.base.base),
            RelocInfo::FULL_EMBEDDED_OBJECT,
        );
        Assembler::negq_Register(&raw mut (*this).masm_ as *mut Assembler, rax);
        Assembler::leaq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
            rt::large!(v_5, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(
                v_5,
                rdi,
                rax,
                Self::CharSizeScaleFactor(this),
                RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler).wrapping_neg(),
            );
            *v_5
        });
        Assembler::movq_Operand_Register(
            &raw mut (*this).masm_ as *mut Assembler,
            {
                rt::large!(v_6, Operand);
                Operand::ctor_Register_i32(v_6, rbp, Self::kStringStartMinusOneOffset);
                *v_6
            },
            rax,
        );
        let mut load_char_start_regexp = Label::new();
        let mut start_regexp = Label::new();
        Assembler::j_Label_ptr(
            &raw mut (*this).masm_ as *mut Assembler,
            not_zero,
            &raw mut load_char_start_regexp,
            Label::kNear,
        );
        MacroAssembler::Move_Register_isize(&raw mut (*this).masm_, Self::current_character(), b'\n' as isize);
        Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, &raw mut start_regexp, Label::kNear);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut load_char_start_regexp);
        // Load previous char as initial value of current character register.
        Self::LoadCurrentCharacterUnchecked(this, -1, 1);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut start_regexp);
        // Initialize on-stack registers.
        if (*this).num_saved_registers_ > 0 {
            // Fill saved registers with initial value = start offset - 1.
            // Fill in stack push order (high to low) to avoid touching an unwritten
            // guard page before the previous one, which is a problem on Windows.
            if (*this).num_saved_registers_ > 8 {
                let mut start_offset: i32 = Self::kRegisterZeroOffset;
                let mut remaining = (*this).num_saved_registers_;
                // Emit individual stores for the remainder to align to 4.
                let mut i: i32 = remaining % 4;
                while i > 0 {
                    Assembler::movq_Operand_Register(
                        &raw mut (*this).masm_ as *mut Assembler,
                        {
                            rt::large!(v_7, Operand);
                            Operand::ctor_Register_i32(v_7, rbp, start_offset);
                            *v_7
                        },
                        rax,
                    );
                    start_offset = start_offset.wrapping_sub(kSystemPointerSize);
                    remaining = remaining.wrapping_sub(1);
                    i = i.wrapping_sub(1);
                }
                MacroAssembler::Move_Register_isize(&raw mut (*this).masm_, r9, start_offset as isize);
                let mut init_loop = Label::new();
                Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut init_loop);
                Assembler::movq_Operand_Register(
                    &raw mut (*this).masm_ as *mut Assembler,
                    {
                        rt::large!(v_8, Operand);
                        Operand::ctor_Register_Register_ScaleFactor_i32(v_8, rbp, r9, times_1, 0);
                        *v_8
                    },
                    rax,
                );
                Assembler::movq_Operand_Register(
                    &raw mut (*this).masm_ as *mut Assembler,
                    {
                        rt::large!(v_9, Operand);
                        Operand::ctor_Register_Register_ScaleFactor_i32(v_9, rbp, r9, times_1, -kSystemPointerSize);
                        *v_9
                    },
                    rax,
                );
                Assembler::movq_Operand_Register(
                    &raw mut (*this).masm_ as *mut Assembler,
                    {
                        rt::large!(v_10, Operand);
                        Operand::ctor_Register_Register_ScaleFactor_i32(
                            v_10,
                            rbp,
                            r9,
                            times_1,
                            -2 * kSystemPointerSize,
                        );
                        *v_10
                    },
                    rax,
                );
                Assembler::movq_Operand_Register(
                    &raw mut (*this).masm_ as *mut Assembler,
                    {
                        rt::large!(v_11, Operand);
                        Operand::ctor_Register_Register_ScaleFactor_i32(
                            v_11,
                            rbp,
                            r9,
                            times_1,
                            -3 * kSystemPointerSize,
                        );
                        *v_11
                    },
                    rax,
                );
                Assembler::subq_Register_Immediate(
                    &raw mut (*this).masm_ as *mut Assembler,
                    r9,
                    Immediate::new(4 * kSystemPointerSize),
                );
                Assembler::cmpq_Register_Immediate(
                    &raw mut (*this).masm_ as *mut Assembler,
                    r9,
                    Immediate::new(start_offset.wrapping_sub(remaining.wrapping_mul(kSystemPointerSize))),
                );
                Assembler::j_Label_ptr(
                    &raw mut (*this).masm_ as *mut Assembler,
                    greater,
                    &raw mut init_loop,
                    Label::kNear,
                );
            } else {
                for i in 0..(*this).num_saved_registers_ {
                    Assembler::movq_Operand_Register(
                        &raw mut (*this).masm_ as *mut Assembler,
                        Self::register_location(this, i),
                        rax,
                    );
                }
            }
        }
        if RegExpMacroAssembler::backtrack_stack_used(this as *const RegExpMacroAssembler)
            && !RegExpMacroAssembler::fail_label(this as *const RegExpMacroAssembler).is_null()
        {
            // Push the fail label (see set_fail_label / prologue_pushes_fail_label).
            // Global matches re-enter here per iteration, each having restored the
            // stack to base via PopRegExpBasePointer first, so it is refreshed.
            Self::PushBacktrack(this, RegExpMacroAssembler::fail_label(this as *const RegExpMacroAssembler));
        }
        Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, &raw mut (*this).start_label_, Label::kFar);
        // Exit code:
        if (*this).success_label_.is_linked() {
            Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut (*this).success_label_);
            if (*this).num_saved_registers_ > 0 {
                Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rdx, {
                    rt::large!(v_12, Operand);
                    Operand::ctor_Register_i32(v_12, rbp, Self::kStartIndexOffset);
                    *v_12
                });
                Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rbx, {
                    rt::large!(v_13, Operand);
                    Operand::ctor_Register_i32(v_13, rbp, Self::kRegisterOutputOffset);
                    *v_13
                });
                Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rcx, {
                    rt::large!(v_14, Operand);
                    Operand::ctor_Register_i32(v_14, rbp, Self::kInputEndOffset);
                    *v_14
                });
                Assembler::subq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rcx, {
                    rt::large!(v_15, Operand);
                    Operand::ctor_Register_i32(v_15, rbp, Self::kInputStartOffset);
                    *v_15
                });
                if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) as i32
                    == RegExpMacroAssembler::UC16 as i32
                {
                    Assembler::leaq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rcx, {
                        rt::large!(v_16, Operand);
                        Operand::ctor_Register_Register_ScaleFactor_i32(
                            v_16,
                            rcx,
                            rdx,
                            Self::CharSizeScaleFactor(this),
                            0,
                        );
                        *v_16
                    });
                } else {
                    Assembler::addq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rcx, rdx);
                }
                for i in 0..(*this).num_saved_registers_ {
                    Assembler::movq_Register_Operand(
                        &raw mut (*this).masm_ as *mut Assembler,
                        rax,
                        Self::register_location(this, i),
                    );
                    if i == 0
                        && RegExpMacroAssembler::global_with_zero_length_check(this as *const RegExpMacroAssembler)
                    {
                        Assembler::movq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdx, rax);
                    }
                    Assembler::addq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rcx);
                    if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) as i32
                        == RegExpMacroAssembler::UC16 as i32
                    {
                        Assembler::sarq_Register(&raw mut (*this).masm_ as *mut Assembler, rax, Immediate::new(1));
                    }
                    Assembler::movl_Operand_Register(
                        &raw mut (*this).masm_ as *mut Assembler,
                        {
                            rt::large!(v_17, Operand);
                            Operand::ctor_Register_i32(v_17, rbx, i.wrapping_mul(kIntSize));
                            *v_17
                        },
                        rax,
                    );
                }
            }
            if RegExpMacroAssembler::global(this as *const RegExpMacroAssembler) {
                Assembler::incq_Operand(&raw mut (*this).masm_ as *mut Assembler, {
                    rt::large!(v_18, Operand);
                    Operand::ctor_Register_i32(v_18, rbp, Self::kSuccessfulCapturesOffset);
                    *v_18
                });
                Assembler::movsxlq(&raw mut (*this).masm_ as *mut Assembler, rcx, {
                    rt::large!(v_19, Operand);
                    Operand::ctor_Register_i32(v_19, rbp, Self::kNumOutputRegistersOffset);
                    *v_19
                });
                Assembler::subq_Register_Immediate(
                    &raw mut (*this).masm_ as *mut Assembler,
                    rcx,
                    Immediate::new((*this).num_saved_registers_),
                );
                Assembler::cmpq_Register_Immediate(
                    &raw mut (*this).masm_ as *mut Assembler,
                    rcx,
                    Immediate::new((*this).num_saved_registers_),
                );
                Assembler::j_Label_ptr(
                    &raw mut (*this).masm_ as *mut Assembler,
                    less,
                    &raw mut (*this).exit_label_,
                    Label::kFar,
                );
                Assembler::movq_Operand_Register(
                    &raw mut (*this).masm_ as *mut Assembler,
                    {
                        rt::large!(v_20, Operand);
                        Operand::ctor_Register_i32(v_20, rbp, Self::kNumOutputRegistersOffset);
                        *v_20
                    },
                    rcx,
                );
                Assembler::addq_Operand_Immediate(
                    &raw mut (*this).masm_ as *mut Assembler,
                    {
                        rt::large!(v_21, Operand);
                        Operand::ctor_Register_i32(v_21, rbp, Self::kRegisterOutputOffset);
                        *v_21
                    },
                    Immediate::new((*this).num_saved_registers_.wrapping_mul(kIntSize)),
                );
                if RegExpMacroAssembler::backtrack_stack_used(this as *const RegExpMacroAssembler) {
                    // Restore the original regexp stack pointer value (effectively, pop the
                    // stored base pointer).
                    Self::PopRegExpBasePointer(this, Self::backtrack_stackpointer(), kScratchRegister);
                }
                let mut reload_string_start_minus_one = Label::new();
                if RegExpMacroAssembler::global_with_zero_length_check(this as *const RegExpMacroAssembler) {
                    Assembler::cmpq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdi, rdx);
                    Assembler::j_Label_ptr(
                        &raw mut (*this).masm_ as *mut Assembler,
                        not_equal,
                        &raw mut reload_string_start_minus_one,
                        Label::kNear,
                    );
                    Assembler::testq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rdi, rdi);
                    Assembler::j_Label_ptr(
                        &raw mut (*this).masm_ as *mut Assembler,
                        zero,
                        &raw mut (*this).exit_label_,
                        Label::kNear,
                    );
                    // Advance current position after a zero-length match.
                    let mut advance = Label::new();
                    Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut advance);
                    if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) as i32
                        == RegExpMacroAssembler::UC16 as i32
                    {
                        Assembler::addq_Register_Immediate(
                            &raw mut (*this).masm_ as *mut Assembler,
                            rdi,
                            Immediate::new(2),
                        );
                    } else {
                        Assembler::incq_Register(&raw mut (*this).masm_ as *mut Assembler, rdi);
                    }
                    if RegExpMacroAssembler::global_unicode(this as *const RegExpMacroAssembler) {
                        RegExpMacroAssembler::CheckNotInSurrogatePair(
                            this as *mut RegExpMacroAssembler,
                            0,
                            &raw mut advance,
                        );
                    }
                }
                Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut reload_string_start_minus_one);
                Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                    rt::large!(v_22, Operand);
                    Operand::ctor_Register_i32(v_22, rbp, Self::kStringStartMinusOneOffset);
                    *v_22
                });
                Assembler::jmp_Label_ptr(
                    &raw mut (*this).masm_ as *mut Assembler,
                    &raw mut load_char_start_regexp,
                    Label::kFar,
                );
            } else {
                MacroAssembler::Move_Register_isize(
                    &raw mut (*this).masm_,
                    rax,
                    NativeRegExpMacroAssembler::SUCCESS as isize,
                );
            }
        }
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut (*this).exit_label_);
        if RegExpMacroAssembler::global(this as *const RegExpMacroAssembler) {
            Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                rt::large!(v_23, Operand);
                Operand::ctor_Register_i32(v_23, rbp, Self::kSuccessfulCapturesOffset);
                *v_23
            });
        }
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut return_rax);
        if RegExpMacroAssembler::backtrack_stack_used(this as *const RegExpMacroAssembler) {
            // Restore the original regexp stack pointer value (effectively, pop the
            // stored base pointer).
            Self::PopRegExpBasePointer(this, Self::backtrack_stackpointer(), kScratchRegister);
        }
        // Restore callee save register.
        Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, r12, {
            rt::large!(v_24, Operand);
            Operand::ctor_Register_i32(v_24, rbp, Self::kBackupR12Offset);
            *v_24
        });
        Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rbx, {
            rt::large!(v_25, Operand);
            Operand::ctor_Register_i32(v_25, rbp, Self::kBackupRbxOffset);
            *v_25
        });
        MacroAssembler::LeaveFrame(&raw mut (*this).masm_, StackFrame::IRREGEXP);
        Assembler::ret_(&raw mut (*this).masm_ as *mut Assembler, 0);
        // Backtrack code (branch target for conditional backtracks).
        if (*this).backtrack_label_.is_linked() {
            Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut (*this).backtrack_label_);
            if RegExpMacroAssembler::backtrack_stack_used(this as *const RegExpMacroAssembler) {
                Self::EmitBacktrack(this);
            } else {
                // Nothing was pushed, so the only possible backtrack target is the fail
                // label. Fail directly instead of popping a stack that was never set
                // up. Reached e.g. by the bounds check of a single character class like
                // /[abc]/.
                Self::Fail(this);
            }
        }
        let mut exit_with_exception = Label::new();
        // Preempt-code.
        if (*this).check_preempt_label_.is_linked() {
            Self::SafeCallTarget(this, &raw mut (*this).check_preempt_label_);
            Assembler::pushq_Register(&raw mut (*this).masm_ as *mut Assembler, rdi);
            Self::StoreRegExpStackPointerToMemory(this, Self::backtrack_stackpointer());
            Self::CallCheckStackGuardState(this, Immediate::new(0));
            Assembler::testq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rax);
            Assembler::j_Label_ptr(
                &raw mut (*this).masm_ as *mut Assembler,
                not_zero,
                &raw mut return_rax,
                Label::kFar,
            );
            MacroAssembler::Move_Register_Handle_HeapObject_Mode(
                &raw mut (*this).masm_,
                Self::code_object_pointer(),
                MacroAssemblerBase::CodeObject(&raw const (*this).masm_.base.base.base),
                RelocInfo::FULL_EMBEDDED_OBJECT,
            );
            Assembler::popq_Register(&raw mut (*this).masm_ as *mut Assembler, rdi);
            Self::LoadRegExpStackPointerFromMemory(this, Self::backtrack_stackpointer());
            Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rsi, {
                rt::large!(v_26, Operand);
                Operand::ctor_Register_i32(v_26, rbp, Self::kInputEndOffset);
                *v_26
            });
            Self::SafeReturn(this);
        }
        // Backtrack stack overflow code.
        if (*this).stack_overflow_label_.is_linked() {
            Self::SafeCallTarget(this, &raw mut (*this).stack_overflow_label_);
            Self::PushCallerSavedRegisters(this);
            Self::StoreRegExpStackPointerToMemory(this, Self::backtrack_stackpointer());
            MacroAssembler::PrepareCallCFunction(&raw mut (*this).masm_, RegExpMacroAssemblerX64_GetCode_kNumArguments);
            MacroAssembler::LoadAddress(
                &raw mut (*this).masm_,
                (*kCArgRegs.p())[0],
                ExternalReference::isolate_address_Isolate_ptr(Self::isolate(this)),
            );
            let grow_stack = ExternalReference::re_grow_stack();
            Self::CallCFunctionFromIrregexpCode(this, grow_stack, RegExpMacroAssemblerX64_GetCode_kNumArguments);
            Assembler::testq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rax, rax);
            Assembler::j_Label_ptr(
                &raw mut (*this).masm_ as *mut Assembler,
                equal,
                &raw mut exit_with_exception,
                Label::kFar,
            );
            Self::PopCallerSavedRegisters(this);
            Assembler::movq_Register_Register(
                &raw mut (*this).masm_ as *mut Assembler,
                Self::backtrack_stackpointer(),
                rax,
            );
            MacroAssembler::Move_Register_Handle_HeapObject_Mode(
                &raw mut (*this).masm_,
                Self::code_object_pointer(),
                MacroAssemblerBase::CodeObject(&raw const (*this).masm_.base.base.base),
                RelocInfo::FULL_EMBEDDED_OBJECT,
            );
            Self::SafeReturn(this);
        }
        if exit_with_exception.is_linked() {
            Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut exit_with_exception);
            MacroAssembler::Move_Register_isize(
                &raw mut (*this).masm_,
                rax,
                NativeRegExpMacroAssembler::EXCEPTION as isize,
            );
            Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, &raw mut return_rax, Label::kFar);
        }
        if (*this).fallback_label_.is_linked() {
            Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut (*this).fallback_label_);
            MacroAssembler::Move_Register_isize(
                &raw mut (*this).masm_,
                rax,
                NativeRegExpMacroAssembler::FALLBACK_TO_EXPERIMENTAL as isize,
            );
            Assembler::jmp_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, &raw mut return_rax, Label::kFar);
        }
        Self::FixupCodeRelativePositions(this);
        let mut code_desc = CodeDesc::new();
        let isolate = Self::isolate(this);
        Assembler::GetCode(&raw mut (*this).masm_.base.base.base.base, isolate, &raw mut code_desc);
        let code: DirectHandle_Code = {
            let mut t_27 = rt::room!(Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(&raw mut t_27, isolate, &raw const code_desc, code_kind::REGEXP);
            DirectHandle_Code::new_Code(Factory_CodeBuilder::Build(
                Factory_CodeBuilder::set_empty_source_position_table(Factory_CodeBuilder::set_self_reference(
                    &raw mut t_27,
                    Handle_Object::new_HeapObject(MacroAssemblerBase::CodeObject(
                        &raw const (*this).masm_.base.base.base,
                    )),
                )),
            ))
        };
        RegExpMacroAssembler::LogCode(this as *mut RegExpMacroAssembler, isolate, code, re_data, flags);
        Cast_HeapObject_Code_DirectHandle(code, SourceLocation::CurrentIfDebug())
    }
}

// Skip the JS stack guard check for patterns whose register file fits within
// the stack limit's guaranteed slack: allocating it then can never push the
// stack past the point the check would catch, so the check is pure overhead
// on every match. This is the same slack that lets optimized JS elide the
// entry stack check for small leaf frames (see the static_assert and
// CodeGenerator::ShouldApplyOffsetToStackCheck).
pub const RegExpMacroAssemblerX64_GetCode_kMaxRegistersWithoutStackCheck: i32 = 32;

pub const RegExpMacroAssemblerX64_GetCode_kNumArguments: i32 = 1;

impl RegExpMacroAssemblerX64 {
    pub unsafe fn GoTo(this: *mut Self, to: *mut Label) {
        Assembler::jmp_Label_ptr(
            &raw mut (*this).masm_ as *mut Assembler,
            if !to.is_null() { to } else { &raw mut (*this).backtrack_label_ },
            Label::kFar,
        );
    }

    pub unsafe fn IfRegisterGE(this: *mut Self, reg: i32, comparand: i32, if_ge: *mut Label) {
        Assembler::cmpq_Operand_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            Self::register_location(this, reg),
            Immediate::new(comparand),
        );
        Self::BranchOrBacktrack(this, greater_equal, if_ge);
    }

    pub unsafe fn IfRegisterLT(this: *mut Self, reg: i32, comparand: i32, if_lt: *mut Label) {
        Assembler::cmpq_Operand_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            Self::register_location(this, reg),
            Immediate::new(comparand),
        );
        Self::BranchOrBacktrack(this, less, if_lt);
    }

    pub unsafe fn IfRegisterEqPos(this: *mut Self, reg: i32, if_eq: *mut Label) {
        Assembler::cmpq_Register_Operand(
            &raw mut (*this).masm_ as *mut Assembler,
            rdi,
            Self::register_location(this, reg),
        );
        Self::BranchOrBacktrack(this, equal, if_eq);
    }

    pub unsafe fn Implementation(this: *mut Self) -> RegExpMacroAssembler_IrregexpImplementation {
        RegExpMacroAssembler::kX64Implementation
    }

    pub unsafe fn PopCurrentPosition(this: *mut Self) { Self::Pop(this, rdi); }

    pub unsafe fn PopRegister(this: *mut Self, register_index: i32) {
        Self::Pop(this, rax);
        Assembler::movq_Operand_Register(
            &raw mut (*this).masm_ as *mut Assembler,
            Self::register_location(this, register_index),
            rax,
        );
    }

    pub unsafe fn PushBacktrack(this: *mut Self, label: *mut Label) {
        Self::Push_Label_ptr(this, label);
        Self::CheckStackLimit(this);
    }

    pub unsafe fn PushCurrentPosition(this: *mut Self) {
        Self::Push(this, rdi);
        Self::CheckStackLimit(this);
    }

    pub unsafe fn PushRegister(
        this: *mut Self,
        register_index: i32,
        check_stack_limit: RegExpMacroAssembler_StackCheckFlag,
    ) {
        Assembler::movq_Register_Operand(
            &raw mut (*this).masm_ as *mut Assembler,
            rax,
            Self::register_location(this, register_index),
        );
        Self::Push(this, rax);
        if check_stack_limit == reg_exp_macro_assembler_stack_check_flag::kCheckStackLimit {
            Self::CheckStackLimit(this);
        } else if FlagValues::slow_debug_code.to_bool() {
            Self::AssertAboveStackLimitMinusSlack(this);
        }
    }

    pub unsafe fn ReadCurrentPositionFromRegister(this: *mut Self, reg: i32) {
        Assembler::movq_Register_Operand(
            &raw mut (*this).masm_ as *mut Assembler,
            rdi,
            Self::register_location(this, reg),
        );
    }

    #[inline]
    pub unsafe fn ReadPositionFromRegister(this: *mut Self, dst: Register, reg: i32) {
        Assembler::movq_Register_Operand(
            &raw mut (*this).masm_ as *mut Assembler,
            dst,
            Self::register_location(this, reg),
        );
    }

    // Preserves a position-independent representation of the stack pointer in reg:
    // reg = top - sp.
    pub unsafe fn WriteStackPointerToRegister(this: *mut Self, reg: i32) {
        RegExpMacroAssembler::set_backtrack_stack_used(this as *mut RegExpMacroAssembler);
        Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, Self::regexp_stack(), Stack::kMemoryTopOffset);
            *v_1
        });
        Assembler::subq_Register_Register(
            &raw mut (*this).masm_ as *mut Assembler,
            rax,
            Self::backtrack_stackpointer(),
        );
        Assembler::movq_Operand_Register(
            &raw mut (*this).masm_ as *mut Assembler,
            Self::register_location(this, reg),
            rax,
        );
    }

    pub unsafe fn ReadStackPointerFromRegister(this: *mut Self, reg: i32) {
        RegExpMacroAssembler::set_backtrack_stack_used(this as *mut RegExpMacroAssembler);
        Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, Self::backtrack_stackpointer(), {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, Self::regexp_stack(), Stack::kMemoryTopOffset);
            *v_1
        });
        Assembler::subq_Register_Operand(
            &raw mut (*this).masm_ as *mut Assembler,
            Self::backtrack_stackpointer(),
            Self::register_location(this, reg),
        );
    }

    pub unsafe fn SetCurrentPositionFromEnd(this: *mut Self, by: i32) {
        let mut after_position = Label::new();
        MacroAssembler::Cmpq(
            &raw mut (*this).masm_,
            rdi,
            by.wrapping_neg().wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
        );
        Assembler::j_Label_ptr(
            &raw mut (*this).masm_ as *mut Assembler,
            greater_equal,
            &raw mut after_position,
            Label::kNear,
        );
        MacroAssembler::Move_Register_isize(
            &raw mut (*this).masm_,
            rdi,
            by.wrapping_neg().wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler))
                as isize,
        );
        // On RegExp code entry (where this operation is used), the character before
        // the current position is expected to be already loaded.
        // We have advanced the position, so it's safe to read backwards.
        Self::LoadCurrentCharacterUnchecked(this, -1, 1);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut after_position);
    }

    pub unsafe fn SetRegister(this: *mut Self, register_index: i32, to: i32) {
        Assembler::movq_Operand_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            Self::register_location(this, register_index),
            Immediate::new(to),
        );
    }

    pub unsafe fn Succeed(this: *mut Self) -> bool {
        Assembler::jmp_Label_ptr(
            &raw mut (*this).masm_ as *mut Assembler,
            &raw mut (*this).success_label_,
            Label::kFar,
        );
        RegExpMacroAssembler::global(this as *const RegExpMacroAssembler)
    }

    pub unsafe fn WriteCurrentPositionToRegister(this: *mut Self, reg: i32, cp_offset: i32) {
        if cp_offset == 0 {
            Assembler::movq_Operand_Register(
                &raw mut (*this).masm_ as *mut Assembler,
                Self::register_location(this, reg),
                rdi,
            );
        } else {
            Assembler::leaq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                rt::large!(v_1, Operand);
                Operand::ctor_Register_i32(
                    v_1,
                    rdi,
                    cp_offset.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
                );
                *v_1
            });
            Assembler::movq_Operand_Register(
                &raw mut (*this).masm_ as *mut Assembler,
                Self::register_location(this, reg),
                rax,
            );
        }
    }

    pub unsafe fn ClearRegisters(this: *mut Self, reg_from: i32, reg_to: i32) {
        Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, Self::kStringStartMinusOneOffset);
            *v_1
        });
        let mut reg = reg_from;
        while reg <= reg_to {
            Assembler::movq_Operand_Register(
                &raw mut (*this).masm_ as *mut Assembler,
                Self::register_location(this, reg),
                rax,
            );
            reg = reg.wrapping_add(1);
        }
    }

    pub unsafe fn CallCheckStackGuardState(this: *mut Self, extra_space: Immediate) {
        // This function call preserves no register values. Caller should
        // store anything volatile in a C call or overwritten by this function.
        MacroAssembler::PrepareCallCFunction(
            &raw mut (*this).masm_,
            RegExpMacroAssemblerX64_CallCheckStackGuardState_num_arguments,
        );
        Assembler::movq_Register_Immediate(&raw mut (*this).masm_ as *mut Assembler, (*kCArgRegs.p())[3], extra_space);
        Assembler::movq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, (*kCArgRegs.p())[2], rbp);
        Assembler::movq_Register_Register(
            &raw mut (*this).masm_ as *mut Assembler,
            (*kCArgRegs.p())[1],
            Self::code_object_pointer(),
        );
        Assembler::leaq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, (*kCArgRegs.p())[0], {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, -kSystemPointerSize);
            *v_1
        });
        let stack_check = ExternalReference::re_check_stack_guard_state();
        Self::CallCFunctionFromIrregexpCode(
            this,
            stack_check,
            RegExpMacroAssemblerX64_CallCheckStackGuardState_num_arguments,
        );
    }
}

// This function call preserves no register values. Caller should
// store anything volatile in a C call or overwritten by this function.
pub const RegExpMacroAssemblerX64_CallCheckStackGuardState_num_arguments: i32 = 4;

// Helper function for reading a value out of a stack frame.
pub unsafe fn frame_entry_i32(re_frame: usize, frame_offset: i32) -> *mut i32 {
    Memory_i32(re_frame.wrapping_add(frame_offset as usize))
}

pub unsafe fn frame_entry_Isolate_ptr(re_frame: usize, frame_offset: i32) -> *mut *mut Isolate {
    Memory_i32(re_frame.wrapping_add(frame_offset as usize)) as *mut *mut Isolate
}

pub unsafe fn frame_entry_address_const_u8_ptr(re_frame: usize, frame_offset: i32) -> *mut *const u8 {
    re_frame.wrapping_add(frame_offset as usize) as *mut *const u8
}

pub unsafe fn frame_entry_address_usize(re_frame: usize, frame_offset: i32) -> *mut usize {
    re_frame.wrapping_add(frame_offset as usize) as *mut usize
}

impl RegExpMacroAssemblerX64 {
    pub unsafe fn CheckStackGuardState(
        return_address: *mut usize,
        raw_code: usize,
        re_frame: usize,
        extra_space: usize,
    ) -> i32 {
        let re_code = SbxCast_71c5(
            TrustedCast_TrustedObject_Object_Tagged(
                Tagged_Object::new_usize(raw_code),
                SourceLocation::CurrentIfDebug(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        NativeRegExpMacroAssembler::CheckStackGuardState(
            *frame_entry_Isolate_ptr(re_frame, Self::kIsolateOffset),
            *frame_entry_i32(re_frame, Self::kStartIndexOffset),
            *frame_entry_i32(re_frame, Self::kDirectCallOffset),
            return_address,
            re_code,
            frame_entry_address_usize(re_frame, Self::kInputStringOffset),
            frame_entry_address_const_u8_ptr(re_frame, Self::kInputStartOffset),
            frame_entry_address_const_u8_ptr(re_frame, Self::kInputEndOffset),
            extra_space,
        )
    }

    pub unsafe fn register_location(this: *mut Self, register_index: i32) -> Operand {
        if (*this).num_registers_ <= register_index {
            (*this).num_registers_ = register_index.wrapping_add(1);
        }
        {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(
                v_1,
                rbp,
                Self::kRegisterZeroOffset.wrapping_sub(register_index.wrapping_mul(kSystemPointerSize)),
            );
            *v_1
        }
    }

    pub unsafe fn CheckPosition(this: *mut Self, cp_offset: i32, on_outside_input: *mut Label) {
        if cp_offset >= 0 {
            MacroAssembler::Cmp(
                &raw mut (*this).masm_,
                rdi,
                cp_offset
                    .wrapping_neg()
                    .wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
            );
            Self::BranchOrBacktrack(this, greater_equal, on_outside_input);
        } else {
            Assembler::leaq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                rt::large!(v_1, Operand);
                Operand::ctor_Register_i32(
                    v_1,
                    rdi,
                    cp_offset.wrapping_mul(RegExpMacroAssembler::char_size(this as *const RegExpMacroAssembler)),
                );
                *v_1
            });
            Assembler::cmpq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
                rt::large!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, rbp, Self::kStringStartMinusOneOffset);
                *v_2
            });
            Self::BranchOrBacktrack(this, less_equal, on_outside_input);
        }
    }

    pub unsafe fn BranchOrBacktrack(this: *mut Self, condition: Condition, to: *mut Label) {
        Assembler::j_Label_ptr(
            &raw mut (*this).masm_ as *mut Assembler,
            condition,
            if !to.is_null() { to } else { &raw mut (*this).backtrack_label_ },
            Label::kFar,
        );
    }

    #[inline]
    pub unsafe fn SafeCall(this: *mut Self, to: *mut Label) {
        Assembler::call_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, to);
    }

    #[inline]
    pub unsafe fn SafeCallTarget(this: *mut Self, label: *mut Label) {
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, label);
        Assembler::subq_Operand_Register(
            &raw mut (*this).masm_ as *mut Assembler,
            {
                rt::large!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rsp, 0);
                *v_1
            },
            Self::code_object_pointer(),
        );
    }

    #[inline]
    pub unsafe fn SafeReturn(this: *mut Self) {
        Assembler::addq_Operand_Register(
            &raw mut (*this).masm_ as *mut Assembler,
            {
                rt::large!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rsp, 0);
                *v_1
            },
            Self::code_object_pointer(),
        );
        Assembler::ret_(&raw mut (*this).masm_ as *mut Assembler, 0);
    }

    #[inline]
    pub unsafe fn Push(this: *mut Self, source: Register) {
        RegExpMacroAssembler::set_backtrack_stack_used(this as *mut RegExpMacroAssembler);
        Assembler::subq_Register_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            Self::backtrack_stackpointer(),
            Immediate::new(kIntSize),
        );
        Assembler::movl_Operand_Register(
            &raw mut (*this).masm_ as *mut Assembler,
            {
                rt::large!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, Self::backtrack_stackpointer(), 0);
                *v_1
            },
            source,
        );
    }

    pub unsafe fn FixupCodeRelativePositions(this: *mut Self) {
        for position in rt::values(
            IntVector::begin(&raw mut (*this).code_relative_fixup_positions_),
            IntVector::end(&raw mut (*this).code_relative_fixup_positions_),
        ) {
            // The position succeeds a relative label offset from position.
            // Patch the relative offset to be relative to the InstructionStream object
            // pointer instead.
            let patch_position: i32 = position.wrapping_sub(kIntSize);
            let offset = Assembler::long_at(&raw mut (*this).masm_.base.base.base.base, patch_position) as i32;
            Assembler::long_at_put(
                &raw mut (*this).masm_.base.base.base.base,
                patch_position,
                offset
                    .wrapping_add(position)
                    .wrapping_add(InstructionStream::kHeaderSize as i32)
                    .wrapping_sub(kHeapObjectTag) as u32,
            );
        }
        IntVector::clear(&raw mut (*this).code_relative_fixup_positions_);
    }

    #[inline]
    pub unsafe fn Push_Label_ptr(this: *mut Self, backtrack_target: *mut Label) {
        RegExpMacroAssembler::set_backtrack_stack_used(this as *mut RegExpMacroAssembler);
        Assembler::subq_Register_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            Self::backtrack_stackpointer(),
            Immediate::new(kIntSize),
        );
        Assembler::movl(
            &raw mut (*this).masm_ as *mut Assembler,
            {
                rt::large!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, Self::backtrack_stackpointer(), 0);
                *v_1
            },
            backtrack_target,
        );
        Self::MarkPositionForCodeRelativeFixup(this);
    }

    #[inline]
    pub unsafe fn Pop(this: *mut Self, target: Register) {
        RegExpMacroAssembler::set_backtrack_stack_used(this as *mut RegExpMacroAssembler);
        Assembler::movsxlq(&raw mut (*this).masm_ as *mut Assembler, target, {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, Self::backtrack_stackpointer(), 0);
            *v_1
        });
        Assembler::addq_Register_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            Self::backtrack_stackpointer(),
            Immediate::new(kIntSize),
        );
    }

    #[inline]
    pub unsafe fn Drop_(this: *mut Self) {
        RegExpMacroAssembler::set_backtrack_stack_used(this as *mut RegExpMacroAssembler);
        Assembler::addq_Register_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            Self::backtrack_stackpointer(),
            Immediate::new(kIntSize),
        );
    }

    pub unsafe fn CheckPreemption(this: *mut Self) {
        // Check for preemption.
        let mut no_preempt = Label::new();
        let stack_limit = ExternalReference::address_of_jslimit(Self::isolate(this));
        Assembler::load_rax(&raw mut (*this).masm_ as *mut Assembler, stack_limit);
        Assembler::cmpq_Register_Register(&raw mut (*this).masm_ as *mut Assembler, rsp, rax);
        Assembler::j_Label_ptr(&raw mut (*this).masm_ as *mut Assembler, above, &raw mut no_preempt, Label::kNear);
        Self::SafeCall(this, &raw mut (*this).check_preempt_label_);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut no_preempt);
    }

    pub unsafe fn CheckStackLimit(this: *mut Self) {
        let mut no_stack_overflow = Label::new();
        Assembler::cmpq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, Self::backtrack_stackpointer(), {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, Self::regexp_stack(), Stack::kLimitOffset);
            *v_1
        });
        Assembler::j_Label_ptr(
            &raw mut (*this).masm_ as *mut Assembler,
            above,
            &raw mut no_stack_overflow,
            Label::kNear,
        );
        Self::SafeCall(this, &raw mut (*this).stack_overflow_label_);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut no_stack_overflow);
    }

    pub unsafe fn AssertAboveStackLimitMinusSlack(this: *mut Self) {
        let mut no_stack_overflow = Label::new();
        Assembler::movq_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, rax, {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, Self::regexp_stack(), Stack::kLimitOffset);
            *v_1
        });
        Assembler::subq_Register_Immediate(
            &raw mut (*this).masm_ as *mut Assembler,
            rax,
            Immediate::new(Stack::kStackLimitSlackSize),
        );
        Assembler::cmpq_Register_Register(
            &raw mut (*this).masm_ as *mut Assembler,
            Self::backtrack_stackpointer(),
            rax,
        );
        Assembler::j_Label_ptr(
            &raw mut (*this).masm_ as *mut Assembler,
            above,
            &raw mut no_stack_overflow,
            Label::kNear,
        );
        Assembler::int3(&raw mut (*this).masm_ as *mut Assembler);
        Assembler::bind(&raw mut (*this).masm_ as *mut Assembler, &raw mut no_stack_overflow);
    }

    pub unsafe fn LoadCurrentCharacterUnchecked(this: *mut Self, cp_offset: i32, characters: i32) {
        if RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) as i32 == RegExpMacroAssembler::LATIN1 as i32
        {
            if characters == 4 {
                Assembler::movl_Register_Operand(
                    &raw mut (*this).masm_ as *mut Assembler,
                    Self::current_character(),
                    {
                        rt::large!(v_1, Operand);
                        Operand::ctor_Register_Register_ScaleFactor_i32(v_1, rsi, rdi, times_1, cp_offset);
                        *v_1
                    },
                );
            } else if characters == 2 {
                Assembler::movzxwl_Register_Operand(
                    &raw mut (*this).masm_ as *mut Assembler,
                    Self::current_character(),
                    {
                        rt::large!(v_2, Operand);
                        Operand::ctor_Register_Register_ScaleFactor_i32(v_2, rsi, rdi, times_1, cp_offset);
                        *v_2
                    },
                );
            } else {
                Assembler::movzxbl_Register_Operand(
                    &raw mut (*this).masm_ as *mut Assembler,
                    Self::current_character(),
                    {
                        rt::large!(v_3, Operand);
                        Operand::ctor_Register_Register_ScaleFactor_i32(v_3, rsi, rdi, times_1, cp_offset);
                        *v_3
                    },
                );
            }
        } else if characters == 2 {
            Assembler::movl_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, Self::current_character(), {
                rt::large!(v_4, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(
                    v_4,
                    rsi,
                    rdi,
                    times_1,
                    cp_offset.wrapping_mul(size_of::<u16>() as i32),
                );
                *v_4
            });
        } else {
            Assembler::movzxwl_Register_Operand(&raw mut (*this).masm_ as *mut Assembler, Self::current_character(), {
                rt::large!(v_5, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(
                    v_5,
                    rsi,
                    rdi,
                    times_1,
                    cp_offset.wrapping_mul(size_of::<u16>() as i32),
                );
                *v_5
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssemblerX64 {
    pub base: NativeRegExpMacroAssembler,
    pub masm_: MacroAssembler,
    // On x64, there is no reason to keep the kRootRegister uninitialized; we
    // could easily use it by 1. initializing it and 2. storing/restoring it
    // as callee-save on entry/exit.
    // But: on other platforms, specifically ia32, it would be tricky to enable
    // the kRootRegister since it's currently used for other purposes. Thus, for
    // consistency, we also keep it uninitialized here.
    pub no_root_array_scope_: NoRootArrayScope,
    pub code_relative_fixup_positions_: IntVector,
    // One greater than maximal register index actually used.
    pub num_registers_: i32,
    // Number of registers to output at the end (the saved registers
    // are always 0..num_saved_registers_-1)
    pub num_saved_registers_: i32,
    // Labels used internally.
    pub entry_label_: Label,
    pub start_label_: Label,
    pub success_label_: Label,
    pub backtrack_label_: Label,
    pub exit_label_: Label,
    pub check_preempt_label_: Label,
    pub stack_overflow_label_: Label,
    pub fallback_label_: Label,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMacroAssemblerX64_vtable {
    pub destroy: unsafe fn(*mut RegExpMacroAssemblerX64),
    pub delete: unsafe fn(*mut RegExpMacroAssemblerX64),
    pub GetCode: unsafe fn(*mut RegExpMacroAssemblerX64, usize, u32) -> DirectHandle_HeapObject,
    pub AbortedCodeGeneration: unsafe fn(*mut RegExpMacroAssemblerX64),
    pub AdvanceCurrentPosition: unsafe fn(*mut RegExpMacroAssemblerX64, i32),
    pub AdvanceRegister: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32),
    pub Backtrack: unsafe fn(*mut RegExpMacroAssemblerX64),
    pub Bind: unsafe fn(*mut RegExpMacroAssemblerX64, *mut Label),
    pub CheckCharacter: unsafe fn(*mut RegExpMacroAssemblerX64, u32, *mut Label),
    pub CheckCharacterAfterAnd: unsafe fn(*mut RegExpMacroAssemblerX64, u32, u32, *mut Label),
    pub CheckCharacterGT: unsafe fn(*mut RegExpMacroAssemblerX64, u16, *mut Label),
    pub CheckCharacterLT: unsafe fn(*mut RegExpMacroAssemblerX64, u16, *mut Label),
    pub CheckFixedLengthLoop: unsafe fn(*mut RegExpMacroAssemblerX64, *mut Label),
    pub CheckAtStart: unsafe fn(*mut RegExpMacroAssemblerX64, i32, *mut Label),
    pub CheckNotAtStart: unsafe fn(*mut RegExpMacroAssemblerX64, i32, *mut Label),
    pub CheckNotBackReference: unsafe fn(*mut RegExpMacroAssemblerX64, i32, bool, *mut Label),
    pub CheckNotBackReferenceIgnoreCase: unsafe fn(*mut RegExpMacroAssemblerX64, i32, bool, bool, *mut Label),
    pub CheckNotCharacter: unsafe fn(*mut RegExpMacroAssemblerX64, u32, *mut Label),
    pub CheckNotCharacterAfterAnd: unsafe fn(*mut RegExpMacroAssemblerX64, u32, u32, *mut Label),
    pub CheckNotCharacterAfterMinusAnd: unsafe fn(*mut RegExpMacroAssemblerX64, u16, u16, u16, *mut Label),
    pub CheckCharacterInRange: unsafe fn(*mut RegExpMacroAssemblerX64, u16, u16, *mut Label),
    pub CheckCharacterNotInRange: unsafe fn(*mut RegExpMacroAssemblerX64, u16, u16, *mut Label),
    pub CheckCharacterInRangeArray:
        unsafe fn(*mut RegExpMacroAssemblerX64, *const ZoneList_CharacterRange, *mut Label) -> bool,
    pub CheckCharacterNotInRangeArray:
        unsafe fn(*mut RegExpMacroAssemblerX64, *const ZoneList_CharacterRange, *mut Label) -> bool,
    pub CheckBitInTable: unsafe fn(*mut RegExpMacroAssemblerX64, usize, *mut Label),
    pub SkipUntilBitInTable:
        unsafe fn(*mut RegExpMacroAssemblerX64, i32, usize, usize, i32, i32, *mut Label, *mut Label),
    pub SkipUntilBitInTableUseSimd: unsafe fn(*mut RegExpMacroAssemblerX64, i32) -> bool,
    pub SkipUntilCharAnd: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilCharAndUseSimd: unsafe fn(*mut RegExpMacroAssemblerX64, i32) -> bool,
    pub SkipUntilCharAndSimd: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilChar: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilCharUseSimd: unsafe fn(*mut RegExpMacroAssemblerX64, i32) -> bool,
    pub SkipUntilCharSimd: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilCharOrChar: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilCharOrCharUseSimd: unsafe fn(*mut RegExpMacroAssemblerX64, i32) -> bool,
    pub SkipUntilCharOrCharSimd:
        unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, u32, u32, i32, *mut Label, *mut Label),
    pub SkipUntilGtOrNotBitInTable:
        unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, u32, usize, i32, *mut Label, *mut Label),
    pub SkipUntilOneOfMasked: unsafe fn(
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
    pub SkipUntilOneOfMasked3UseSimd:
        unsafe fn(*mut RegExpMacroAssemblerX64, *const RegExpMacroAssembler_SkipUntilOneOfMasked3Args) -> bool,
    pub SkipUntilOneOfMasked3:
        unsafe fn(*mut RegExpMacroAssemblerX64, *const RegExpMacroAssembler_SkipUntilOneOfMasked3Args),
    pub CanTableSwitchOnBits: unsafe fn(*mut RegExpMacroAssemblerX64) -> bool,
    pub TableSwitchOnBits: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, *mut Label),
    pub EmitTableSwitchTable: unsafe fn(*mut RegExpMacroAssemblerX64, *mut Label, Vector_const_Label_ptr),
    pub CheckPosition: unsafe fn(*mut RegExpMacroAssemblerX64, i32, *mut Label),
    pub CheckSpecialClassRanges: unsafe fn(*mut RegExpMacroAssemblerX64, StandardCharacterSet, *mut Label),
    pub BindJumpTarget: unsafe fn(*mut RegExpMacroAssemblerX64, *mut Label),
    pub Fail: unsafe fn(*mut RegExpMacroAssemblerX64),
    pub GoTo: unsafe fn(*mut RegExpMacroAssemblerX64, *mut Label),
    pub IfRegisterGE: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, *mut Label),
    pub IfRegisterLT: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32, *mut Label),
    pub IfRegisterEqPos: unsafe fn(*mut RegExpMacroAssemblerX64, i32, *mut Label),
    pub LoadCurrentCharacterImpl: unsafe fn(*mut RegExpMacroAssemblerX64, i32, *mut Label, bool, i32, i32),
    pub PopCurrentPosition: unsafe fn(*mut RegExpMacroAssemblerX64),
    pub PopRegister: unsafe fn(*mut RegExpMacroAssemblerX64, i32),
    pub PushBacktrack: unsafe fn(*mut RegExpMacroAssemblerX64, *mut Label),
    pub PushCurrentPosition: unsafe fn(*mut RegExpMacroAssemblerX64),
    pub PushRegister: unsafe fn(*mut RegExpMacroAssemblerX64, i32, RegExpMacroAssembler_StackCheckFlag),
    pub ReadCurrentPositionFromRegister: unsafe fn(*mut RegExpMacroAssemblerX64, i32),
    pub ReadStackPointerFromRegister: unsafe fn(*mut RegExpMacroAssemblerX64, i32),
    pub SetCurrentPositionFromEnd: unsafe fn(*mut RegExpMacroAssemblerX64, i32),
    pub SetRegister: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32),
    pub Succeed: unsafe fn(*mut RegExpMacroAssemblerX64) -> bool,
    pub WriteCurrentPositionToRegister: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32),
    pub ClearRegisters: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32),
    pub WriteStackPointerToRegister: unsafe fn(*mut RegExpMacroAssemblerX64, i32),
    pub RecordComment: unsafe fn(*mut RegExpMacroAssemblerX64, string_view),
    pub masm: unsafe fn(*mut RegExpMacroAssemblerX64) -> *mut MacroAssembler,
    pub Implementation: unsafe fn(*mut RegExpMacroAssemblerX64) -> RegExpMacroAssembler_IrregexpImplementation,
    pub set_backtrack_limit: unsafe fn(*mut RegExpMacroAssemblerX64, u32),
    pub set_can_fallback: unsafe fn(*mut RegExpMacroAssemblerX64, bool),
    pub set_fail_label: unsafe fn(*mut RegExpMacroAssemblerX64, *mut Label),
    pub prologue_pushes_fail_label: unsafe fn(*const RegExpMacroAssemblerX64) -> bool,
    pub set_global_mode: unsafe fn(*mut RegExpMacroAssemblerX64, RegExpMacroAssembler_GlobalMode),
    pub LoadCurrentCharacterUnchecked: unsafe fn(*mut RegExpMacroAssemblerX64, i32, i32),
}

impl rt::Destroy for RegExpMacroAssemblerX64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpMacroAssemblerX64) { RegExpMacroAssemblerX64::dtor(this) }
}

pub static RegExpMacroAssemblerX64_VTABLE: rt::Const<(rt::VTable<RegExpMacroAssemblerX64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpMacroAssemblerX64_vtable {
            destroy: RegExpMacroAssemblerX64::dtor,
            delete: |p0| unsafe {
                RegExpMacroAssemblerX64::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCode: |p0, p1, p2| unsafe {
                RegExpMacroAssemblerX64::GetCode(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            AbortedCodeGeneration: |p0| unsafe {
                RegExpMacroAssembler::AbortedCodeGeneration(p0 as *mut RegExpMacroAssembler)
            },
            AdvanceCurrentPosition: RegExpMacroAssemblerX64::AdvanceCurrentPosition,
            AdvanceRegister: RegExpMacroAssemblerX64::AdvanceRegister,
            Backtrack: RegExpMacroAssemblerX64::Backtrack,
            Bind: RegExpMacroAssemblerX64::Bind,
            CheckCharacter: RegExpMacroAssemblerX64::CheckCharacter,
            CheckCharacterAfterAnd: RegExpMacroAssemblerX64::CheckCharacterAfterAnd,
            CheckCharacterGT: RegExpMacroAssemblerX64::CheckCharacterGT,
            CheckCharacterLT: RegExpMacroAssemblerX64::CheckCharacterLT,
            CheckFixedLengthLoop: RegExpMacroAssemblerX64::CheckFixedLengthLoop,
            CheckAtStart: RegExpMacroAssemblerX64::CheckAtStart,
            CheckNotAtStart: RegExpMacroAssemblerX64::CheckNotAtStart,
            CheckNotBackReference: RegExpMacroAssemblerX64::CheckNotBackReference,
            CheckNotBackReferenceIgnoreCase: RegExpMacroAssemblerX64::CheckNotBackReferenceIgnoreCase,
            CheckNotCharacter: RegExpMacroAssemblerX64::CheckNotCharacter,
            CheckNotCharacterAfterAnd: RegExpMacroAssemblerX64::CheckNotCharacterAfterAnd,
            CheckNotCharacterAfterMinusAnd: RegExpMacroAssemblerX64::CheckNotCharacterAfterMinusAnd,
            CheckCharacterInRange: RegExpMacroAssemblerX64::CheckCharacterInRange,
            CheckCharacterNotInRange: RegExpMacroAssemblerX64::CheckCharacterNotInRange,
            CheckCharacterInRangeArray: RegExpMacroAssemblerX64::CheckCharacterInRangeArray,
            CheckCharacterNotInRangeArray: RegExpMacroAssemblerX64::CheckCharacterNotInRangeArray,
            CheckBitInTable: |p0, p1, p2| unsafe {
                RegExpMacroAssemblerX64::CheckBitInTable(p0, rt::same_bytes(p1), p2)
            },
            SkipUntilBitInTable: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssemblerX64::SkipUntilBitInTable(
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
            SkipUntilBitInTableUseSimd: RegExpMacroAssemblerX64::SkipUntilBitInTableUseSimd,
            SkipUntilCharAnd: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::SkipUntilCharAnd(p0 as *mut RegExpMacroAssembler, p1, p2, p3, p4, p5, p6, p7)
            },
            SkipUntilCharAndUseSimd: RegExpMacroAssemblerX64::SkipUntilCharAndUseSimd,
            SkipUntilCharAndSimd: RegExpMacroAssemblerX64::SkipUntilCharAndSimd,
            SkipUntilChar: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                RegExpMacroAssembler::SkipUntilChar(p0 as *mut RegExpMacroAssembler, p1, p2, p3, p4, p5, p6)
            },
            SkipUntilCharUseSimd: RegExpMacroAssemblerX64::SkipUntilCharUseSimd,
            SkipUntilCharSimd: RegExpMacroAssemblerX64::SkipUntilCharSimd,
            SkipUntilCharOrChar: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::SkipUntilCharOrChar(p0 as *mut RegExpMacroAssembler, p1, p2, p3, p4, p5, p6, p7)
            },
            SkipUntilCharOrCharUseSimd: RegExpMacroAssemblerX64::SkipUntilCharOrCharUseSimd,
            SkipUntilCharOrCharSimd: RegExpMacroAssemblerX64::SkipUntilCharOrCharSimd,
            SkipUntilGtOrNotBitInTable: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                RegExpMacroAssembler::SkipUntilGtOrNotBitInTable(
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
            SkipUntilOneOfMasked: RegExpMacroAssemblerX64::SkipUntilOneOfMasked,
            SkipUntilOneOfMasked3UseSimd: RegExpMacroAssemblerX64::SkipUntilOneOfMasked3UseSimd,
            SkipUntilOneOfMasked3: RegExpMacroAssemblerX64::SkipUntilOneOfMasked3,
            CanTableSwitchOnBits: RegExpMacroAssemblerX64::CanTableSwitchOnBits,
            TableSwitchOnBits: RegExpMacroAssemblerX64::TableSwitchOnBits,
            EmitTableSwitchTable: RegExpMacroAssemblerX64::EmitTableSwitchTable,
            CheckPosition: RegExpMacroAssemblerX64::CheckPosition,
            CheckSpecialClassRanges: RegExpMacroAssemblerX64::CheckSpecialClassRanges,
            BindJumpTarget: RegExpMacroAssemblerX64::BindJumpTarget,
            Fail: RegExpMacroAssemblerX64::Fail,
            GoTo: RegExpMacroAssemblerX64::GoTo,
            IfRegisterGE: RegExpMacroAssemblerX64::IfRegisterGE,
            IfRegisterLT: RegExpMacroAssemblerX64::IfRegisterLT,
            IfRegisterEqPos: RegExpMacroAssemblerX64::IfRegisterEqPos,
            LoadCurrentCharacterImpl: |p0, p1, p2, p3, p4, p5| unsafe {
                NativeRegExpMacroAssembler::LoadCurrentCharacterImpl(
                    p0 as *mut NativeRegExpMacroAssembler,
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                )
            },
            PopCurrentPosition: RegExpMacroAssemblerX64::PopCurrentPosition,
            PopRegister: RegExpMacroAssemblerX64::PopRegister,
            PushBacktrack: RegExpMacroAssemblerX64::PushBacktrack,
            PushCurrentPosition: RegExpMacroAssemblerX64::PushCurrentPosition,
            PushRegister: RegExpMacroAssemblerX64::PushRegister,
            ReadCurrentPositionFromRegister: RegExpMacroAssemblerX64::ReadCurrentPositionFromRegister,
            ReadStackPointerFromRegister: RegExpMacroAssemblerX64::ReadStackPointerFromRegister,
            SetCurrentPositionFromEnd: RegExpMacroAssemblerX64::SetCurrentPositionFromEnd,
            SetRegister: RegExpMacroAssemblerX64::SetRegister,
            Succeed: RegExpMacroAssemblerX64::Succeed,
            WriteCurrentPositionToRegister: RegExpMacroAssemblerX64::WriteCurrentPositionToRegister,
            ClearRegisters: RegExpMacroAssemblerX64::ClearRegisters,
            WriteStackPointerToRegister: RegExpMacroAssemblerX64::WriteStackPointerToRegister,
            RecordComment: RegExpMacroAssemblerX64::RecordComment,
            masm: RegExpMacroAssemblerX64::masm,
            Implementation: RegExpMacroAssemblerX64::Implementation,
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
                RegExpMacroAssembler::set_global_mode(p0 as *mut RegExpMacroAssembler, p1)
            },
            LoadCurrentCharacterUnchecked: RegExpMacroAssemblerX64::LoadCurrentCharacterUnchecked,
        },
    },));

impl RegExpMacroAssemblerX64 {
    #[inline]
    pub unsafe fn prologue_pushes_fail_label(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn RecordComment(this: *mut Self, comment: string_view) {
        AssemblerBase::RecordComment(
            &raw mut (*this).masm_.base.base.base.base.base,
            comment,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_80493.p() }),
        );
    }

    #[inline]
    pub unsafe fn masm(this: *mut Self) -> *mut MacroAssembler { &raw mut (*this).masm_ }

    // Offsets from rbp of function parameters and stored registers.
    pub const kFramePointerOffset: i32 = 0;

    // Above the frame pointer - function parameters and return address.
    pub const kReturnAddressOffset: i32 = Self::kFramePointerOffset + kSystemPointerSize;

    pub const kFrameAlign: i32 = Self::kReturnAddressOffset + kSystemPointerSize;

    // Below the frame pointer - the stack frame type marker and locals.
    pub const kFrameTypeOffset: i32 = Self::kFramePointerOffset - kSystemPointerSize;

    // In AMD64 ABI Calling Convention, the first six integer parameters
    // are passed as registers, and caller must allocate space on the stack
    // if it wants them stored. We push the parameters after the frame pointer.
    pub const kInputStringOffset: i32 = Self::kFrameTypeOffset - kSystemPointerSize;

    pub const kStartIndexOffset: i32 = Self::kInputStringOffset - kSystemPointerSize;

    pub const kInputStartOffset: i32 = Self::kStartIndexOffset - kSystemPointerSize;

    pub const kInputEndOffset: i32 = Self::kInputStartOffset - kSystemPointerSize;

    pub const kRegisterOutputOffset: i32 = Self::kInputEndOffset - kSystemPointerSize;

    // For the case of global regular expression, we have room to store at least
    // one set of capture results.  For the case of non-global regexp, we ignore
    // this value.
    pub const kNumOutputRegistersOffset: i32 = Self::kRegisterOutputOffset - kSystemPointerSize;

    pub const kDirectCallOffset: i32 = Self::kFrameAlign;

    pub const kIsolateOffset: i32 = Self::kDirectCallOffset + kSystemPointerSize;

    pub const kBackupRbxOffset: i32 = Self::kNumOutputRegistersOffset - kSystemPointerSize;

    pub const kBackupR12Offset: i32 = Self::kBackupRbxOffset - kSystemPointerSize;

    pub const kLastCalleeSaveRegister: i32 = Self::kBackupR12Offset;

    // When adding local variables remember to push space for them in
    // the frame in GetCode.
    pub const kSuccessfulCapturesOffset: i32 = Self::kLastCalleeSaveRegister - kSystemPointerSize;

    pub const kStringStartMinusOneOffset: i32 = Self::kSuccessfulCapturesOffset - kSystemPointerSize;

    pub const kBacktrackCountOffset: i32 = Self::kStringStartMinusOneOffset - kSystemPointerSize;

    // Stores the initial value of the regexp stack pointer in a
    // position-independent representation (in case the regexp stack grows and
    // thus moves).
    pub const kRegExpStackBasePointerOffset: i32 = Self::kBacktrackCountOffset - kSystemPointerSize;

    // First register address. Following registers are below it on the stack.
    pub const kRegisterZeroOffset: i32 = Self::kRegExpStackBasePointerOffset - kSystemPointerSize;

    // Initial size of code buffer.
    pub const kRegExpCodeSize: i32 = 1024;

    // The register containing the current character after LoadCurrentCharacter.
    #[inline]
    pub unsafe fn current_character() -> Register { rdx }

    // The register containing the backtrack stack top. Provides a meaningful
    // name to the register.
    #[inline]
    pub unsafe fn backtrack_stackpointer() -> Register { rbx }

    // The registers containing a self pointer to this code's InstructionStream
    // object.
    #[inline]
    pub unsafe fn code_object_pointer() -> Register { r8 }

    // Register holding the address of the regexp stack's thread-local block,
    // from which the stack limit, memory top and saved stack pointer are
    // loaded at Stack::k*Offset.
    #[inline]
    pub unsafe fn regexp_stack() -> Register { r12 }

    #[inline]
    pub unsafe fn CharSizeScaleFactor(this: *mut Self) -> ScaleFactor {
        match RegExpMacroAssembler::mode(this as *const RegExpMacroAssembler) {
            RegExpMacroAssembler::LATIN1 => return times_1,
            RegExpMacroAssembler::UC16 => return times_2,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn MarkPositionForCodeRelativeFixup(this: *mut Self) {
        IntVector::internal_push_back_i32_ref_f3443(
            &raw mut (*this).code_relative_fixup_positions_,
            &mut AssemblerBase::pc_offset(&raw const (*this).masm_.base.base.base.base.base),
        );
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        MacroAssemblerBase::isolate(&raw const (*this).masm_.base.base.base)
    }
}
