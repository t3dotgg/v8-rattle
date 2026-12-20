// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-array-builder.cc, src/interpreter/bytecode-array-builder.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::ast::ast::{AstNode, BinaryOperation, Expression, NaryOperation, Statement};
use crate::src::ast::ast_value_factory::{AstBigInt, AstConsString, AstRawString};
use crate::src::ast::scopes::Scope;
use crate::src::ast::variables::Variable;
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal};
use crate::src::base::numerics::safe_conversions::checked_cast_u16_CheckOnFailure_i32;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::handler_table::HandlerTable_CatchPrediction;
use crate::src::codegen::source_position_table::SourcePositionTableBuilder_RecordingMode;
use crate::src::common::globals::{
    AddStringConstantAndInternalizeVariant, ContextMode, CreateArgumentsType, LanguageMode, LookupHoistingMode,
    TypeofMode, context_mode, create_arguments_type, kNoSourcePosition, kNotAssigned, kUninitializedEmbeddedFeedback,
    language_mode, typeof_mode,
};
use crate::src::copies::base::flags::{DefineKeyedOwnPropertyFlags, DefineKeyedOwnPropertyInLiteralFlags};
use crate::src::copies::lib::__optional::optional::{__Cr_optional_Bytecode_7300e, optional_BytecodeSourceInfo};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle_TrustedByteArray, Handle_BytecodeArray, Handle_Object};
use crate::src::interpreter::bytecode_array_writer::BytecodeArrayWriter;
use crate::src::interpreter::bytecode_flags_and_tokens::{
    StoreLookupSlotFlags, TestTypeOfFlags, TestTypeOfFlags_LiteralFlag,
};
use crate::src::interpreter::bytecode_jump_table::BytecodeJumpTable;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLoopHeader};
use crate::src::interpreter::bytecode_node::BytecodeNode;
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::src::interpreter::bytecode_register_optimizer::{
    BytecodeRegisterOptimizer, BytecodeRegisterOptimizer_BytecodeWriter,
};
use crate::src::interpreter::bytecode_source_info::BytecodeSourceInfo;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes, bytecode};
use crate::src::interpreter::constant_array_builder::ConstantArrayBuilder;
use crate::src::interpreter::handler_table_builder::HandlerTableBuilder;
use crate::src::interpreter::interpreter_intrinsics::IntrinsicsHelper;
use crate::src::numbers::conversions::DoubleToSmiInteger;
use crate::src::objects::code::Code;
use crate::src::objects::feedback_vector::FeedbackVectorSpec;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::parsing::token::{Token, Token_Value};
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::zone::zone::{Zone, ZoneObject};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterTransferWriter {
    pub base: BytecodeRegisterOptimizer_BytecodeWriter,
    pub builder_: *mut BytecodeArrayBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterTransferWriter_vtable {
    pub destroy: unsafe fn(*mut RegisterTransferWriter),
    pub delete: unsafe fn(*mut RegisterTransferWriter),
    pub EmitLdar: unsafe fn(*mut RegisterTransferWriter, u32),
    pub EmitStar: unsafe fn(*mut RegisterTransferWriter, u32),
    pub EmitMov: unsafe fn(*mut RegisterTransferWriter, u32, u32),
}

pub static RegisterTransferWriter_VTABLE: rt::Const<(rt::VTable<RegisterTransferWriter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegisterTransferWriter_vtable {
            destroy: RegisterTransferWriter::dtor,
            delete: |p0| unsafe {
                RegisterTransferWriter::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<RegisterTransferWriter>());
            },
            EmitLdar: |p0, p1| unsafe { RegisterTransferWriter::EmitLdar(p0, rt::same_bytes(p1)) },
            EmitStar: |p0, p1| unsafe { RegisterTransferWriter::EmitStar(p0, rt::same_bytes(p1)) },
            EmitMov: |p0, p1, p2| unsafe {
                RegisterTransferWriter::EmitMov(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
        },
    },));

impl RegisterTransferWriter {
    #[inline]
    pub unsafe fn new(builder: *mut BytecodeArrayBuilder) -> Self {
        let mut this = Self { base: BytecodeRegisterOptimizer_BytecodeWriter::new(), builder_: builder };
        this.base.vptr = &raw const RegisterTransferWriter_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeRegisterOptimizer_BytecodeWriter::dtor(this as *mut BytecodeRegisterOptimizer_BytecodeWriter);
    }

    #[inline]
    pub unsafe fn EmitLdar(this: *mut Self, input: Register) {
        BytecodeArrayBuilder::OutputLdarRaw((*this).builder_, input);
    }

    #[inline]
    pub unsafe fn EmitStar(this: *mut Self, output: Register) {
        BytecodeArrayBuilder::OutputStarRaw((*this).builder_, output);
    }

    #[inline]
    pub unsafe fn EmitMov(this: *mut Self, input: Register, output: Register) {
        BytecodeArrayBuilder::OutputMovRaw((*this).builder_, input, output);
    }
}

impl BytecodeArrayBuilder {
    pub unsafe fn ctor(
        this: *mut Self,
        mut zone: *mut Zone,
        mut parameter_count: i32,
        locals_count: i32,
        feedback_vector_spec: *mut FeedbackVectorSpec,
        source_position_mode: SourcePositionTableBuilder_RecordingMode,
    ) {
        (*this).zone_ = zone;
        (*this).feedback_vector_spec_ = feedback_vector_spec;
        (*this).bytecode_generated_ = false;
        ConstantArrayBuilder::ctor(&raw mut (*this).constant_array_builder_, zone);
        HandlerTableBuilder::ctor(&raw mut (*this).handler_table_builder_, zone);
        (*this).parameter_count_ = checked_cast_u16_CheckOnFailure_i32(parameter_count);
        (*this).max_arguments_ = 0;
        (*this).local_register_count_ = locals_count;
        (*this).register_allocator_ = BytecodeRegisterAllocator::new(Self::fixed_register_count(this));
        BytecodeArrayWriter::ctor(
            &raw mut (*this).bytecode_array_writer_,
            zone,
            &raw mut (*this).constant_array_builder_,
            source_position_mode,
        );
        (*this).register_optimizer_ = std::ptr::null_mut::<BytecodeRegisterOptimizer>();
        (*this).latest_source_info_ = BytecodeSourceInfo::new();
        (*this).deferred_source_info_ = BytecodeSourceInfo::new();
        (*this).potentially_throwing_bytecode_count_ = 0;
        if (*v8_flags.p()).ignition_reo.to_bool() {
            (*this).register_optimizer_ = Zone::New_2ec6(
                zone,
                &raw mut zone,
                &mut &raw mut (*this).register_allocator_,
                &mut Self::fixed_register_count(this),
                &raw mut parameter_count,
                &mut Zone::New_ed74(zone, &mut { this }),
            );
        }
    }

    pub unsafe fn Parameter(this: *const Self, parameter_index: i32) -> Register {
        // The parameter indices are shifted by 1 (receiver is the
        // first entry).
        Register::FromParameterIndex(parameter_index.wrapping_add(1))
    }

    pub unsafe fn Receiver(this: *const Self) -> Register { Register::FromParameterIndex(0) }

    pub unsafe fn Local(this: *const Self, index: i32) -> Register { Register::new(index) }

    pub unsafe fn ToBytecodeArray_Isolate(this: *mut Self, isolate: *mut Isolate) -> Handle_BytecodeArray {
        (*this).bytecode_generated_ = true;
        let mut register_count = Self::total_register_count(this);
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::Flush((*this).register_optimizer_);
            register_count =
                BytecodeRegisterOptimizer::maxiumum_register_index((*this).register_optimizer_).wrapping_add(1);
        }
        let handler_table = HandlerTableBuilder::ToHandlerTable_Isolate(Self::handler_table_builder(this), isolate);
        BytecodeArrayWriter::ToBytecodeArray_Isolate(
            &raw mut (*this).bytecode_array_writer_,
            isolate,
            register_count,
            Self::parameter_count(this),
            Self::max_arguments(this),
            handler_table,
        )
    }

    pub unsafe fn ToBytecodeArray_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate) -> Handle_BytecodeArray {
        (*this).bytecode_generated_ = true;
        let mut register_count = Self::total_register_count(this);
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::Flush((*this).register_optimizer_);
            register_count =
                BytecodeRegisterOptimizer::maxiumum_register_index((*this).register_optimizer_).wrapping_add(1);
        }
        let handler_table =
            HandlerTableBuilder::ToHandlerTable_LocalIsolate(Self::handler_table_builder(this), isolate);
        BytecodeArrayWriter::ToBytecodeArray_LocalIsolate(
            &raw mut (*this).bytecode_array_writer_,
            isolate,
            register_count,
            Self::parameter_count(this),
            Self::max_arguments(this),
            handler_table,
        )
    }

    pub unsafe fn ToSourcePositionTable_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
    ) -> DirectHandle_TrustedByteArray {
        BytecodeArrayWriter::ToSourcePositionTable_Isolate(&raw mut (*this).bytecode_array_writer_, isolate)
    }

    pub unsafe fn ToSourcePositionTable_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> DirectHandle_TrustedByteArray {
        BytecodeArrayWriter::ToSourcePositionTable_LocalIsolate(&raw mut (*this).bytecode_array_writer_, isolate)
    }

    #[inline(always)]
    pub unsafe fn CurrentSourcePosition(this: *mut Self, bytecode: Bytecode) -> BytecodeSourceInfo {
        let mut source_position = BytecodeSourceInfo::new();
        if (*this).latest_source_info_.is_valid() {
            // Statement positions need to be emitted immediately.  Expression
            // positions can be pushed back until a bytecode is found that can
            // throw (if expression position filtering is turned on). We only
            // invalidate the existing source position information if it is used.
            if (*this).latest_source_info_.is_statement()
                || !(*v8_flags.p()).ignition_filter_expression_positions.to_bool()
                || !Bytecodes::IsWithoutExternalSideEffects(bytecode)
                || Bytecodes::IsJumpIfToBoolean(bytecode)
            {
                source_position = (*this).latest_source_info_;
                BytecodeSourceInfo::set_invalid(&raw mut (*this).latest_source_info_);
            }
        }
        source_position
    }

    pub unsafe fn SetDeferredSourceInfo(this: *mut Self, source_info: BytecodeSourceInfo) {
        if !source_info.is_valid() {
            return;
        }
        (*this).deferred_source_info_ = source_info;
    }

    pub unsafe fn AttachOrEmitDeferredSourceInfo(this: *mut Self, node: *mut BytecodeNode) {
        if !(*this).deferred_source_info_.is_valid() {
            return;
        }
        if !(*BytecodeNode::source_info(node)).is_valid() {
            BytecodeNode::set_source_info(node, (*this).deferred_source_info_);
        } else if (*this).deferred_source_info_.is_statement() && (*BytecodeNode::source_info(node)).is_expression() {
            let mut source_position = *BytecodeNode::source_info(node);
            BytecodeSourceInfo::MakeStatementPosition(
                &raw mut source_position,
                source_position.source_position(),
                true,
            );
            BytecodeNode::set_source_info(node, source_position);
        }
        BytecodeSourceInfo::set_invalid(&raw mut (*this).deferred_source_info_);
    }

    pub unsafe fn Write(this: *mut Self, node: *mut BytecodeNode) {
        Self::AttachOrEmitDeferredSourceInfo(this, node);
        if !Bytecodes::IsWithoutExternalSideEffects(BytecodeNode::bytecode(node)) {
            (*this).potentially_throwing_bytecode_count_ = (*this).potentially_throwing_bytecode_count_.wrapping_add(1);
        }
        BytecodeArrayWriter::Write(&raw mut (*this).bytecode_array_writer_, node);
    }

    pub unsafe fn WriteJump(this: *mut Self, node: *mut BytecodeNode, label: *mut BytecodeLabel) {
        Self::AttachOrEmitDeferredSourceInfo(this, node);
        BytecodeArrayWriter::WriteJump(&raw mut (*this).bytecode_array_writer_, node, label);
    }

    pub unsafe fn WriteJumpLoop(this: *mut Self, node: *mut BytecodeNode, loop_header: *mut BytecodeLoopHeader) {
        Self::AttachOrEmitDeferredSourceInfo(this, node);
        // JumpLoop can throw due to interrupt checks (stack overflow, termination).
        (*this).potentially_throwing_bytecode_count_ = (*this).potentially_throwing_bytecode_count_.wrapping_add(1);
        BytecodeArrayWriter::WriteJumpLoop(&raw mut (*this).bytecode_array_writer_, node, loop_header);
    }

    pub unsafe fn WriteSwitch(this: *mut Self, node: *mut BytecodeNode, jump_table: *mut BytecodeJumpTable) {
        Self::AttachOrEmitDeferredSourceInfo(this, node);
        BytecodeArrayWriter::WriteSwitch(&raw mut (*this).bytecode_array_writer_, node, jump_table);
    }

    pub unsafe fn OutputLdarRaw(this: *mut Self, reg: Register) {
        let operand = reg.ToOperand() as u32;
        let mut node = BytecodeNode::Ldar_u32(BytecodeSourceInfo::new(), operand);
        Self::Write(this, &raw mut node);
    }

    pub unsafe fn OutputStarRaw(this: *mut Self, reg: Register) {
        let operand = reg.ToOperand() as u32;
        let mut short_code: __Cr_optional_Bytecode_7300e = reg.TryToShortStar();
        let mut node: BytecodeNode = if short_code.to_bool() {
            BytecodeNode::new(*__Cr_optional_Bytecode_7300e::op_deref(&raw mut short_code), BytecodeSourceInfo::new())
        } else {
            BytecodeNode::Star_u32(BytecodeSourceInfo::new(), operand)
        };
        Self::Write(this, &raw mut node);
    }

    pub unsafe fn OutputMovRaw(this: *mut Self, src: Register, dest: Register) {
        let operand0 = src.ToOperand() as u32;
        let operand1 = dest.ToOperand() as u32;
        let mut node = BytecodeNode::Mov_u32_u32(BytecodeSourceInfo::new(), operand0, operand1);
        Self::Write(this, &raw mut node);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsignedOperandHelper_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsignedOperandHelper_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsignedOperandHelper_2 {
    pub _empty: u8,
}

impl UnsignedOperandHelper_3 {
    #[inline(always)]
    pub unsafe fn Convert_usize(builder: *mut BytecodeArrayBuilder, value: usize) -> u32 { value as u32 }
}

impl UnsignedOperandHelper_4 {
    #[inline(always)]
    pub unsafe fn Convert_usize(builder: *mut BytecodeArrayBuilder, value: usize) -> u32 { value as u32 }
}

impl UnsignedOperandHelper_2 {
    #[inline(always)]
    pub unsafe fn Convert_usize(builder: *mut BytecodeArrayBuilder, value: usize) -> u32 { value as u32 }
}

impl UnsignedOperandHelper_3 {
    #[inline(always)]
    pub unsafe fn Convert(builder: *mut BytecodeArrayBuilder, value: i32) -> u32 {
        Self::Convert_usize(builder, value as usize)
    }
}

impl UnsignedOperandHelper_4 {
    #[inline(always)]
    pub unsafe fn Convert(builder: *mut BytecodeArrayBuilder, value: i32) -> u32 {
        Self::Convert_usize(builder, value as usize)
    }
}

impl UnsignedOperandHelper_2 {
    #[inline(always)]
    pub unsafe fn Convert(builder: *mut BytecodeArrayBuilder, value: i32) -> u32 {
        Self::Convert_usize(builder, value as usize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelper_14 {
    pub _empty: u8,
}

impl OperandHelper_14 {
    #[inline(always)]
    pub unsafe fn Convert(builder: *mut BytecodeArrayBuilder, value: i32) -> u32 { value as u32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelper_15 {
    pub _empty: u8,
}

impl OperandHelper_15 {
    #[inline(always)]
    pub unsafe fn Convert(builder: *mut BytecodeArrayBuilder, reg: Register) -> u32 {
        BytecodeArrayBuilder::GetInputRegisterOperand(builder, reg)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelper_16 {
    pub _empty: u8,
}

impl OperandHelper_16 {
    #[inline(always)]
    pub unsafe fn Convert(builder: *mut BytecodeArrayBuilder, reg_list: RegisterList) -> u32 {
        BytecodeArrayBuilder::GetInputRegisterListOperand(builder, reg_list)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelper_17 {
    pub _empty: u8,
}

impl OperandHelper_17 {
    #[inline(always)]
    pub unsafe fn Convert(builder: *mut BytecodeArrayBuilder, reg_list: RegisterList) -> u32 {
        BytecodeArrayBuilder::GetInputRegisterListOperand(builder, reg_list)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelper_18 {
    pub _empty: u8,
}

impl OperandHelper_18 {
    #[inline(always)]
    pub unsafe fn Convert(builder: *mut BytecodeArrayBuilder, reg: Register) -> u32 {
        BytecodeArrayBuilder::GetOutputRegisterOperand(builder, reg)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelper_19 {
    pub _empty: u8,
}

impl OperandHelper_19 {
    #[inline(always)]
    pub unsafe fn Convert(builder: *mut BytecodeArrayBuilder, reg_list: RegisterList) -> u32 {
        BytecodeArrayBuilder::GetOutputRegisterListOperand(builder, reg_list)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelper_20 {
    pub _empty: u8,
}

impl OperandHelper_20 {
    #[inline(always)]
    pub unsafe fn Convert(builder: *mut BytecodeArrayBuilder, reg_list: RegisterList) -> u32 {
        BytecodeArrayBuilder::GetOutputRegisterListOperand(builder, reg_list)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelper_21 {
    pub _empty: u8,
}

impl OperandHelper_21 {
    #[inline(always)]
    pub unsafe fn Convert(builder: *mut BytecodeArrayBuilder, reg_list: RegisterList) -> u32 {
        BytecodeArrayBuilder::GetOutputRegisterListOperand(builder, reg_list)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelper_22 {
    pub _empty: u8,
}

impl OperandHelper_22 {
    #[inline(always)]
    pub unsafe fn Convert(builder: *mut BytecodeArrayBuilder, reg: Register) -> u32 {
        BytecodeArrayBuilder::GetInputOutputRegisterOperand(builder, reg)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_199_0_6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_68_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_81_3_14_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_80_3_15_9_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_196_5_19_13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_76_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_89_3_14_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_96_3_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_74_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_87_3_14_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_75_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_88_3_14_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_104_2_15_16_13_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_116_2_5_16_13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_105_2_15_16_13_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_106_2_15_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_107_2_15_15_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_108_2_15_15_15_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_114_2_4_16_13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_115_4_4_16_13_20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_109_2_15_16_13_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_110_2_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_111_2_15_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_112_2_15_15_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_113_2_15_16_13_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_141_2_15_1_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_118_3_15_16_13_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_120_3_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_119_3_15_16_13_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_137_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_136_2_8_9_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_144_2_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_145_2_15_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_143_2_8_9_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_138_2_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_140_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_148_2_8_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_146_2_8_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_147_2_8_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_150_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_139_2_8_9_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_135_2_8_9_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_152_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_151_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_149_2_15_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_197_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_94_3_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_63_5_15_15_1_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_65_1_15_15_1_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_60_5_15_8_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_61_5_15_8_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_101_3_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_100_3_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_71_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_84_3_14_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_73_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_86_3_14_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_103_0_15_15_20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_179_2_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_181_2_15_15_17_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_180_5_21_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_182_0_22 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_183_2_15_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_55_3_15_15_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_195_2_15_9_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_54_3_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_52_2_15_8_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_53_3_15_8_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_56_2_15_10_12_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_102_1_18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_142_2_8_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_93_3_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_198_0_11 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_117_2_3_16_13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_154_0_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_170_1_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_177_0_12_15_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_176_1_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_172_1_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_174_1_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_171_1_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_168_1_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_167_1_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_169_1_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_173_1_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_175_1_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_153_4_12_14_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_20_2_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_22_2_15_10_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_21_2_15_10_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_25_2_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_24_2_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_19_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_36_2_8_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_37_2_8_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_23_2_15_10_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_26_2_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_45_2_8_10_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_49_2_8_10_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_44_2_8_10_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_48_2_8_10_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_46_2_8_9_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_50_2_8_9_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_43_2_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_47_2_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_57_2_14_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_15_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_13_2_14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_17_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_16_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_18_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_14_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_12_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_11_2_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_98_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_72_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_85_3_14_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_28_0_15_18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_70_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_83_3_14_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_95_3_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_30_0_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_29_1_18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_186_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_194_2_15_19_13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_187_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_62_5_15_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_59_5_15_8_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_184_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_67_5_15_10_12_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_66_5_8_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_77_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_90_3_14_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_78_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_79_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_92_3_14_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_91_3_14_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_41_1_15_10_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_39_1_15_10_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_42_1_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_40_1_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_38_5_8_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_64_5_15_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_51_3_8_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_58_1_14_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_69_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_82_3_14_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_193_1_15_16_13_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_192_0_15_8_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_178_1_8_12_14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_121_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_122_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_124_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_126_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_128_3_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_127_3_15_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_123_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_125_3_15_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_33_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_31_3_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_35_3_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_34_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_32_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_185_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_191_0_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_188_1_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_190_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_189_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_134_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_97_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_129_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_130_3_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_131_3_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_132_1_18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_133_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder_99_3_9 {
    pub _empty: u8,
}

impl BytecodeNodeBuilder_199_0_6 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_199_0(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_199_0_6(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 199),
            UnsignedOperandHelper_3::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_68_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_68_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_68_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 68),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_81_3_14_7 {
    #[inline(always)]
    pub unsafe fn Make_i32_i32(builder: *mut BytecodeArrayBuilder, operands: i32, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_81_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_81_3_14_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 81),
            OperandHelper_14::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_80_3_15_9_1 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32_u8(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
        operands_4: u8,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_80_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_80_3_15_9_1(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 80),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_3::Convert(builder, operands_4 as i32),
        )
    }
}

impl BytecodeNodeBuilder_196_5_19_13 {
    #[inline(always)]
    pub unsafe fn Make_RegisterList_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: RegisterList,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_196_5(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_196_5_19_13(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 196),
            OperandHelper_19::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_76_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_76_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_76_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 76),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_89_3_14_7 {
    #[inline(always)]
    pub unsafe fn Make_i32_i32(builder: *mut BytecodeArrayBuilder, operands: i32, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_89_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_89_3_14_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 89),
            OperandHelper_14::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_96_3_7 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_96_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_96_3_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 96),
            UnsignedOperandHelper_3::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_74_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_74_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_74_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 74),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_87_3_14_7 {
    #[inline(always)]
    pub unsafe fn Make_i32_i32(builder: *mut BytecodeArrayBuilder, operands: i32, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_87_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_87_3_14_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 87),
            OperandHelper_14::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_75_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_75_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_75_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 75),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_88_3_14_7 {
    #[inline(always)]
    pub unsafe fn Make_i32_i32(builder: *mut BytecodeArrayBuilder, operands: i32, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_88_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_88_3_14_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 88),
            OperandHelper_14::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_104_2_15_16_13_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_RegisterList_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: RegisterList,
        operands_4: i32,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_104_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_104_2_15_16_13_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 104),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_16::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
            UnsignedOperandHelper_2::Convert(builder, operands_5),
        )
    }
}

impl BytecodeNodeBuilder_116_2_5_16_13 {
    #[inline(always)]
    pub unsafe fn Make_i32_RegisterList_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: i32,
        operands_3: RegisterList,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_116_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_116_2_5_16_13(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 116),
            UnsignedOperandHelper_3::Convert(builder, operands),
            OperandHelper_16::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_105_2_15_16_13_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_RegisterList_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: RegisterList,
        operands_4: i32,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_105_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_105_2_15_16_13_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 105),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_16::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
            UnsignedOperandHelper_2::Convert(builder, operands_5),
        )
    }
}

impl BytecodeNodeBuilder_106_2_15_15_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_106_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_106_2_15_15_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 106),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_15::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_107_2_15_15_15_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_Register_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
        operands_4: Register,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_107_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_107_2_15_15_15_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 107),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_15::Convert(builder, operands_3),
            OperandHelper_15::Convert(builder, operands_4),
            UnsignedOperandHelper_2::Convert(builder, operands_5),
        )
    }
}

impl BytecodeNodeBuilder_108_2_15_15_15_15_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_5d38(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
        operands_4: Register,
        operands_5: Register,
        operands_6: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_108_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_108_2_15_15_15_15_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 108),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_15::Convert(builder, operands_3),
            OperandHelper_15::Convert(builder, operands_4),
            OperandHelper_15::Convert(builder, operands_5),
            UnsignedOperandHelper_2::Convert(builder, operands_6),
        )
    }
}

impl BytecodeNodeBuilder_114_2_4_16_13 {
    #[inline(always)]
    pub unsafe fn Make_i32_RegisterList_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: i32,
        operands_3: RegisterList,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_114_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_114_2_4_16_13(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 114),
            UnsignedOperandHelper_4::Convert(builder, operands),
            OperandHelper_16::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_115_4_4_16_13_20 {
    #[inline(always)]
    pub unsafe fn Make_u16_RegisterList_0128(
        builder: *mut BytecodeArrayBuilder,
        operands: u16,
        operands_3: RegisterList,
        operands_4: i32,
        operands_5: RegisterList,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_115_4(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_115_4_4_16_13_20(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 115),
            UnsignedOperandHelper_4::Convert(builder, operands as i32),
            OperandHelper_16::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
            OperandHelper_20::Convert(builder, operands_5),
        )
    }
}

impl BytecodeNodeBuilder_109_2_15_16_13_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_RegisterList_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: RegisterList,
        operands_4: i32,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_109_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_109_2_15_16_13_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 109),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_16::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
            UnsignedOperandHelper_2::Convert(builder, operands_5),
        )
    }
}

impl BytecodeNodeBuilder_110_2_15_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_110_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_110_2_15_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 110),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_111_2_15_15_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_111_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_111_2_15_15_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 111),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_15::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_112_2_15_15_15_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_Register_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
        operands_4: Register,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_112_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_112_2_15_15_15_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 112),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_15::Convert(builder, operands_3),
            OperandHelper_15::Convert(builder, operands_4),
            UnsignedOperandHelper_2::Convert(builder, operands_5),
        )
    }
}

impl BytecodeNodeBuilder_113_2_15_16_13_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_RegisterList_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: RegisterList,
        operands_4: i32,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_113_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_113_2_15_16_13_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 113),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_16::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
            UnsignedOperandHelper_2::Convert(builder, operands_5),
        )
    }
}

impl BytecodeNodeBuilder_141_2_15_1_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_141_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_141_2_15_1_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 141),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_118_3_15_16_13_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_RegisterList_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: RegisterList,
        operands_4: i32,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_118_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_118_3_15_16_13_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 118),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_16::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
            UnsignedOperandHelper_2::Convert(builder, operands_5),
        )
    }
}

impl BytecodeNodeBuilder_120_3_15_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_120_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_120_3_15_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 120),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_119_3_15_16_13_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_RegisterList_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: RegisterList,
        operands_4: i32,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_119_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_119_3_15_16_13_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 119),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_16::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
            UnsignedOperandHelper_2::Convert(builder, operands_5),
        )
    }
}

impl BytecodeNodeBuilder_137_3 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_137_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_137_3(BytecodeArrayBuilder::CurrentSourcePosition(builder, 137))
    }
}

impl BytecodeNodeBuilder_136_2_8_9_1 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: usize,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_136_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_136_2_8_9_1(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 136),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_3::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_144_2_8 {
    #[inline(always)]
    pub unsafe fn Make_usize(builder: *mut BytecodeArrayBuilder, operands: usize) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_144_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_144_2_8(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 144),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_145_2_15_8 {
    #[inline(always)]
    pub unsafe fn Make_Register_usize(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: usize,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_145_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_145_2_15_8(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 145),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert_usize(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_143_2_8_9_1 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: usize,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_143_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_143_2_8_9_1(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 143),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_3::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_138_2_9 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_138_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_138_2_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 138),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_140_2 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_140_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_140_2(BytecodeArrayBuilder::CurrentSourcePosition(builder, 140))
    }
}

impl BytecodeNodeBuilder_148_2_8_12 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32(builder: *mut BytecodeArrayBuilder, operands: usize, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_148_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_148_2_8_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 148),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_146_2_8_12 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32(builder: *mut BytecodeArrayBuilder, operands: usize, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_146_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_146_2_8_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 146),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_147_2_8_12 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32(builder: *mut BytecodeArrayBuilder, operands: usize, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_147_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_147_2_8_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 147),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_150_2 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_150_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_150_2(BytecodeArrayBuilder::CurrentSourcePosition(builder, 150))
    }
}

impl BytecodeNodeBuilder_139_2_8_9_1 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: usize,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_139_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_139_2_8_9_1(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 139),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_3::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_135_2_8_9_2 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: usize,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_135_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_135_2_8_9_2(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 135),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_4::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_152_2 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_152_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_152_2(BytecodeArrayBuilder::CurrentSourcePosition(builder, 152))
    }
}

impl BytecodeNodeBuilder_151_2 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_151_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_151_2(BytecodeArrayBuilder::CurrentSourcePosition(builder, 151))
    }
}

impl BytecodeNodeBuilder_149_2_15_8 {
    #[inline(always)]
    pub unsafe fn Make_Register_usize(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: usize,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_149_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_149_2_15_8(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 149),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert_usize(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_197_4 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_197_4(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_197_4(BytecodeArrayBuilder::CurrentSourcePosition(builder, 197))
    }
}

impl BytecodeNodeBuilder_94_3_7 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_94_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_94_3_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 94),
            UnsignedOperandHelper_3::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_63_5_15_15_1_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_d26f(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
        operands_4: DefineKeyedOwnPropertyFlags,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_63_5(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_63_5_15_15_1_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 63),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_15::Convert(builder, operands_3),
            UnsignedOperandHelper_3::Convert(builder, operands_4.to_i32()),
            UnsignedOperandHelper_2::Convert(builder, operands_5),
        )
    }
}

impl BytecodeNodeBuilder_65_1_15_15_1_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_8f4e(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
        operands_4: DefineKeyedOwnPropertyInLiteralFlags,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_65_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_65_1_15_15_1_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 65),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_15::Convert(builder, operands_3),
            UnsignedOperandHelper_3::Convert(builder, operands_4.to_i32()),
            UnsignedOperandHelper_2::Convert(builder, operands_5),
        )
    }
}

impl BytecodeNodeBuilder_60_5_15_8_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_usize_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: usize,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_60_5(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_60_5_15_8_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 60),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert_usize(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_61_5_15_8_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_usize_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: usize,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_61_5(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_61_5_15_8_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 61),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert_usize(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_101_3_15 {
    #[inline(always)]
    pub unsafe fn Make_Register(builder: *mut BytecodeArrayBuilder, operands: Register) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_101_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_101_3_15(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 101),
            OperandHelper_15::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_100_3_15 {
    #[inline(always)]
    pub unsafe fn Make_Register(builder: *mut BytecodeArrayBuilder, operands: Register) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_100_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_100_3_15(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 100),
            OperandHelper_15::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_71_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_71_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_71_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 71),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_84_3_14_7 {
    #[inline(always)]
    pub unsafe fn Make_i32_i32(builder: *mut BytecodeArrayBuilder, operands: i32, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_84_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_84_3_14_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 84),
            OperandHelper_14::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_73_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_73_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_73_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 73),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_86_3_14_7 {
    #[inline(always)]
    pub unsafe fn Make_i32_i32(builder: *mut BytecodeArrayBuilder, operands: i32, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_86_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_86_3_14_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 86),
            OperandHelper_14::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_103_0_15_15_20 {
    #[inline(always)]
    pub unsafe fn Make_Register_Register_RegisterList(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
        operands_4: RegisterList,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_103_0(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_103_0_15_15_20(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 103),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_15::Convert(builder, operands_3),
            OperandHelper_20::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_179_2_15 {
    #[inline(always)]
    pub unsafe fn Make_Register(builder: *mut BytecodeArrayBuilder, operands: Register) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_179_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_179_2_15(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 179),
            OperandHelper_15::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_181_2_15_15_17_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_3aba(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
        operands_4: RegisterList,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_181_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_181_2_15_15_17_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 181),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_15::Convert(builder, operands_3),
            OperandHelper_17::Convert(builder, operands_4),
            UnsignedOperandHelper_2::Convert(builder, operands_5),
        )
    }
}

impl BytecodeNodeBuilder_180_5_21_9 {
    #[inline(always)]
    pub unsafe fn Make_RegisterList_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: RegisterList,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_180_5(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_180_5_21_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 180),
            OperandHelper_21::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_182_0_22 {
    #[inline(always)]
    pub unsafe fn Make_Register(builder: *mut BytecodeArrayBuilder, operands: Register) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_182_0(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_182_0_22(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 182),
            OperandHelper_22::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_183_2_15_15_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_183_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_183_2_15_15_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 183),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_15::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_55_3_15_15_15_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_Register_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
        operands_4: Register,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_55_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_55_3_15_15_15_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 55),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_15::Convert(builder, operands_3),
            OperandHelper_15::Convert(builder, operands_4),
            UnsignedOperandHelper_2::Convert(builder, operands_5),
        )
    }
}

impl BytecodeNodeBuilder_195_2_15_9_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_195_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_195_2_15_9_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 195),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_54_3_15_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_54_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_54_3_15_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 54),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_52_2_15_8_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_usize_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: usize,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_52_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_52_2_15_8_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 52),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert_usize(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_53_3_15_8_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_usize_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: usize,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_53_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_53_3_15_8_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 53),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert_usize(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_56_2_15_10_12_15_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32_i32_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
        operands_4: i32,
        operands_5: Register,
        operands_6: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_56_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_56_2_15_10_12_15_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 56),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
            OperandHelper_15::Convert(builder, operands_5),
            UnsignedOperandHelper_2::Convert(builder, operands_6),
        )
    }
}

impl BytecodeNodeBuilder_102_1_18 {
    #[inline(always)]
    pub unsafe fn Make_Register(builder: *mut BytecodeArrayBuilder, operands: Register) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_102_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_102_1_18(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 102),
            OperandHelper_18::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_142_2_8_9 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32(builder: *mut BytecodeArrayBuilder, operands: usize, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_142_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_142_2_8_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 142),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_93_3_7 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_93_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_93_3_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 93),
            UnsignedOperandHelper_3::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_198_0_11 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_198_0(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_198_0_11(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 198),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_117_2_3_16_13 {
    #[inline(always)]
    pub unsafe fn Make_i32_RegisterList_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: i32,
        operands_3: RegisterList,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_117_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_117_2_3_16_13(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 117),
            UnsignedOperandHelper_3::Convert(builder, operands),
            OperandHelper_16::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_154_0_12 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_154_0(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_154_0_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 154),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_170_1_12 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_170_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_170_1_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 170),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_177_0_12_15_15 {
    #[inline(always)]
    pub unsafe fn Make_i32_Register_Register(
        builder: *mut BytecodeArrayBuilder,
        operands: i32,
        operands_3: Register,
        operands_4: Register,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_177_0(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_177_0_12_15_15(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 177),
            UnsignedOperandHelper_2::Convert(builder, operands),
            OperandHelper_15::Convert(builder, operands_3),
            OperandHelper_15::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_176_1_12 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_176_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_176_1_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 176),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_172_1_12 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_172_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_172_1_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 172),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_174_1_12 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_174_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_174_1_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 174),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_171_1_12 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_171_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_171_1_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 171),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_168_1_12 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_168_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_168_1_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 168),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_167_1_12 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_167_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_167_1_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 167),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_169_1_12 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_169_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_169_1_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 169),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_173_1_12 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_173_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_173_1_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 173),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_175_1_12 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_175_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_175_1_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 175),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_153_4_12_14_9 {
    #[inline(always)]
    pub unsafe fn Make_i32_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: i32,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_153_4(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_153_4_12_14_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 153),
            UnsignedOperandHelper_2::Convert(builder, operands),
            OperandHelper_14::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_20_2_8 {
    #[inline(always)]
    pub unsafe fn Make_usize(builder: *mut BytecodeArrayBuilder, operands: usize) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_20_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_20_2_8(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 20),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_22_2_15_10_12 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_22_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_22_2_15_10_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 22),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_21_2_15_10_12 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_21_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_21_2_15_10_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 21),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_25_2_10 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_25_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_25_2_10(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 25),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_24_2_10 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_24_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_24_2_10(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 24),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_19_2 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_19_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_19_2(BytecodeArrayBuilder::CurrentSourcePosition(builder, 19))
    }
}

impl BytecodeNodeBuilder_36_2_8_9 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32(builder: *mut BytecodeArrayBuilder, operands: usize, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_36_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_36_2_8_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 36),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_37_2_8_9 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32(builder: *mut BytecodeArrayBuilder, operands: usize, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_37_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_37_2_8_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 37),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_23_2_15_10_12 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_23_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_23_2_15_10_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 23),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_26_2_10 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_26_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_26_2_10(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 26),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_45_2_8_10_12 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: usize,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_45_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_45_2_8_10_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 45),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_49_2_8_10_12 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: usize,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_49_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_49_2_8_10_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 49),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_44_2_8_10_12 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: usize,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_44_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_44_2_8_10_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 44),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_48_2_8_10_12 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: usize,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_48_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_48_2_8_10_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 48),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_46_2_8_9_12 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: usize,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_46_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_46_2_8_9_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 46),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_50_2_8_9_12 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: usize,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_50_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_50_2_8_9_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 50),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_43_2_8 {
    #[inline(always)]
    pub unsafe fn Make_usize(builder: *mut BytecodeArrayBuilder, operands: usize) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_43_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_43_2_8(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 43),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_47_2_8 {
    #[inline(always)]
    pub unsafe fn Make_usize(builder: *mut BytecodeArrayBuilder, operands: usize) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_47_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_47_2_8(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 47),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_57_2_14_12 {
    #[inline(always)]
    pub unsafe fn Make_i32_i32(builder: *mut BytecodeArrayBuilder, operands: i32, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_57_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_57_2_14_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 57),
            OperandHelper_14::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_15_2 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_15_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_15_2(BytecodeArrayBuilder::CurrentSourcePosition(builder, 15))
    }
}

impl BytecodeNodeBuilder_13_2_14 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_13_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_13_2_14(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 13),
            OperandHelper_14::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_17_2 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_17_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_17_2(BytecodeArrayBuilder::CurrentSourcePosition(builder, 17))
    }
}

impl BytecodeNodeBuilder_16_2 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_16_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_16_2(BytecodeArrayBuilder::CurrentSourcePosition(builder, 16))
    }
}

impl BytecodeNodeBuilder_18_2 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_18_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_18_2(BytecodeArrayBuilder::CurrentSourcePosition(builder, 18))
    }
}

impl BytecodeNodeBuilder_14_2 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_14_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_14_2(BytecodeArrayBuilder::CurrentSourcePosition(builder, 14))
    }
}

impl BytecodeNodeBuilder_12_2 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_12_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_12_2(BytecodeArrayBuilder::CurrentSourcePosition(builder, 12))
    }
}

impl BytecodeNodeBuilder_11_2_15 {
    #[inline(always)]
    pub unsafe fn Make_Register(builder: *mut BytecodeArrayBuilder, operands: Register) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_11_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_11_2_15(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 11),
            OperandHelper_15::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_98_3 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_98_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_98_3(BytecodeArrayBuilder::CurrentSourcePosition(builder, 98))
    }
}

impl BytecodeNodeBuilder_72_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_72_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_72_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 72),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_85_3_14_7 {
    #[inline(always)]
    pub unsafe fn Make_i32_i32(builder: *mut BytecodeArrayBuilder, operands: i32, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_85_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_85_3_14_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 85),
            OperandHelper_14::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_28_0_15_18 {
    #[inline(always)]
    pub unsafe fn Make_Register_Register(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_28_0(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_28_0_15_18(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 28),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_18::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_70_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_70_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_70_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 70),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_83_3_14_7 {
    #[inline(always)]
    pub unsafe fn Make_i32_i32(builder: *mut BytecodeArrayBuilder, operands: i32, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_83_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_83_3_14_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 83),
            OperandHelper_14::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_95_3_7 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_95_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_95_3_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 95),
            UnsignedOperandHelper_3::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_30_0_15 {
    #[inline(always)]
    pub unsafe fn Make_Register(builder: *mut BytecodeArrayBuilder, operands: Register) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_30_0(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_30_0_15(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 30),
            OperandHelper_15::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_29_1_18 {
    #[inline(always)]
    pub unsafe fn Make_Register(builder: *mut BytecodeArrayBuilder, operands: Register) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_29_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_29_1_18(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 29),
            OperandHelper_18::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_186_1 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_186_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_186_1(BytecodeArrayBuilder::CurrentSourcePosition(builder, 186))
    }
}

impl BytecodeNodeBuilder_194_2_15_19_13 {
    #[inline(always)]
    pub unsafe fn Make_Register_RegisterList_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: RegisterList,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_194_2(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_194_2_15_19_13(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 194),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_19::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_187_1 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_187_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_187_1(BytecodeArrayBuilder::CurrentSourcePosition(builder, 187))
    }
}

impl BytecodeNodeBuilder_62_5_15_15_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_62_5(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_62_5_15_15_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 62),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_15::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_59_5_15_8_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_usize_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: usize,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_59_5(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_59_5_15_8_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 59),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert_usize(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_184_3 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_184_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_184_3(BytecodeArrayBuilder::CurrentSourcePosition(builder, 184))
    }
}

impl BytecodeNodeBuilder_67_5_15_10_12_15_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32_i32_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
        operands_4: i32,
        operands_5: Register,
        operands_6: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_67_5(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_67_5_15_10_12_15_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 67),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
            OperandHelper_15::Convert(builder, operands_5),
            UnsignedOperandHelper_2::Convert(builder, operands_6),
        )
    }
}

impl BytecodeNodeBuilder_66_5_8_9 {
    #[inline(always)]
    pub unsafe fn Make_usize_usize(
        builder: *mut BytecodeArrayBuilder,
        operands: usize,
        operands_3: usize,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_66_5(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_66_5_8_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 66),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert_usize(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_77_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_77_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_77_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 77),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_90_3_14_7 {
    #[inline(always)]
    pub unsafe fn Make_i32_i32(builder: *mut BytecodeArrayBuilder, operands: i32, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_90_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_90_3_14_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 90),
            OperandHelper_14::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_78_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_78_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_78_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 78),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_79_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_79_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_79_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 79),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_92_3_14_7 {
    #[inline(always)]
    pub unsafe fn Make_i32_i32(builder: *mut BytecodeArrayBuilder, operands: i32, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_92_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_92_3_14_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 92),
            OperandHelper_14::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_91_3_14_7 {
    #[inline(always)]
    pub unsafe fn Make_i32_i32(builder: *mut BytecodeArrayBuilder, operands: i32, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_91_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_91_3_14_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 91),
            OperandHelper_14::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_41_1_15_10_12 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_41_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_41_1_15_10_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 41),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_39_1_15_10_12 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_39_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_39_1_15_10_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 39),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_42_1_10 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_42_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_42_1_10(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 42),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_40_1_10 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_40_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_40_1_10(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 40),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_38_5_8_9 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32(builder: *mut BytecodeArrayBuilder, operands: usize, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_38_5(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_38_5_8_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 38),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_64_5_15_15_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_64_5(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_64_5_15_15_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 64),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_15::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_51_3_8_1 {
    #[inline(always)]
    pub unsafe fn Make_usize_u8(builder: *mut BytecodeArrayBuilder, operands: usize, operands_3: u8) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_51_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_51_3_8_1(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 51),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3 as i32),
        )
    }
}

impl BytecodeNodeBuilder_58_1_14_12 {
    #[inline(always)]
    pub unsafe fn Make_i32_i32(builder: *mut BytecodeArrayBuilder, operands: i32, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_58_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_58_1_14_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 58),
            OperandHelper_14::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_69_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_69_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_69_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 69),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_82_3_14_7 {
    #[inline(always)]
    pub unsafe fn Make_i32_i32(builder: *mut BytecodeArrayBuilder, operands: i32, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_82_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_82_3_14_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 82),
            OperandHelper_14::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_193_1_15_16_13_12 {
    #[inline(always)]
    pub unsafe fn Make_Register_RegisterList_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: RegisterList,
        operands_4: i32,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_193_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_193_1_15_16_13_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 193),
            OperandHelper_15::Convert(builder, operands),
            OperandHelper_16::Convert(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
            UnsignedOperandHelper_2::Convert(builder, operands_5),
        )
    }
}

impl BytecodeNodeBuilder_192_0_15_8_12 {
    #[inline(always)]
    pub unsafe fn Make_Register_usize_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: usize,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_192_0(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_192_0_15_8_12(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 192),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert_usize(builder, operands_3),
            UnsignedOperandHelper_2::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_178_1_8_12_14 {
    #[inline(always)]
    pub unsafe fn Make_usize_i32_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: usize,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_178_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_178_1_8_12_14(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 178),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
            OperandHelper_14::Convert(builder, operands_4),
        )
    }
}

impl BytecodeNodeBuilder_121_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_121_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_121_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 121),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_122_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_122_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_122_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 122),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_124_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_124_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_124_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 124),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_126_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_126_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_126_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 126),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_128_3_15_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_128_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_128_3_15_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 128),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_127_3_15_9 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_127_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_127_3_15_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 127),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_2::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_123_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_123_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_123_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 123),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_125_3_15_7 {
    #[inline(always)]
    pub unsafe fn Make_Register_i32(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_125_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_125_3_15_7(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 125),
            OperandHelper_15::Convert(builder, operands),
            UnsignedOperandHelper_3::Convert(builder, operands_3),
        )
    }
}

impl BytecodeNodeBuilder_33_3 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_33_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_33_3(BytecodeArrayBuilder::CurrentSourcePosition(builder, 33))
    }
}

impl BytecodeNodeBuilder_31_3_15 {
    #[inline(always)]
    pub unsafe fn Make_Register(builder: *mut BytecodeArrayBuilder, operands: Register) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_31_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_31_3_15(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 31),
            OperandHelper_15::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_35_3_1 {
    #[inline(always)]
    pub unsafe fn Make_u8(builder: *mut BytecodeArrayBuilder, operands: u8) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_35_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_35_3_1(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 35),
            UnsignedOperandHelper_3::Convert(builder, operands as i32),
        )
    }
}

impl BytecodeNodeBuilder_34_3 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_34_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_34_3(BytecodeArrayBuilder::CurrentSourcePosition(builder, 34))
    }
}

impl BytecodeNodeBuilder_32_3 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_32_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_32_3(BytecodeArrayBuilder::CurrentSourcePosition(builder, 32))
    }
}

impl BytecodeNodeBuilder_185_1 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_185_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_185_1(BytecodeArrayBuilder::CurrentSourcePosition(builder, 185))
    }
}

impl BytecodeNodeBuilder_191_0_15 {
    #[inline(always)]
    pub unsafe fn Make_Register(builder: *mut BytecodeArrayBuilder, operands: Register) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_191_0(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_191_0_15(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 191),
            OperandHelper_15::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_188_1_8 {
    #[inline(always)]
    pub unsafe fn Make_usize(builder: *mut BytecodeArrayBuilder, operands: usize) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_188_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_188_1_8(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 188),
            UnsignedOperandHelper_2::Convert_usize(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_190_1 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_190_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_190_1(BytecodeArrayBuilder::CurrentSourcePosition(builder, 190))
    }
}

impl BytecodeNodeBuilder_189_1 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_189_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_189_1(BytecodeArrayBuilder::CurrentSourcePosition(builder, 189))
    }
}

impl BytecodeNodeBuilder_134_3 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_134_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_134_3(BytecodeArrayBuilder::CurrentSourcePosition(builder, 134))
    }
}

impl BytecodeNodeBuilder_97_3 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_97_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_97_3(BytecodeArrayBuilder::CurrentSourcePosition(builder, 97))
    }
}

impl BytecodeNodeBuilder_129_3 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_129_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_129_3(BytecodeArrayBuilder::CurrentSourcePosition(builder, 129))
    }
}

impl BytecodeNodeBuilder_130_3_9 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_130_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_130_3_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 130),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_131_3_9 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_131_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_131_3_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 131),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_132_1_18 {
    #[inline(always)]
    pub unsafe fn Make_Register(builder: *mut BytecodeArrayBuilder, operands: Register) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_132_1(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_132_1_18(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 132),
            OperandHelper_18::Convert(builder, operands),
        )
    }
}

impl BytecodeNodeBuilder_133_3 {
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_133_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_133_3(BytecodeArrayBuilder::CurrentSourcePosition(builder, 133))
    }
}

impl BytecodeNodeBuilder_99_3_9 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode_99_3(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        BytecodeNode::Create_99_3_9(
            BytecodeArrayBuilder::CurrentSourcePosition(builder, 99),
            UnsignedOperandHelper_2::Convert(builder, operands),
        )
    }
}

impl BytecodeArrayBuilder {
    #[inline(always)]
    pub unsafe fn CreateAbortNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_199_0_6::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateAddNode_Register_i32(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_68_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateAddSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_81_3_14_7::Make_i32_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateAdd_StringConstant_InternalizeNode_Register_i32_u8(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: u8,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_80_3_15_9_1::Make_Register_i32_u8(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateArrayDestructureNode_RegisterList_i32(
        this: *mut Self,
        operands: RegisterList,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_196_5_19_13::Make_RegisterList_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateBitwiseAndNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_76_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateBitwiseAndSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_89_3_14_7::Make_i32_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateBitwiseNotNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_96_3_7::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateBitwiseOrNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_74_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateBitwiseOrSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_87_3_14_7::Make_i32_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateBitwiseXorNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_75_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateBitwiseXorSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_88_3_14_7::Make_i32_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateCallAnyReceiverNode_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_104_2_15_16_13_9::Make_Register_RegisterList_i32_i32(
            this, operands, operands_2, operands_3, operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateCallJSRuntimeNode_i32_RegisterList_i32(
        this: *mut Self,
        operands: i32,
        operands_2: RegisterList,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_116_2_5_16_13::Make_i32_RegisterList_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateCallProperty0Node_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_106_2_15_15_9::Make_Register_Register_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateCallProperty1Node_Register_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_107_2_15_15_15_9::Make_Register_Register_Register_i32(
            this, operands, operands_2, operands_3, operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateCallProperty2Node_Register_3c1c(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: Register,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_108_2_15_15_15_15_9::Make_Register_5d38(
            this, operands, operands_2, operands_3, operands_4, operands_5,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateCallPropertyNode_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_105_2_15_16_13_9::Make_Register_RegisterList_i32_i32(
            this, operands, operands_2, operands_3, operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateCallRuntimeForPairNode_u16_RegisterList_2c8a(
        this: *mut Self,
        operands: u16,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: RegisterList,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_115_4_4_16_13_20::Make_u16_RegisterList_0128(
            this, operands, operands_2, operands_3, operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateCallRuntimeNode_i32_RegisterList_i32(
        this: *mut Self,
        operands: i32,
        operands_2: RegisterList,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_114_2_4_16_13::Make_i32_RegisterList_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateCallUndefinedReceiver0Node_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_110_2_15_9::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateCallUndefinedReceiver1Node_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_111_2_15_15_9::Make_Register_Register_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateCallUndefinedReceiver2Node_Register_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_112_2_15_15_15_9::Make_Register_Register_Register_i32(
            this, operands, operands_2, operands_3, operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateCallUndefinedReceiverNode_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_109_2_15_16_13_9::Make_Register_RegisterList_i32_i32(
            this, operands, operands_2, operands_3, operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateCallWithSpreadNode_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_113_2_15_16_13_9::Make_Register_RegisterList_i32_i32(
            this, operands, operands_2, operands_3, operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateCloneObjectNode_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_141_2_15_1_9::Make_Register_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateConstructForwardAllArgsNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_120_3_15_9::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateConstructNode_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_118_3_15_16_13_9::Make_Register_RegisterList_i32_i32(
            this, operands, operands_2, operands_3, operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateConstructWithSpreadNode_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_119_3_15_16_13_9::Make_Register_RegisterList_i32_i32(
            this, operands, operands_2, operands_3, operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateCreateArrayFromIterableNode(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder_137_3::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateArrayLiteralNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_136_2_8_9_1::Make_usize_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateBlockContextNode_usize(this: *mut Self, operands: usize) -> BytecodeNode {
        BytecodeNodeBuilder_144_2_8::Make_usize(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateCatchContextNode_Register_usize(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_145_2_15_8::Make_Register_usize(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateClosureNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_143_2_8_9_1::Make_usize_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateEmptyArrayLiteralNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_138_2_9::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateEmptyObjectLiteralNode(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder_140_2::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateEvalContextNode_usize_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_148_2_8_12::Make_usize_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateFunctionContextNode_usize_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_146_2_8_12::Make_usize_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateFunctionContextWithCellsNode_usize_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_147_2_8_12::Make_usize_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateMappedArgumentsNode(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder_150_2::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateObjectLiteralNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_139_2_8_9_1::Make_usize_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateRegExpLiteralNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_135_2_8_9_2::Make_usize_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateRestParameterNode(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder_152_2::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateUnmappedArgumentsNode(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder_151_2::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateWithContextNode_Register_usize(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_149_2_15_8::Make_Register_usize(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateDebuggerNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_197_4::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateDecNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_94_3_7::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateDefineKeyedOwnPropertyInLiteralNode_Register_b2d3(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: DefineKeyedOwnPropertyInLiteralFlags,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_65_1_15_15_1_9::Make_Register_8f4e(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn CreateDefineKeyedOwnPropertyNode_Register_bd56(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: DefineKeyedOwnPropertyFlags,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_63_5_15_15_1_9::Make_Register_d26f(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn CreateDefineNamedOwnPropertyInLiteralNode_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_61_5_15_8_9::Make_Register_usize_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateDefineNamedOwnPropertyNode_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_60_5_15_8_9::Make_Register_usize_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateDeletePropertySloppyNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_101_3_15::Make_Register(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateDeletePropertyStrictNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_100_3_15::Make_Register(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateDivNode_Register_i32(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_71_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateDivSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_84_3_14_7::Make_i32_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateExpNode_Register_i32(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_73_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateExpSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_86_3_14_7::Make_i32_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateFindNonDefaultConstructorOrConstructNode_Register_Register_RegisterList(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: RegisterList,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_103_0_15_15_20::Make_Register_Register_RegisterList(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateForInEnumerateNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_179_2_15::Make_Register(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateForInNextNode_Register_5783(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: RegisterList,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_181_2_15_15_17_9::Make_Register_3aba(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn CreateForInPrepareNode_RegisterList_i32(
        this: *mut Self,
        operands: RegisterList,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_180_5_21_9::Make_RegisterList_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateForInStepNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_182_0_22::Make_Register(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateForOfNextNode_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_183_2_15_15_9::Make_Register_Register_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateGetEnumeratedKeyedPropertyNode_Register_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_55_3_15_15_15_9::Make_Register_Register_Register_i32(
            this, operands, operands_2, operands_3, operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateGetIteratorNode_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_195_2_15_9_9::Make_Register_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateGetKeyedPropertyNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_54_3_15_9::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateGetNamedPropertyFromSuperNode_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_53_3_15_8_9::Make_Register_usize_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateGetNamedPropertyNode_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_52_2_15_8_9::Make_Register_usize_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateGetPrivateFieldNode_Register_i32_i32_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
        operands_4: Register,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_56_2_15_10_12_15_9::Make_Register_i32_i32_Register_i32(
            this, operands, operands_2, operands_3, operands_4, operands_5,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateGetSuperConstructorNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_102_1_18::Make_Register(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateGetTemplateObjectNode_usize_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_142_2_8_9::Make_usize_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateIncBlockCounterNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_198_0_11::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateIncNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_93_3_7::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateInvokeIntrinsicNode_i32_RegisterList_i32(
        this: *mut Self,
        operands: i32,
        operands_2: RegisterList,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_117_2_3_16_13::Make_i32_RegisterList_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfFalseNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_170_1_12::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfForInDoneNode_i32_Register_Register(
        this: *mut Self,
        operands: i32,
        operands_2: Register,
        operands_3: Register,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_177_0_12_15_15::Make_i32_Register_Register(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfJSReceiverNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_176_1_12::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfNotNullNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_172_1_12::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfNotUndefinedNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_174_1_12::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfNullNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_171_1_12::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfToBooleanFalseNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_168_1_12::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfToBooleanTrueNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_167_1_12::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfTrueNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_169_1_12::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfUndefinedNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_173_1_12::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfUndefinedOrNullNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_175_1_12::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpLoopNode_i32_i32_i32(
        this: *mut Self,
        operands: i32,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_153_4_12_14_9::Make_i32_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_154_0_12::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaConstantNode_usize(this: *mut Self, operands: usize) -> BytecodeNode {
        BytecodeNodeBuilder_20_2_8::Make_usize(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaContextSlotNoCellNode_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_21_2_15_10_12::Make_Register_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaContextSlotNode_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_22_2_15_10_12::Make_Register_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaCurrentContextSlotNoCellNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_24_2_10::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaCurrentContextSlotNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_25_2_10::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaFalseNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_19_2::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateLdaGlobalInsideTypeofNode_usize_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_37_2_8_9::Make_usize_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaGlobalNode_usize_i32(this: *mut Self, operands: usize, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_36_2_8_9::Make_usize_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaImmutableContextSlotNode_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_23_2_15_10_12::Make_Register_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaImmutableCurrentContextSlotNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_26_2_10::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaLookupContextSlotInsideTypeofNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_49_2_8_10_12::Make_usize_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaLookupContextSlotNoCellInsideTypeofNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_48_2_8_10_12::Make_usize_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaLookupContextSlotNoCellNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_44_2_8_10_12::Make_usize_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaLookupContextSlotNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_45_2_8_10_12::Make_usize_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaLookupGlobalSlotInsideTypeofNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_50_2_8_9_12::Make_usize_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaLookupGlobalSlotNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_46_2_8_9_12::Make_usize_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaLookupSlotInsideTypeofNode_usize(this: *mut Self, operands: usize) -> BytecodeNode {
        BytecodeNodeBuilder_47_2_8::Make_usize(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaLookupSlotNode_usize(this: *mut Self, operands: usize) -> BytecodeNode {
        BytecodeNodeBuilder_43_2_8::Make_usize(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaModuleVariableNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_57_2_14_12::Make_i32_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaNullNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_15_2::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateLdaSmiNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_13_2_14::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaTdzHoleNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_17_2::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateLdaTheHoleNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_16_2::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateLdaTrueNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_18_2::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateLdaUndefinedNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_14_2::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateLdaZeroNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_12_2::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateLdarNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_11_2_15::Make_Register(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateLogicalNotNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_98_3::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateModNode_Register_i32(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_72_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateModSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_85_3_14_7::Make_i32_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateMovNode_Register_Register(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_28_0_15_18::Make_Register_Register(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateMulNode_Register_i32(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_70_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateMulSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_83_3_14_7::Make_i32_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateNegateNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_95_3_7::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreatePopContextNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_30_0_15::Make_Register(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreatePushContextNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_29_1_18::Make_Register(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateReThrowNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_186_1::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateResumeGeneratorNode_Register_RegisterList_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_194_2_15_19_13::Make_Register_RegisterList_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateReturnNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_187_1::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateSetKeyedPropertyNode_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_62_5_15_15_9::Make_Register_Register_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateSetNamedPropertyNode_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_59_5_15_8_9::Make_Register_usize_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateSetPendingMessageNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_184_3::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateSetPrivateFieldNode_Register_i32_i32_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
        operands_4: Register,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_67_5_15_10_12_15_9::Make_Register_i32_i32_Register_i32(
            this, operands, operands_2, operands_3, operands_4, operands_5,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateSetPrototypePropertiesNode_usize_usize(
        this: *mut Self,
        operands: usize,
        operands_2: usize,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_66_5_8_9::Make_usize_usize(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateShiftLeftNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_77_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateShiftLeftSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_90_3_14_7::Make_i32_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateShiftRightLogicalNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_79_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateShiftRightLogicalSmiNode_i32_i32(
        this: *mut Self,
        operands: i32,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_92_3_14_7::Make_i32_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateShiftRightNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_78_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateShiftRightSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_91_3_14_7::Make_i32_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateStaContextSlotNoCellNode_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_39_1_15_10_12::Make_Register_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateStaContextSlotNode_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_41_1_15_10_12::Make_Register_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateStaCurrentContextSlotNoCellNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_40_1_10::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateStaCurrentContextSlotNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_42_1_10::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateStaGlobalNode_usize_i32(this: *mut Self, operands: usize, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_38_5_8_9::Make_usize_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateStaInArrayLiteralNode_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_64_5_15_15_9::Make_Register_Register_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateStaLookupSlotNode_usize_u8(this: *mut Self, operands: usize, operands_2: u8) -> BytecodeNode {
        BytecodeNodeBuilder_51_3_8_1::Make_usize_u8(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateStaModuleVariableNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_58_1_14_12::Make_i32_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateSubNode_Register_i32(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_69_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateSubSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_82_3_14_7::Make_i32_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateSuspendGeneratorNode_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_193_1_15_16_13_12::Make_Register_RegisterList_i32_i32(
            this, operands, operands_2, operands_3, operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateSwitchOnGeneratorStateNode_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_192_0_15_8_12::Make_Register_usize_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateSwitchOnSmiNoFeedbackNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_178_1_8_12_14::Make_usize_i32_i32(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateTestEqualNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_121_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateTestEqualStrictNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_122_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateTestGreaterThanNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_124_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateTestGreaterThanOrEqualNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_126_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateTestInNode_Register_i32(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_128_3_15_9::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateTestInstanceOfNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_127_3_15_9::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateTestLessThanNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_123_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateTestLessThanOrEqualNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_125_3_15_7::Make_Register_i32(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateTestNullNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_33_3::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateTestReferenceEqualNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_31_3_15::Make_Register(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateTestTypeOfNode_u8(this: *mut Self, operands: u8) -> BytecodeNode {
        BytecodeNodeBuilder_35_3_1::Make_u8(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateTestUndefinedNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_34_3::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateTestUndetectableNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_32_3::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateThrowIfNotSuperConstructorNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_191_0_15::Make_Register(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateThrowNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_185_1::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateThrowReferenceErrorIfTdzHoleNode_usize(this: *mut Self, operands: usize) -> BytecodeNode {
        BytecodeNodeBuilder_188_1_8::Make_usize(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateThrowSuperAlreadyCalledIfNotTdzHoleNode(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder_190_1::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateThrowSuperNotCalledIfTdzHoleNode(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder_189_1::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateToBooleanLogicalNotNode(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder_97_3::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateToBooleanNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_134_3::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateToNameNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_129_3::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateToNumberNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_130_3_9::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateToNumericNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_131_3_9::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateToObjectNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_132_1_18::Make_Register(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateToStringNode(this: *mut Self) -> BytecodeNode { BytecodeNodeBuilder_133_3::Make(this) }

    #[inline(always)]
    pub unsafe fn CreateTypeOfNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_99_3_9::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn OutputAbort_i32(this: *mut Self, operands: i32) {
        let mut node = Self::CreateAbortNode_i32(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputAdd_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateAddNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputAddSmi_i32_i32(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::CreateAddSmiNode_i32_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputAdd_StringConstant_Internalize_Register_i32_u8(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: u8,
    ) {
        let mut node =
            Self::CreateAdd_StringConstant_InternalizeNode_Register_i32_u8(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputArrayDestructure_RegisterList_i32(this: *mut Self, operands: RegisterList, operands_2: i32) {
        let mut node = Self::CreateArrayDestructureNode_RegisterList_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputBitwiseAnd_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateBitwiseAndNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputBitwiseAndSmi_i32_i32(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::CreateBitwiseAndSmiNode_i32_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputBitwiseNot_i32(this: *mut Self, operands: i32) {
        let mut node = Self::CreateBitwiseNotNode_i32(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputBitwiseOr_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateBitwiseOrNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputBitwiseOrSmi_i32_i32(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::CreateBitwiseOrSmiNode_i32_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputBitwiseXor_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateBitwiseXorNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputBitwiseXorSmi_i32_i32(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::CreateBitwiseXorSmiNode_i32_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCallAnyReceiver_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = Self::CreateCallAnyReceiverNode_Register_RegisterList_i32_i32(
            this, operands, operands_2, operands_3, operands_4,
        );
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCallJSRuntime_i32_RegisterList_i32(
        this: *mut Self,
        operands: i32,
        operands_2: RegisterList,
        operands_3: i32,
    ) {
        let mut node = Self::CreateCallJSRuntimeNode_i32_RegisterList_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCallProperty0_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) {
        let mut node = Self::CreateCallProperty0Node_Register_Register_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCallProperty1_Register_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) {
        let mut node = Self::CreateCallProperty1Node_Register_Register_Register_i32(
            this, operands, operands_2, operands_3, operands_4,
        );
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCallProperty2_Register_4fcf(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: Register,
        operands_5: i32,
    ) {
        let mut node =
            Self::CreateCallProperty2Node_Register_3c1c(this, operands, operands_2, operands_3, operands_4, operands_5);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCallProperty_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = Self::CreateCallPropertyNode_Register_RegisterList_i32_i32(
            this, operands, operands_2, operands_3, operands_4,
        );
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCallRuntime_i32_RegisterList_i32(
        this: *mut Self,
        operands: i32,
        operands_2: RegisterList,
        operands_3: i32,
    ) {
        let mut node = Self::CreateCallRuntimeNode_i32_RegisterList_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCallRuntimeForPair_u16_RegisterList_2e69(
        this: *mut Self,
        operands: u16,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: RegisterList,
    ) {
        let mut node = Self::CreateCallRuntimeForPairNode_u16_RegisterList_2c8a(
            this, operands, operands_2, operands_3, operands_4,
        );
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCallUndefinedReceiver0_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateCallUndefinedReceiver0Node_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCallUndefinedReceiver1_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) {
        let mut node =
            Self::CreateCallUndefinedReceiver1Node_Register_Register_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCallUndefinedReceiver2_Register_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) {
        let mut node = Self::CreateCallUndefinedReceiver2Node_Register_Register_Register_i32(
            this, operands, operands_2, operands_3, operands_4,
        );
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCallUndefinedReceiver_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = Self::CreateCallUndefinedReceiverNode_Register_RegisterList_i32_i32(
            this, operands, operands_2, operands_3, operands_4,
        );
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCallWithSpread_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = Self::CreateCallWithSpreadNode_Register_RegisterList_i32_i32(
            this, operands, operands_2, operands_3, operands_4,
        );
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCloneObject_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::CreateCloneObjectNode_Register_i32_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputConstruct_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node =
            Self::CreateConstructNode_Register_RegisterList_i32_i32(this, operands, operands_2, operands_3, operands_4);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputConstructForwardAllArgs_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateConstructForwardAllArgsNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputConstructWithSpread_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = Self::CreateConstructWithSpreadNode_Register_RegisterList_i32_i32(
            this, operands, operands_2, operands_3, operands_4,
        );
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCreateArrayFromIterable(this: *mut Self) {
        let mut node = Self::CreateCreateArrayFromIterableNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCreateArrayLiteral_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::CreateCreateArrayLiteralNode_usize_i32_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCreateBlockContext_usize(this: *mut Self, operands: usize) {
        let mut node = Self::CreateCreateBlockContextNode_usize(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCreateCatchContext_Register_usize(this: *mut Self, operands: Register, operands_2: usize) {
        let mut node = Self::CreateCreateCatchContextNode_Register_usize(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCreateClosure_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::CreateCreateClosureNode_usize_i32_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCreateEmptyArrayLiteral_i32(this: *mut Self, operands: i32) {
        let mut node = Self::CreateCreateEmptyArrayLiteralNode_i32(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCreateEmptyObjectLiteral(this: *mut Self) {
        let mut node = Self::CreateCreateEmptyObjectLiteralNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCreateEvalContext_usize_i32(this: *mut Self, operands: usize, operands_2: i32) {
        let mut node = Self::CreateCreateEvalContextNode_usize_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCreateFunctionContext_usize_i32(this: *mut Self, operands: usize, operands_2: i32) {
        let mut node = Self::CreateCreateFunctionContextNode_usize_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCreateFunctionContextWithCells_usize_i32(this: *mut Self, operands: usize, operands_2: i32) {
        let mut node = Self::CreateCreateFunctionContextWithCellsNode_usize_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCreateMappedArguments(this: *mut Self) {
        let mut node = Self::CreateCreateMappedArgumentsNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCreateObjectLiteral_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::CreateCreateObjectLiteralNode_usize_i32_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCreateRegExpLiteral_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::CreateCreateRegExpLiteralNode_usize_i32_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCreateRestParameter(this: *mut Self) {
        let mut node = Self::CreateCreateRestParameterNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCreateUnmappedArguments(this: *mut Self) {
        let mut node = Self::CreateCreateUnmappedArgumentsNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputCreateWithContext_Register_usize(this: *mut Self, operands: Register, operands_2: usize) {
        let mut node = Self::CreateCreateWithContextNode_Register_usize(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputDebugger(this: *mut Self) {
        let mut node = Self::CreateDebuggerNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputDec_i32(this: *mut Self, operands: i32) {
        let mut node = Self::CreateDecNode_i32(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputDefineKeyedOwnProperty_Register_be77(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: DefineKeyedOwnPropertyFlags,
        operands_4: i32,
    ) {
        let mut node =
            Self::CreateDefineKeyedOwnPropertyNode_Register_bd56(this, operands, operands_2, operands_3, operands_4);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputDefineKeyedOwnPropertyInLiteral_Register_2f5a(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: DefineKeyedOwnPropertyInLiteralFlags,
        operands_4: i32,
    ) {
        let mut node = Self::CreateDefineKeyedOwnPropertyInLiteralNode_Register_b2d3(
            this, operands, operands_2, operands_3, operands_4,
        );
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputDefineNamedOwnProperty_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) {
        let mut node =
            Self::CreateDefineNamedOwnPropertyNode_Register_usize_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputDefineNamedOwnPropertyInLiteral_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) {
        let mut node =
            Self::CreateDefineNamedOwnPropertyInLiteralNode_Register_usize_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputDeletePropertySloppy_Register(this: *mut Self, operands: Register) {
        let mut node = Self::CreateDeletePropertySloppyNode_Register(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputDeletePropertyStrict_Register(this: *mut Self, operands: Register) {
        let mut node = Self::CreateDeletePropertyStrictNode_Register(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputDiv_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateDivNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputDivSmi_i32_i32(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::CreateDivSmiNode_i32_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputExp_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateExpNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputExpSmi_i32_i32(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::CreateExpSmiNode_i32_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputFindNonDefaultConstructorOrConstruct_Register_Register_RegisterList(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: RegisterList,
    ) {
        let mut node = Self::CreateFindNonDefaultConstructorOrConstructNode_Register_Register_RegisterList(
            this, operands, operands_2, operands_3,
        );
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputForInEnumerate_Register(this: *mut Self, operands: Register) {
        let mut node = Self::CreateForInEnumerateNode_Register(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputForInNext_Register_22a3(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: RegisterList,
        operands_4: i32,
    ) {
        let mut node = Self::CreateForInNextNode_Register_5783(this, operands, operands_2, operands_3, operands_4);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputForInPrepare_RegisterList_i32(this: *mut Self, operands: RegisterList, operands_2: i32) {
        let mut node = Self::CreateForInPrepareNode_RegisterList_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputForInStep_Register(this: *mut Self, operands: Register) {
        let mut node = Self::CreateForInStepNode_Register(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputForOfNext_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) {
        let mut node = Self::CreateForOfNextNode_Register_Register_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputGetEnumeratedKeyedProperty_Register_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) {
        let mut node = Self::CreateGetEnumeratedKeyedPropertyNode_Register_Register_Register_i32(
            this, operands, operands_2, operands_3, operands_4,
        );
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputGetIterator_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::CreateGetIteratorNode_Register_i32_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputGetKeyedProperty_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateGetKeyedPropertyNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputGetNamedProperty_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) {
        let mut node = Self::CreateGetNamedPropertyNode_Register_usize_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputGetNamedPropertyFromSuper_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) {
        let mut node =
            Self::CreateGetNamedPropertyFromSuperNode_Register_usize_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputGetPrivateField_Register_i32_i32_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
        operands_4: Register,
        operands_5: i32,
    ) {
        let mut node = Self::CreateGetPrivateFieldNode_Register_i32_i32_Register_i32(
            this, operands, operands_2, operands_3, operands_4, operands_5,
        );
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputGetSuperConstructor_Register(this: *mut Self, operands: Register) {
        let mut node = Self::CreateGetSuperConstructorNode_Register(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputGetTemplateObject_usize_i32(this: *mut Self, operands: usize, operands_2: i32) {
        let mut node = Self::CreateGetTemplateObjectNode_usize_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputInc_i32(this: *mut Self, operands: i32) {
        let mut node = Self::CreateIncNode_i32(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputIncBlockCounter_i32(this: *mut Self, operands: i32) {
        let mut node = Self::CreateIncBlockCounterNode_i32(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputInvokeIntrinsic_i32_RegisterList_i32(
        this: *mut Self,
        operands: i32,
        operands_2: RegisterList,
        operands_3: i32,
    ) {
        let mut node = Self::CreateInvokeIntrinsicNode_i32_RegisterList_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputJump_i32(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        let mut node = Self::CreateJumpNode_i32(this, operands);
        Self::WriteJump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn OutputJumpIfFalse_i32(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        let mut node = Self::CreateJumpIfFalseNode_i32(this, operands);
        Self::WriteJump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn OutputJumpIfForInDone_i32_Register_Register(
        this: *mut Self,
        label: *mut BytecodeLabel,
        operands: i32,
        operands_3: Register,
        operands_4: Register,
    ) {
        let mut node = Self::CreateJumpIfForInDoneNode_i32_Register_Register(this, operands, operands_3, operands_4);
        Self::WriteJump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn OutputJumpIfJSReceiver_i32(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        let mut node = Self::CreateJumpIfJSReceiverNode_i32(this, operands);
        Self::WriteJump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn OutputJumpIfNotNull_i32(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        let mut node = Self::CreateJumpIfNotNullNode_i32(this, operands);
        Self::WriteJump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn OutputJumpIfNotUndefined_i32(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        let mut node = Self::CreateJumpIfNotUndefinedNode_i32(this, operands);
        Self::WriteJump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn OutputJumpIfNull_i32(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        let mut node = Self::CreateJumpIfNullNode_i32(this, operands);
        Self::WriteJump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn OutputJumpIfToBooleanFalse_i32(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        let mut node = Self::CreateJumpIfToBooleanFalseNode_i32(this, operands);
        Self::WriteJump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn OutputJumpIfToBooleanTrue_i32(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        let mut node = Self::CreateJumpIfToBooleanTrueNode_i32(this, operands);
        Self::WriteJump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn OutputJumpIfTrue_i32(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        let mut node = Self::CreateJumpIfTrueNode_i32(this, operands);
        Self::WriteJump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn OutputJumpIfUndefined_i32(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        let mut node = Self::CreateJumpIfUndefinedNode_i32(this, operands);
        Self::WriteJump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn OutputJumpIfUndefinedOrNull_i32(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        let mut node = Self::CreateJumpIfUndefinedOrNullNode_i32(this, operands);
        Self::WriteJump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaConstant_usize(this: *mut Self, operands: usize) {
        let mut node = Self::CreateLdaConstantNode_usize(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaContextSlot_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::CreateLdaContextSlotNode_Register_i32_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaContextSlotNoCell_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::CreateLdaContextSlotNoCellNode_Register_i32_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaCurrentContextSlot_i32(this: *mut Self, operands: i32) {
        let mut node = Self::CreateLdaCurrentContextSlotNode_i32(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaCurrentContextSlotNoCell_i32(this: *mut Self, operands: i32) {
        let mut node = Self::CreateLdaCurrentContextSlotNoCellNode_i32(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaFalse(this: *mut Self) {
        let mut node = Self::CreateLdaFalseNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaGlobal_usize_i32(this: *mut Self, operands: usize, operands_2: i32) {
        let mut node = Self::CreateLdaGlobalNode_usize_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaGlobalInsideTypeof_usize_i32(this: *mut Self, operands: usize, operands_2: i32) {
        let mut node = Self::CreateLdaGlobalInsideTypeofNode_usize_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaImmutableContextSlot_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::CreateLdaImmutableContextSlotNode_Register_i32_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaImmutableCurrentContextSlot_i32(this: *mut Self, operands: i32) {
        let mut node = Self::CreateLdaImmutableCurrentContextSlotNode_i32(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaLookupContextSlot_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::CreateLdaLookupContextSlotNode_usize_i32_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaLookupContextSlotInsideTypeof_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node =
            Self::CreateLdaLookupContextSlotInsideTypeofNode_usize_i32_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaLookupContextSlotNoCell_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::CreateLdaLookupContextSlotNoCellNode_usize_i32_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaLookupContextSlotNoCellInsideTypeof_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::CreateLdaLookupContextSlotNoCellInsideTypeofNode_usize_i32_i32(
            this, operands, operands_2, operands_3,
        );
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaLookupGlobalSlot_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::CreateLdaLookupGlobalSlotNode_usize_i32_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaLookupGlobalSlotInsideTypeof_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node =
            Self::CreateLdaLookupGlobalSlotInsideTypeofNode_usize_i32_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaLookupSlot_usize(this: *mut Self, operands: usize) {
        let mut node = Self::CreateLdaLookupSlotNode_usize(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaLookupSlotInsideTypeof_usize(this: *mut Self, operands: usize) {
        let mut node = Self::CreateLdaLookupSlotInsideTypeofNode_usize(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaModuleVariable_i32_i32(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::CreateLdaModuleVariableNode_i32_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaNull(this: *mut Self) {
        let mut node = Self::CreateLdaNullNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaSmi_i32(this: *mut Self, operands: i32) {
        let mut node = Self::CreateLdaSmiNode_i32(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaTdzHole(this: *mut Self) {
        let mut node = Self::CreateLdaTdzHoleNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaTheHole(this: *mut Self) {
        let mut node = Self::CreateLdaTheHoleNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaTrue(this: *mut Self) {
        let mut node = Self::CreateLdaTrueNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaUndefined(this: *mut Self) {
        let mut node = Self::CreateLdaUndefinedNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdaZero(this: *mut Self) {
        let mut node = Self::CreateLdaZeroNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLdar_Register(this: *mut Self, operands: Register) {
        let mut node = Self::CreateLdarNode_Register(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputLogicalNot(this: *mut Self) {
        let mut node = Self::CreateLogicalNotNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputMod_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateModNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputModSmi_i32_i32(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::CreateModSmiNode_i32_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputMov_Register_Register(this: *mut Self, operands: Register, operands_2: Register) {
        let mut node = Self::CreateMovNode_Register_Register(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputMul_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateMulNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputMulSmi_i32_i32(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::CreateMulSmiNode_i32_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputNegate_i32(this: *mut Self, operands: i32) {
        let mut node = Self::CreateNegateNode_i32(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputPopContext_Register(this: *mut Self, operands: Register) {
        let mut node = Self::CreatePopContextNode_Register(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputPushContext_Register(this: *mut Self, operands: Register) {
        let mut node = Self::CreatePushContextNode_Register(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputReThrow(this: *mut Self) {
        let mut node = Self::CreateReThrowNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputResumeGenerator_Register_RegisterList_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
    ) {
        let mut node =
            Self::CreateResumeGeneratorNode_Register_RegisterList_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputReturn(this: *mut Self) {
        let mut node = Self::CreateReturnNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputSetKeyedProperty_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) {
        let mut node = Self::CreateSetKeyedPropertyNode_Register_Register_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputSetNamedProperty_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) {
        let mut node = Self::CreateSetNamedPropertyNode_Register_usize_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputSetPendingMessage(this: *mut Self) {
        let mut node = Self::CreateSetPendingMessageNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputSetPrivateField_Register_i32_i32_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
        operands_4: Register,
        operands_5: i32,
    ) {
        let mut node = Self::CreateSetPrivateFieldNode_Register_i32_i32_Register_i32(
            this, operands, operands_2, operands_3, operands_4, operands_5,
        );
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputSetPrototypeProperties_usize_usize(this: *mut Self, operands: usize, operands_2: usize) {
        let mut node = Self::CreateSetPrototypePropertiesNode_usize_usize(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputShiftLeft_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateShiftLeftNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputShiftLeftSmi_i32_i32(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::CreateShiftLeftSmiNode_i32_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputShiftRight_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateShiftRightNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputShiftRightLogical_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateShiftRightLogicalNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputShiftRightLogicalSmi_i32_i32(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::CreateShiftRightLogicalSmiNode_i32_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputShiftRightSmi_i32_i32(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::CreateShiftRightSmiNode_i32_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputStaContextSlot_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::CreateStaContextSlotNode_Register_i32_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputStaContextSlotNoCell_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::CreateStaContextSlotNoCellNode_Register_i32_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputStaCurrentContextSlot_i32(this: *mut Self, operands: i32) {
        let mut node = Self::CreateStaCurrentContextSlotNode_i32(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputStaCurrentContextSlotNoCell_i32(this: *mut Self, operands: i32) {
        let mut node = Self::CreateStaCurrentContextSlotNoCellNode_i32(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputStaGlobal_usize_i32(this: *mut Self, operands: usize, operands_2: i32) {
        let mut node = Self::CreateStaGlobalNode_usize_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputStaInArrayLiteral_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) {
        let mut node = Self::CreateStaInArrayLiteralNode_Register_Register_i32(this, operands, operands_2, operands_3);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputStaLookupSlot_usize_u8(this: *mut Self, operands: usize, operands_2: u8) {
        let mut node = Self::CreateStaLookupSlotNode_usize_u8(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputStaModuleVariable_i32_i32(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::CreateStaModuleVariableNode_i32_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputSub_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateSubNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputSubSmi_i32_i32(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::CreateSubSmiNode_i32_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputSuspendGenerator_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = Self::CreateSuspendGeneratorNode_Register_RegisterList_i32_i32(
            this, operands, operands_2, operands_3, operands_4,
        );
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputTestEqual_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateTestEqualNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputTestEqualStrict_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateTestEqualStrictNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputTestGreaterThan_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateTestGreaterThanNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputTestGreaterThanOrEqual_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateTestGreaterThanOrEqualNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputTestIn_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateTestInNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputTestInstanceOf_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateTestInstanceOfNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputTestLessThan_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateTestLessThanNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputTestLessThanOrEqual_Register_i32(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::CreateTestLessThanOrEqualNode_Register_i32(this, operands, operands_2);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputTestNull(this: *mut Self) {
        let mut node = Self::CreateTestNullNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputTestReferenceEqual_Register(this: *mut Self, operands: Register) {
        let mut node = Self::CreateTestReferenceEqualNode_Register(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputTestTypeOf_u8(this: *mut Self, operands: u8) {
        let mut node = Self::CreateTestTypeOfNode_u8(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputTestUndefined(this: *mut Self) {
        let mut node = Self::CreateTestUndefinedNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputTestUndetectable(this: *mut Self) {
        let mut node = Self::CreateTestUndetectableNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputThrow(this: *mut Self) {
        let mut node = Self::CreateThrowNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputThrowIfNotSuperConstructor_Register(this: *mut Self, operands: Register) {
        let mut node = Self::CreateThrowIfNotSuperConstructorNode_Register(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputThrowReferenceErrorIfTdzHole_usize(this: *mut Self, operands: usize) {
        let mut node = Self::CreateThrowReferenceErrorIfTdzHoleNode_usize(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputThrowSuperAlreadyCalledIfNotTdzHole(this: *mut Self) {
        let mut node = Self::CreateThrowSuperAlreadyCalledIfNotTdzHoleNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputThrowSuperNotCalledIfTdzHole(this: *mut Self) {
        let mut node = Self::CreateThrowSuperNotCalledIfTdzHoleNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputToBoolean(this: *mut Self) {
        let mut node = Self::CreateToBooleanNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputToBooleanLogicalNot(this: *mut Self) {
        let mut node = Self::CreateToBooleanLogicalNotNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputToName(this: *mut Self) {
        let mut node = Self::CreateToNameNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputToNumber_i32(this: *mut Self, operands: i32) {
        let mut node = Self::CreateToNumberNode_i32(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputToNumeric_i32(this: *mut Self, operands: i32) {
        let mut node = Self::CreateToNumericNode_i32(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputToObject_Register(this: *mut Self, operands: Register) {
        let mut node = Self::CreateToObjectNode_Register(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputToString(this: *mut Self) {
        let mut node = Self::CreateToStringNode(this);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputTypeOf_i32(this: *mut Self, operands: i32) {
        let mut node = Self::CreateTypeOfNode_i32(this, operands);
        Self::Write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn OutputJumpLoop(
        this: *mut Self,
        loop_header: *mut BytecodeLoopHeader,
        loop_depth: i32,
        feedback_slot: i32,
    ) {
        let mut node = Self::CreateJumpLoopNode_i32_i32_i32(this, 0, loop_depth, feedback_slot);
        Self::WriteJumpLoop(this, &raw mut node, loop_header);
    }

    #[inline(always)]
    pub unsafe fn OutputSwitchOnSmiNoFeedback(this: *mut Self, jump_table: *mut BytecodeJumpTable) {
        let mut node = Self::CreateSwitchOnSmiNoFeedbackNode_usize_i32_i32(
            this,
            BytecodeJumpTable::constant_pool_index(jump_table),
            BytecodeJumpTable::size(jump_table),
            BytecodeJumpTable::case_value_base(jump_table),
        );
        Self::WriteSwitch(this, &raw mut node, jump_table);
    }

    pub unsafe fn BinaryOperation(this: *mut Self, op: Token_Value, reg: Register, feedback_slot: i32) -> *mut Self {
        match op {
            Token::kAdd => {
                Self::OutputAdd_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kSub => {
                Self::OutputSub_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kMul => {
                Self::OutputMul_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kDiv => {
                Self::OutputDiv_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kMod => {
                Self::OutputMod_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kExp => {
                Self::OutputExp_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kBitOr => {
                Self::OutputBitwiseOr_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kBitXor => {
                Self::OutputBitwiseXor_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kBitAnd => {
                Self::OutputBitwiseAnd_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kShl => {
                Self::OutputShiftLeft_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kSar => {
                Self::OutputShiftRight_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kShr => {
                Self::OutputShiftRightLogical_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        this
    }

    pub unsafe fn Add_StringConstant_Internalize(
        this: *mut Self,
        op: Token_Value,
        reg: Register,
        feedback_slot: i32,
        as_variant: AddStringConstantAndInternalizeVariant,
    ) -> *mut Self {
        Self::OutputAdd_StringConstant_Internalize_Register_i32_u8(this, reg, feedback_slot, as_variant);
        this
    }

    pub unsafe fn BinaryOperationSmiLiteral(
        this: *mut Self,
        op: Token_Value,
        literal: Tagged_Smi,
        feedback_slot: i32,
    ) -> *mut Self {
        match op {
            Token::kAdd => {
                Self::OutputAddSmi_i32_i32(this, literal.value(), kUninitializedEmbeddedFeedback);
            }
            Token::kSub => {
                Self::OutputSubSmi_i32_i32(this, literal.value(), kUninitializedEmbeddedFeedback);
            }
            Token::kMul => {
                Self::OutputMulSmi_i32_i32(this, literal.value(), kUninitializedEmbeddedFeedback);
            }
            Token::kDiv => {
                Self::OutputDivSmi_i32_i32(this, literal.value(), kUninitializedEmbeddedFeedback);
            }
            Token::kMod => {
                Self::OutputModSmi_i32_i32(this, literal.value(), kUninitializedEmbeddedFeedback);
            }
            Token::kExp => {
                Self::OutputExpSmi_i32_i32(this, literal.value(), kUninitializedEmbeddedFeedback);
            }
            Token::kBitOr => {
                Self::OutputBitwiseOrSmi_i32_i32(this, literal.value(), kUninitializedEmbeddedFeedback);
            }
            Token::kBitXor => {
                Self::OutputBitwiseXorSmi_i32_i32(this, literal.value(), kUninitializedEmbeddedFeedback);
            }
            Token::kBitAnd => {
                Self::OutputBitwiseAndSmi_i32_i32(this, literal.value(), kUninitializedEmbeddedFeedback);
            }
            Token::kShl => {
                Self::OutputShiftLeftSmi_i32_i32(this, literal.value(), kUninitializedEmbeddedFeedback);
            }
            Token::kSar => {
                Self::OutputShiftRightSmi_i32_i32(this, literal.value(), kUninitializedEmbeddedFeedback);
            }
            Token::kShr => {
                Self::OutputShiftRightLogicalSmi_i32_i32(this, literal.value(), kUninitializedEmbeddedFeedback);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        this
    }

    pub unsafe fn UnaryOperation(this: *mut Self, op: Token_Value, feedback_slot: i32) -> *mut Self {
        match op {
            Token::kInc => {
                Self::OutputInc_i32(this, kUninitializedEmbeddedFeedback);
            }
            Token::kDec => {
                Self::OutputDec_i32(this, kUninitializedEmbeddedFeedback);
            }
            Token::kAdd => {
                Self::OutputToNumber_i32(this, feedback_slot);
            }
            Token::kSub => {
                Self::OutputNegate_i32(this, kUninitializedEmbeddedFeedback);
            }
            Token::kBitNot => {
                Self::OutputBitwiseNot_i32(this, kUninitializedEmbeddedFeedback);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        this
    }

    pub unsafe fn LogicalNot(this: *mut Self, mode: BytecodeArrayBuilder_ToBooleanMode) -> *mut Self {
        if mode == bytecode_array_builder_to_boolean_mode::kAlreadyBoolean {
            Self::OutputLogicalNot(this);
        } else {
            Self::OutputToBooleanLogicalNot(this);
        }
        this
    }

    pub unsafe fn TypeOf(this: *mut Self, feedback_slot: i32) -> *mut Self {
        Self::OutputTypeOf_i32(this, feedback_slot);
        this
    }

    pub unsafe fn GetSuperConstructor(this: *mut Self, out: Register) -> *mut Self {
        Self::OutputGetSuperConstructor_Register(this, out);
        this
    }

    pub unsafe fn FindNonDefaultConstructorOrConstruct(
        this: *mut Self,
        this_function: Register,
        new_target: Register,
        output: RegisterList,
    ) -> *mut Self {
        Self::OutputFindNonDefaultConstructorOrConstruct_Register_Register_RegisterList(
            this,
            this_function,
            new_target,
            output,
        );
        this
    }

    pub unsafe fn CompareOperation(this: *mut Self, op: Token_Value, reg: Register, feedback_slot: i32) -> *mut Self {
        match op {
            Token::kEq => {
                Self::OutputTestEqual_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kEqStrict => {
                Self::OutputTestEqualStrict_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kLessThan => {
                Self::OutputTestLessThan_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kGreaterThan => {
                Self::OutputTestGreaterThan_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kLessThanEq => {
                Self::OutputTestLessThanOrEqual_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kGreaterThanEq => {
                Self::OutputTestGreaterThanOrEqual_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kInstanceOf => {
                Self::OutputTestInstanceOf_Register_i32(this, reg, feedback_slot);
            }
            Token::kIn => {
                Self::OutputTestIn_Register_i32(this, reg, feedback_slot);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        this
    }

    pub unsafe fn CompareReference(this: *mut Self, reg: Register) -> *mut Self {
        Self::OutputTestReferenceEqual_Register(this, reg);
        this
    }

    pub unsafe fn CompareUndetectable(this: *mut Self) -> *mut Self {
        Self::OutputTestUndetectable(this);
        this
    }

    pub unsafe fn CompareUndefined(this: *mut Self) -> *mut Self {
        Self::OutputTestUndefined(this);
        this
    }

    pub unsafe fn CompareNull(this: *mut Self) -> *mut Self {
        Self::OutputTestNull(this);
        this
    }

    pub unsafe fn CompareNil(this: *mut Self, op: Token_Value, nil: BytecodeArrayBuilder_NilValue) -> *mut Self {
        if op == Token::kEq {
            Self::CompareUndetectable(this)
        } else if nil as i32 == Self::kUndefinedValue as i32 {
            Self::CompareUndefined(this)
        } else {
            Self::CompareNull(this)
        }
    }

    pub unsafe fn CompareTypeOf(this: *mut Self, literal_flag: TestTypeOfFlags_LiteralFlag) -> *mut Self {
        Self::OutputTestTypeOf_u8(this, TestTypeOfFlags::Encode(literal_flag));
        this
    }

    pub unsafe fn LoadConstantPoolEntry(this: *mut Self, entry: usize) -> *mut Self {
        Self::OutputLdaConstant_usize(this, entry);
        this
    }

    pub unsafe fn LoadLiteral_Tagged_Smi(this: *mut Self, smi: Tagged_Smi) -> *mut Self {
        let raw_smi: i32 = smi.value();
        if raw_smi == 0 {
            Self::OutputLdaZero(this);
        } else {
            Self::OutputLdaSmi_i32(this, raw_smi);
        }
        this
    }

    pub unsafe fn LoadLiteral(this: *mut Self, value: f64) -> *mut Self {
        // If we can encode the value as a Smi, we should.
        let mut smi: i32 = 0;
        if DoubleToSmiInteger(value, &raw mut smi) {
            Self::LoadLiteral_Tagged_Smi(this, Smi::FromInt(smi));
        } else {
            let entry = Self::GetConstantPoolEntry(this, value);
            Self::OutputLdaConstant_usize(this, entry);
        }
        this
    }

    pub unsafe fn LoadLiteral_AstRawString_ptr(this: *mut Self, raw_string: *const AstRawString) -> *mut Self {
        let entry = Self::GetConstantPoolEntry_AstRawString_ptr(this, raw_string);
        Self::OutputLdaConstant_usize(this, entry);
        this
    }

    pub unsafe fn LoadLiteral_AstConsString_ptr(this: *mut Self, cons_string: *const AstConsString) -> *mut Self {
        let entry = Self::GetConstantPoolEntry_AstConsString_ptr(this, cons_string);
        Self::OutputLdaConstant_usize(this, entry);
        this
    }

    pub unsafe fn LoadLiteral_Scope_ptr(this: *mut Self, scope: *const Scope) -> *mut Self {
        let entry = Self::GetConstantPoolEntry_Scope_ptr(this, scope);
        Self::OutputLdaConstant_usize(this, entry);
        this
    }

    pub unsafe fn LoadLiteral_AstBigInt(this: *mut Self, bigint: AstBigInt) -> *mut Self {
        let entry = Self::GetConstantPoolEntry_AstBigInt(this, bigint);
        Self::OutputLdaConstant_usize(this, entry);
        this
    }

    pub unsafe fn LoadUndefined(this: *mut Self) -> *mut Self {
        Self::OutputLdaUndefined(this);
        this
    }

    pub unsafe fn LoadNull(this: *mut Self) -> *mut Self {
        Self::OutputLdaNull(this);
        this
    }

    pub unsafe fn LoadTheHole(this: *mut Self) -> *mut Self {
        Self::OutputLdaTheHole(this);
        this
    }

    pub unsafe fn LoadTdzHole(this: *mut Self) -> *mut Self {
        Self::OutputLdaTdzHole(this);
        this
    }

    pub unsafe fn LoadTrue(this: *mut Self) -> *mut Self {
        Self::OutputLdaTrue(this);
        this
    }

    pub unsafe fn LoadFalse(this: *mut Self) -> *mut Self {
        Self::OutputLdaFalse(this);
        this
    }

    pub unsafe fn LoadBoolean(this: *mut Self, value: bool) -> *mut Self {
        if value { Self::LoadTrue(this) } else { Self::LoadFalse(this) }
    }

    pub unsafe fn LoadAccumulatorWithRegister(this: *mut Self, reg: Register) -> *mut Self {
        if !(*this).register_optimizer_.is_null() {
            // Defer source info so that if we elide the bytecode transfer, we attach
            // the source info to a subsequent bytecode if it exists.
            Self::SetDeferredSourceInfo(this, Self::CurrentSourcePosition(this, bytecode::kLdar));
            BytecodeRegisterOptimizer::DoLdar((*this).register_optimizer_, reg);
        } else {
            Self::OutputLdar_Register(this, reg);
        }
        this
    }

    pub unsafe fn StoreAccumulatorInRegister(this: *mut Self, reg: Register) -> *mut Self {
        if !(*this).register_optimizer_.is_null() {
            // Defer source info so that if we elide the bytecode transfer, we attach
            // the source info to a subsequent bytecode if it exists.
            Self::SetDeferredSourceInfo(this, Self::CurrentSourcePosition(this, bytecode::kStar));
            BytecodeRegisterOptimizer::DoStar((*this).register_optimizer_, reg);
        } else {
            Self::OutputStarRaw(this, reg);
        }
        this
    }

    pub unsafe fn MoveRegister(this: *mut Self, from: Register, to: Register) -> *mut Self {
        if !(*this).register_optimizer_.is_null() {
            // Defer source info so that if we elide the bytecode transfer, we attach
            // the source info to a subsequent bytecode if it exists.
            Self::SetDeferredSourceInfo(this, Self::CurrentSourcePosition(this, bytecode::kMov));
            BytecodeRegisterOptimizer::DoMov((*this).register_optimizer_, from, to);
        } else {
            Self::OutputMov_Register_Register(this, from, to);
        }
        this
    }

    pub unsafe fn SetPrototypeProperties(this: *mut Self, index_obj: usize, slot: usize) -> *mut Self {
        Self::OutputSetPrototypeProperties_usize_usize(this, index_obj, slot);
        this
    }

    pub unsafe fn LoadGlobal(
        this: *mut Self,
        name: *const AstRawString,
        feedback_slot: i32,
        typeof_mode: TypeofMode,
    ) -> *mut Self {
        let name_index = Self::GetConstantPoolEntry_AstRawString_ptr(this, name);
        match typeof_mode {
            typeof_mode::kInside => {
                Self::OutputLdaGlobalInsideTypeof_usize_i32(this, name_index, feedback_slot);
            }
            typeof_mode::kNotInside => {
                Self::OutputLdaGlobal_usize_i32(this, name_index, feedback_slot);
            }
            _ => {}
        }
        this
    }

    pub unsafe fn StoreGlobal(this: *mut Self, name: *const AstRawString, feedback_slot: i32) -> *mut Self {
        let name_index = Self::GetConstantPoolEntry_AstRawString_ptr(this, name);
        Self::OutputStaGlobal_usize_i32(this, name_index, feedback_slot);
        this
    }

    pub unsafe fn LoadContextSlot(
        this: *mut Self,
        context: Register,
        variable: *mut Variable,
        depth: i32,
    ) -> *mut Self {
        let slot_index = Variable::index(variable);
        if Variable::maybe_assigned(variable) == kNotAssigned {
            if context.is_current_context() && depth == 0 {
                Self::OutputLdaImmutableCurrentContextSlot_i32(this, slot_index);
            } else {
                Self::OutputLdaImmutableContextSlot_Register_i32_i32(this, context, slot_index, depth);
            }
        } else if Scope::has_context_cells(Variable::scope(variable)) {
            if context.is_current_context() && depth == 0 {
                Self::OutputLdaCurrentContextSlot_i32(this, slot_index);
            } else {
                Self::OutputLdaContextSlot_Register_i32_i32(this, context, slot_index, depth);
            }
        } else if context.is_current_context() && depth == 0 {
            Self::OutputLdaCurrentContextSlotNoCell_i32(this, slot_index);
        } else {
            Self::OutputLdaContextSlotNoCell_Register_i32_i32(this, context, slot_index, depth);
        }
        this
    }

    pub unsafe fn StoreContextSlot(
        this: *mut Self,
        context: Register,
        variable: *mut Variable,
        depth: i32,
    ) -> *mut Self {
        let slot_index = Variable::index(variable);
        if Variable::maybe_assigned(variable) != kNotAssigned && Scope::has_context_cells(Variable::scope(variable)) {
            if context.is_current_context() && depth == 0 {
                Self::OutputStaCurrentContextSlot_i32(this, slot_index);
            } else {
                Self::OutputStaContextSlot_Register_i32_i32(this, context, slot_index, depth);
            }
        } else if context.is_current_context() && depth == 0 {
            Self::OutputStaCurrentContextSlotNoCell_i32(this, slot_index);
        } else {
            Self::OutputStaContextSlotNoCell_Register_i32_i32(this, context, slot_index, depth);
        }
        this
    }

    pub unsafe fn LoadLookupSlot(this: *mut Self, name: *const AstRawString, typeof_mode: TypeofMode) -> *mut Self {
        let name_index = Self::GetConstantPoolEntry_AstRawString_ptr(this, name);
        match typeof_mode {
            typeof_mode::kInside => {
                Self::OutputLdaLookupSlotInsideTypeof_usize(this, name_index);
            }
            typeof_mode::kNotInside => {
                Self::OutputLdaLookupSlot_usize(this, name_index);
            }
            _ => {}
        }
        this
    }

    pub unsafe fn LoadLookupContextSlot(
        this: *mut Self,
        name: *const AstRawString,
        typeof_mode: TypeofMode,
        context_mode: ContextMode,
        slot_index: i32,
        depth: i32,
    ) -> *mut Self {
        let name_index = Self::GetConstantPoolEntry_AstRawString_ptr(this, name);
        match typeof_mode {
            typeof_mode::kInside => {
                if context_mode == context_mode::kHasContextCells {
                    Self::OutputLdaLookupContextSlotInsideTypeof_usize_i32_i32(this, name_index, slot_index, depth);
                } else {
                    Self::OutputLdaLookupContextSlotNoCellInsideTypeof_usize_i32_i32(
                        this, name_index, slot_index, depth,
                    );
                }
            }
            typeof_mode::kNotInside => {
                if context_mode == context_mode::kHasContextCells {
                    Self::OutputLdaLookupContextSlot_usize_i32_i32(this, name_index, slot_index, depth);
                } else {
                    Self::OutputLdaLookupContextSlotNoCell_usize_i32_i32(this, name_index, slot_index, depth);
                }
            }
            _ => {}
        }
        this
    }

    pub unsafe fn LoadLookupGlobalSlot(
        this: *mut Self,
        name: *const AstRawString,
        typeof_mode: TypeofMode,
        feedback_slot: i32,
        depth: i32,
    ) -> *mut Self {
        let name_index = Self::GetConstantPoolEntry_AstRawString_ptr(this, name);
        match typeof_mode {
            typeof_mode::kInside => {
                Self::OutputLdaLookupGlobalSlotInsideTypeof_usize_i32_i32(this, name_index, feedback_slot, depth);
            }
            typeof_mode::kNotInside => {
                Self::OutputLdaLookupGlobalSlot_usize_i32_i32(this, name_index, feedback_slot, depth);
            }
            _ => {}
        }
        this
    }

    pub unsafe fn StoreLookupSlot(
        this: *mut Self,
        name: *const AstRawString,
        language_mode: LanguageMode,
        lookup_hoisting_mode: LookupHoistingMode,
    ) -> *mut Self {
        let name_index = Self::GetConstantPoolEntry_AstRawString_ptr(this, name);
        let flags = StoreLookupSlotFlags::Encode(language_mode, lookup_hoisting_mode);
        Self::OutputStaLookupSlot_usize_u8(this, name_index, flags);
        this
    }

    pub unsafe fn LoadNamedProperty(
        this: *mut Self,
        object: Register,
        name: *const AstRawString,
        feedback_slot: i32,
    ) -> *mut Self {
        let name_index = Self::GetConstantPoolEntry_AstRawString_ptr(this, name);
        Self::OutputGetNamedProperty_Register_usize_i32(this, object, name_index, feedback_slot);
        this
    }

    pub unsafe fn LoadNamedPropertyFromSuper(
        this: *mut Self,
        object: Register,
        name: *const AstRawString,
        feedback_slot: i32,
    ) -> *mut Self {
        let name_index = Self::GetConstantPoolEntry_AstRawString_ptr(this, name);
        Self::OutputGetNamedPropertyFromSuper_Register_usize_i32(this, object, name_index, feedback_slot);
        this
    }

    pub unsafe fn LoadKeyedProperty(this: *mut Self, object: Register, feedback_slot: i32) -> *mut Self {
        Self::OutputGetKeyedProperty_Register_i32(this, object, feedback_slot);
        this
    }

    pub unsafe fn LoadEnumeratedKeyedProperty(
        this: *mut Self,
        object: Register,
        enum_index: Register,
        cache_type: Register,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::OutputGetEnumeratedKeyedProperty_Register_Register_Register_i32(
            this,
            object,
            enum_index,
            cache_type,
            feedback_slot,
        );
        this
    }

    pub unsafe fn GetPrivateField(
        this: *mut Self,
        context: Register,
        slot_index: i32,
        depth: i32,
        object: Register,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::OutputGetPrivateField_Register_i32_i32_Register_i32(
            this,
            context,
            slot_index,
            depth,
            object,
            feedback_slot,
        );
        this
    }

    pub unsafe fn SetPrivateField(
        this: *mut Self,
        context: Register,
        slot_index: i32,
        depth: i32,
        object: Register,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::OutputSetPrivateField_Register_i32_i32_Register_i32(
            this,
            context,
            slot_index,
            depth,
            object,
            feedback_slot,
        );
        this
    }

    pub unsafe fn LoadIteratorProperty(this: *mut Self, object: Register, feedback_slot: i32) -> *mut Self {
        let name_index = Self::IteratorSymbolConstantPoolEntry(this);
        Self::OutputGetNamedProperty_Register_usize_i32(this, object, name_index, feedback_slot);
        this
    }

    pub unsafe fn GetIterator(
        this: *mut Self,
        object: Register,
        load_feedback_slot: i32,
        call_feedback_slot: i32,
    ) -> *mut Self {
        Self::OutputGetIterator_Register_i32_i32(this, object, load_feedback_slot, call_feedback_slot);
        this
    }

    pub unsafe fn ArrayDestructure(this: *mut Self, outputs: RegisterList, count: i32) -> *mut Self {
        Self::OutputArrayDestructure_RegisterList_i32(this, outputs, count);
        this
    }

    pub unsafe fn ForOfNext(this: *mut Self, object: Register, next: Register, call_slot: i32) -> *mut Self {
        Self::OutputForOfNext_Register_Register_i32(this, object, next, call_slot);
        this
    }

    pub unsafe fn LoadAsyncIteratorProperty(this: *mut Self, object: Register, feedback_slot: i32) -> *mut Self {
        let name_index = Self::AsyncIteratorSymbolConstantPoolEntry(this);
        Self::OutputGetNamedProperty_Register_usize_i32(this, object, name_index, feedback_slot);
        this
    }

    pub unsafe fn DefineKeyedOwnPropertyInLiteral(
        this: *mut Self,
        object: Register,
        name: Register,
        flags: DefineKeyedOwnPropertyInLiteralFlags,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::OutputDefineKeyedOwnPropertyInLiteral_Register_2f5a(this, object, name, flags, feedback_slot);
        this
    }

    pub unsafe fn SetNamedProperty(
        this: *mut Self,
        object: Register,
        name_index: usize,
        feedback_slot: i32,
        language_mode: LanguageMode,
    ) -> *mut Self {
        Self::OutputSetNamedProperty_Register_usize_i32(this, object, name_index, feedback_slot);
        this
    }

    pub unsafe fn SetNamedProperty_AstRawString_ptr(
        this: *mut Self,
        object: Register,
        name: *const AstRawString,
        feedback_slot: i32,
        language_mode: LanguageMode,
    ) -> *mut Self {
        let name_index = Self::GetConstantPoolEntry_AstRawString_ptr(this, name);
        Self::SetNamedProperty(this, object, name_index, feedback_slot, language_mode)
    }

    pub unsafe fn DefineNamedOwnProperty(
        this: *mut Self,
        object: Register,
        name: *const AstRawString,
        feedback_slot: i32,
    ) -> *mut Self {
        let name_index = Self::GetConstantPoolEntry_AstRawString_ptr(this, name);
        Self::OutputDefineNamedOwnProperty_Register_usize_i32(this, object, name_index, feedback_slot);
        this
    }

    pub unsafe fn DefineNamedOwnPropertyInLiteral(
        this: *mut Self,
        object: Register,
        name: *const AstRawString,
        feedback_slot: i32,
    ) -> *mut Self {
        let name_index = Self::GetConstantPoolEntry_AstRawString_ptr(this, name);
        Self::OutputDefineNamedOwnPropertyInLiteral_Register_usize_i32(this, object, name_index, feedback_slot);
        this
    }

    pub unsafe fn SetKeyedProperty(
        this: *mut Self,
        object: Register,
        key: Register,
        feedback_slot: i32,
        language_mode: LanguageMode,
    ) -> *mut Self {
        Self::OutputSetKeyedProperty_Register_Register_i32(this, object, key, feedback_slot);
        this
    }

    pub unsafe fn DefineKeyedOwnProperty(
        this: *mut Self,
        object: Register,
        key: Register,
        flags: DefineKeyedOwnPropertyFlags,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::OutputDefineKeyedOwnProperty_Register_be77(this, object, key, flags, feedback_slot);
        this
    }

    pub unsafe fn StoreInArrayLiteral(
        this: *mut Self,
        array: Register,
        index: Register,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::OutputStaInArrayLiteral_Register_Register_i32(this, array, index, feedback_slot);
        this
    }

    pub unsafe fn StoreClassFieldsInitializer(this: *mut Self, constructor: Register, feedback_slot: i32) -> *mut Self {
        let name_index = Self::ClassFieldsSymbolConstantPoolEntry(this);
        Self::SetNamedProperty(this, constructor, name_index, feedback_slot, language_mode::kStrict)
    }

    pub unsafe fn LoadClassFieldsInitializer(this: *mut Self, constructor: Register, feedback_slot: i32) -> *mut Self {
        let name_index = Self::ClassFieldsSymbolConstantPoolEntry(this);
        Self::OutputGetNamedProperty_Register_usize_i32(this, constructor, name_index, feedback_slot);
        this
    }

    pub unsafe fn CreateClosure(
        this: *mut Self,
        shared_function_info_entry: usize,
        slot: i32,
        flags: i32,
    ) -> *mut Self {
        Self::OutputCreateClosure_usize_i32_i32(this, shared_function_info_entry, slot, flags);
        this
    }

    pub unsafe fn CreateBlockContext(this: *mut Self, scope: *const Scope) -> *mut Self {
        let entry = Self::GetConstantPoolEntry_Scope_ptr(this, scope);
        Self::OutputCreateBlockContext_usize(this, entry);
        this
    }

    pub unsafe fn CreateCatchContext(this: *mut Self, exception: Register, scope: *const Scope) -> *mut Self {
        let scope_index = Self::GetConstantPoolEntry_Scope_ptr(this, scope);
        Self::OutputCreateCatchContext_Register_usize(this, exception, scope_index);
        this
    }

    pub unsafe fn CreateFunctionContext(this: *mut Self, scope: *const Scope, slots: i32) -> *mut Self {
        let scope_index = Self::GetConstantPoolEntry_Scope_ptr(this, scope);
        if Scope::has_context_cells(scope) {
            Self::OutputCreateFunctionContextWithCells_usize_i32(this, scope_index, slots);
        } else {
            Self::OutputCreateFunctionContext_usize_i32(this, scope_index, slots);
        }
        this
    }

    pub unsafe fn CreateEvalContext(this: *mut Self, scope: *const Scope, slots: i32) -> *mut Self {
        let scope_index = Self::GetConstantPoolEntry_Scope_ptr(this, scope);
        Self::OutputCreateEvalContext_usize_i32(this, scope_index, slots);
        this
    }

    pub unsafe fn CreateWithContext(this: *mut Self, object: Register, scope: *const Scope) -> *mut Self {
        let scope_index = Self::GetConstantPoolEntry_Scope_ptr(this, scope);
        Self::OutputCreateWithContext_Register_usize(this, object, scope_index);
        this
    }

    pub unsafe fn CreateArguments(this: *mut Self, type_: CreateArgumentsType) -> *mut Self {
        match type_ {
            create_arguments_type::kMappedArguments => {
                Self::OutputCreateMappedArguments(this);
            }
            create_arguments_type::kUnmappedArguments => {
                Self::OutputCreateUnmappedArguments(this);
            }
            create_arguments_type::kRestParameter => {
                Self::OutputCreateRestParameter(this);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        this
    }

    pub unsafe fn CreateRegExpLiteral(
        this: *mut Self,
        pattern: *const AstRawString,
        literal_index: i32,
        flags: i32,
    ) -> *mut Self {
        let pattern_entry = Self::GetConstantPoolEntry_AstRawString_ptr(this, pattern);
        Self::OutputCreateRegExpLiteral_usize_i32_i32(this, pattern_entry, literal_index, flags);
        this
    }

    pub unsafe fn CreateEmptyArrayLiteral(this: *mut Self, literal_index: i32) -> *mut Self {
        Self::OutputCreateEmptyArrayLiteral_i32(this, literal_index);
        this
    }

    pub unsafe fn CreateArrayLiteral(
        this: *mut Self,
        constant_elements_entry: usize,
        literal_index: i32,
        flags: i32,
    ) -> *mut Self {
        Self::OutputCreateArrayLiteral_usize_i32_i32(this, constant_elements_entry, literal_index, flags);
        this
    }

    pub unsafe fn CreateArrayFromIterable(this: *mut Self) -> *mut Self {
        Self::OutputCreateArrayFromIterable(this);
        this
    }

    pub unsafe fn CreateObjectLiteral(
        this: *mut Self,
        constant_properties_entry: usize,
        literal_index: i32,
        flags: i32,
    ) -> *mut Self {
        Self::OutputCreateObjectLiteral_usize_i32_i32(this, constant_properties_entry, literal_index, flags);
        this
    }

    pub unsafe fn CreateEmptyObjectLiteral(this: *mut Self) -> *mut Self {
        Self::OutputCreateEmptyObjectLiteral(this);
        this
    }

    pub unsafe fn CloneObject(this: *mut Self, source: Register, flags: i32, feedback_slot: i32) -> *mut Self {
        Self::OutputCloneObject_Register_i32_i32(this, source, flags, feedback_slot);
        this
    }

    pub unsafe fn GetTemplateObject(
        this: *mut Self,
        template_object_description_entry: usize,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::OutputGetTemplateObject_usize_i32(this, template_object_description_entry, feedback_slot);
        this
    }

    pub unsafe fn PushContext(this: *mut Self, context: Register) -> *mut Self {
        Self::OutputPushContext_Register(this, context);
        this
    }

    pub unsafe fn PopContext(this: *mut Self, context: Register) -> *mut Self {
        Self::OutputPopContext_Register(this, context);
        this
    }

    pub unsafe fn ToObject(this: *mut Self, out: Register) -> *mut Self {
        Self::OutputToObject_Register(this, out);
        this
    }

    pub unsafe fn ToName(this: *mut Self) -> *mut Self {
        Self::OutputToName(this);
        this
    }

    pub unsafe fn ToString(this: *mut Self) -> *mut Self {
        Self::OutputToString(this);
        this
    }

    pub unsafe fn ToBoolean(this: *mut Self, mode: BytecodeArrayBuilder_ToBooleanMode) -> *mut Self {
        if mode != bytecode_array_builder_to_boolean_mode::kAlreadyBoolean {
            Self::OutputToBoolean(this);
        }
        this
    }

    pub unsafe fn ToNumber(this: *mut Self, feedback_slot: i32) -> *mut Self {
        Self::OutputToNumber_i32(this, feedback_slot);
        this
    }

    pub unsafe fn ToNumeric(this: *mut Self, feedback_slot: i32) -> *mut Self {
        Self::OutputToNumeric_i32(this, feedback_slot);
        this
    }

    pub unsafe fn Bind(this: *mut Self, label: *mut BytecodeLabel) -> *mut Self {
        // Don't generate code for a label which hasn't had a corresponding forward
        // jump generated already. For backwards jumps, use BindLoopHeader.
        if !(*label).has_referrer_jump() {
            return this;
        }
        // Flush the register optimizer when binding a label to ensure all
        // expected registers are valid when jumping to this label.
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::Flush((*this).register_optimizer_);
            BytecodeRegisterOptimizer::ResetTypeHintForAccumulator((*this).register_optimizer_);
        }
        BytecodeArrayWriter::BindLabel(&raw mut (*this).bytecode_array_writer_, label);
        this
    }

    pub unsafe fn Bind_BytecodeLoopHeader_ptr(this: *mut Self, loop_header: *mut BytecodeLoopHeader) -> *mut Self {
        // Flush the register optimizer when starting a loop to ensure all expected
        // registers are valid when jumping to the loop header.
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::Flush((*this).register_optimizer_);
            BytecodeRegisterOptimizer::ResetTypeHintForAccumulator((*this).register_optimizer_);
        }
        BytecodeArrayWriter::BindLoopHeader(&raw mut (*this).bytecode_array_writer_, loop_header);
        this
    }

    pub unsafe fn Bind_BytecodeJumpTable_ptr(
        this: *mut Self,
        jump_table: *mut BytecodeJumpTable,
        case_value: i32,
    ) -> *mut Self {
        // Flush the register optimizer when binding a jump table entry to ensure
        // all expected registers are valid when jumping to this location.
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::Flush((*this).register_optimizer_);
            BytecodeRegisterOptimizer::ResetTypeHintForAccumulator((*this).register_optimizer_);
        }
        BytecodeArrayWriter::BindJumpTableEntry(&raw mut (*this).bytecode_array_writer_, jump_table, case_value);
        this
    }

    pub unsafe fn MarkHandler(
        this: *mut Self,
        handler_id: i32,
        catch_prediction: HandlerTable_CatchPrediction,
    ) -> *mut Self {
        BytecodeArrayWriter::BindHandlerTarget(
            &raw mut (*this).bytecode_array_writer_,
            Self::handler_table_builder(this),
            handler_id,
        );
        HandlerTableBuilder::SetPrediction(Self::handler_table_builder(this), handler_id, catch_prediction);
        this
    }

    pub unsafe fn MarkTryBegin(this: *mut Self, handler_id: i32, context: Register) -> *mut Self {
        // Flush registers to make sure everything visible to the handler is
        // materialized.
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::Flush((*this).register_optimizer_);
        }
        BytecodeArrayWriter::BindTryRegionStart(
            &raw mut (*this).bytecode_array_writer_,
            Self::handler_table_builder(this),
            handler_id,
        );
        HandlerTableBuilder::SetContextRegister(Self::handler_table_builder(this), handler_id, context);
        this
    }

    pub unsafe fn MarkTryEnd(this: *mut Self, handler_id: i32) -> *mut Self {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::ResetTypeHintForAccumulator((*this).register_optimizer_);
        }
        BytecodeArrayWriter::BindTryRegionEnd(
            &raw mut (*this).bytecode_array_writer_,
            Self::handler_table_builder(this),
            handler_id,
        );
        this
    }

    pub unsafe fn DropHandlerEntry(this: *mut Self, handler_id: i32) -> *mut Self {
        HandlerTableBuilder::DropHandlerEntry(Self::handler_table_builder(this), handler_id);
        this
    }

    pub unsafe fn Jump(this: *mut Self, label: *mut BytecodeLabel) -> *mut Self {
        Self::OutputJump_i32(this, label, 0);
        this
    }

    pub unsafe fn JumpIfTrue(
        this: *mut Self,
        mode: BytecodeArrayBuilder_ToBooleanMode,
        label: *mut BytecodeLabel,
    ) -> *mut Self {
        if mode == bytecode_array_builder_to_boolean_mode::kAlreadyBoolean {
            Self::OutputJumpIfTrue_i32(this, label, 0);
        } else {
            Self::OutputJumpIfToBooleanTrue_i32(this, label, 0);
        }
        this
    }

    pub unsafe fn JumpIfFalse(
        this: *mut Self,
        mode: BytecodeArrayBuilder_ToBooleanMode,
        label: *mut BytecodeLabel,
    ) -> *mut Self {
        if mode == bytecode_array_builder_to_boolean_mode::kAlreadyBoolean {
            Self::OutputJumpIfFalse_i32(this, label, 0);
        } else {
            Self::OutputJumpIfToBooleanFalse_i32(this, label, 0);
        }
        this
    }

    pub unsafe fn JumpIfNull(this: *mut Self, label: *mut BytecodeLabel) -> *mut Self {
        Self::OutputJumpIfNull_i32(this, label, 0);
        this
    }

    pub unsafe fn JumpIfNotNull(this: *mut Self, label: *mut BytecodeLabel) -> *mut Self {
        Self::OutputJumpIfNotNull_i32(this, label, 0);
        this
    }

    pub unsafe fn JumpIfUndefined(this: *mut Self, label: *mut BytecodeLabel) -> *mut Self {
        Self::OutputJumpIfUndefined_i32(this, label, 0);
        this
    }

    pub unsafe fn JumpIfUndefinedOrNull(this: *mut Self, label: *mut BytecodeLabel) -> *mut Self {
        Self::OutputJumpIfUndefinedOrNull_i32(this, label, 0);
        this
    }

    pub unsafe fn JumpIfNotUndefined(this: *mut Self, label: *mut BytecodeLabel) -> *mut Self {
        Self::OutputJumpIfNotUndefined_i32(this, label, 0);
        this
    }

    pub unsafe fn JumpIfNil(
        this: *mut Self,
        label: *mut BytecodeLabel,
        op: Token_Value,
        nil: BytecodeArrayBuilder_NilValue,
    ) -> *mut Self {
        if op == Token::kEq {
            // TODO(rmcilroy): Implement JumpIfUndetectable.
            Self::JumpIfTrue(
                Self::CompareUndetectable(this),
                bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
                label,
            )
        } else if nil as i32 == Self::kUndefinedValue as i32 {
            Self::JumpIfUndefined(this, label)
        } else {
            Self::JumpIfNull(this, label)
        }
    }

    pub unsafe fn JumpIfNotNil(
        this: *mut Self,
        label: *mut BytecodeLabel,
        op: Token_Value,
        nil: BytecodeArrayBuilder_NilValue,
    ) -> *mut Self {
        if op == Token::kEq {
            // TODO(rmcilroy): Implement JumpIfUndetectable.
            Self::JumpIfFalse(
                Self::CompareUndetectable(this),
                bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
                label,
            )
        } else if nil as i32 == Self::kUndefinedValue as i32 {
            Self::JumpIfNotUndefined(this, label)
        } else {
            Self::JumpIfNotNull(this, label)
        }
    }

    pub unsafe fn JumpIfJSReceiver(this: *mut Self, label: *mut BytecodeLabel) -> *mut Self {
        Self::OutputJumpIfJSReceiver_i32(this, label, 0);
        this
    }

    pub unsafe fn JumpIfForInDone(
        this: *mut Self,
        label: *mut BytecodeLabel,
        index: Register,
        cache_length: Register,
    ) -> *mut Self {
        Self::OutputJumpIfForInDone_i32_Register_Register(this, label, 0, index, cache_length);
        this
    }

    pub unsafe fn JumpLoop(
        this: *mut Self,
        loop_header: *mut BytecodeLoopHeader,
        loop_depth: i32,
        position: i32,
        feedback_slot: i32,
    ) -> *mut Self {
        if position != kNoSourcePosition {
            // We need to attach a non-breakable source position to JumpLoop for its
            // implicit stack check, so we simply add it as expression position. There
            // can be a prior statement position from constructs like:
            //
            //    do var x;  while (false);
            //
            // A Nop could be inserted for empty statements, but since no code
            // is associated with these positions, instead we force the jump loop's
            // expression position which eliminates the empty statement's position.
            BytecodeSourceInfo::ForceExpressionPosition(&raw mut (*this).latest_source_info_, position);
        }
        Self::OutputJumpLoop(this, loop_header, loop_depth, feedback_slot);
        this
    }

    pub unsafe fn SwitchOnSmiNoFeedback(this: *mut Self, jump_table: *mut BytecodeJumpTable) -> *mut Self {
        Self::OutputSwitchOnSmiNoFeedback(this, jump_table);
        this
    }

    pub unsafe fn SetPendingMessage(this: *mut Self) -> *mut Self {
        Self::OutputSetPendingMessage(this);
        this
    }

    pub unsafe fn Throw(this: *mut Self) -> *mut Self {
        Self::OutputThrow(this);
        this
    }

    pub unsafe fn ReThrow(this: *mut Self) -> *mut Self {
        Self::OutputReThrow(this);
        this
    }

    pub unsafe fn Abort(this: *mut Self, reason: AbortReason) -> *mut Self {
        Self::OutputAbort_i32(this, reason as i32);
        this
    }

    pub unsafe fn Return(this: *mut Self) -> *mut Self {
        Self::OutputReturn(this);
        this
    }

    pub unsafe fn ThrowReferenceErrorIfTdzHole(this: *mut Self, name: *const AstRawString) -> *mut Self {
        let entry = Self::GetConstantPoolEntry_AstRawString_ptr(this, name);
        Self::OutputThrowReferenceErrorIfTdzHole_usize(this, entry);
        this
    }

    pub unsafe fn ThrowSuperNotCalledIfTdzHole(this: *mut Self) -> *mut Self {
        Self::OutputThrowSuperNotCalledIfTdzHole(this);
        this
    }

    pub unsafe fn ThrowSuperAlreadyCalledIfNotTdzHole(this: *mut Self) -> *mut Self {
        Self::OutputThrowSuperAlreadyCalledIfNotTdzHole(this);
        this
    }

    pub unsafe fn ThrowIfNotSuperConstructor(this: *mut Self, constructor: Register) -> *mut Self {
        Self::OutputThrowIfNotSuperConstructor_Register(this, constructor);
        this
    }

    pub unsafe fn Debugger(this: *mut Self) -> *mut Self {
        Self::OutputDebugger(this);
        this
    }

    pub unsafe fn IncBlockCounter(this: *mut Self, coverage_array_slot: i32) -> *mut Self {
        Self::OutputIncBlockCounter_i32(this, coverage_array_slot);
        this
    }

    pub unsafe fn ForInEnumerate(this: *mut Self, receiver: Register) -> *mut Self {
        Self::OutputForInEnumerate_Register(this, receiver);
        this
    }

    pub unsafe fn ForInPrepare(this: *mut Self, cache_info_triple: RegisterList, feedback_slot: i32) -> *mut Self {
        Self::OutputForInPrepare_RegisterList_i32(this, cache_info_triple, feedback_slot);
        this
    }

    pub unsafe fn ForInNext(
        this: *mut Self,
        receiver: Register,
        index: Register,
        cache_type_array_pair: RegisterList,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::OutputForInNext_Register_22a3(this, receiver, index, cache_type_array_pair, feedback_slot);
        this
    }

    pub unsafe fn ForInStep(this: *mut Self, index: Register) -> *mut Self {
        Self::OutputForInStep_Register(this, index);
        this
    }

    pub unsafe fn StoreModuleVariable(this: *mut Self, cell_index: i32, depth: i32) -> *mut Self {
        Self::OutputStaModuleVariable_i32_i32(this, cell_index, depth);
        this
    }

    pub unsafe fn LoadModuleVariable(this: *mut Self, cell_index: i32, depth: i32) -> *mut Self {
        Self::OutputLdaModuleVariable_i32_i32(this, cell_index, depth);
        this
    }

    pub unsafe fn SuspendGenerator(
        this: *mut Self,
        generator: Register,
        registers: RegisterList,
        suspend_id: i32,
    ) -> *mut Self {
        Self::OutputSuspendGenerator_Register_RegisterList_i32_i32(
            this,
            generator,
            registers,
            registers.register_count(),
            suspend_id,
        );
        this
    }

    pub unsafe fn SwitchOnGeneratorState(
        this: *mut Self,
        generator: Register,
        jump_table: *mut BytecodeJumpTable,
    ) -> *mut Self {
        let mut node = Self::CreateSwitchOnGeneratorStateNode_Register_usize_i32(
            this,
            generator,
            BytecodeJumpTable::constant_pool_index(jump_table),
            BytecodeJumpTable::size(jump_table),
        );
        Self::WriteSwitch(this, &raw mut node, jump_table);
        this
    }

    pub unsafe fn ResumeGenerator(this: *mut Self, generator: Register, registers: RegisterList) -> *mut Self {
        Self::OutputResumeGenerator_Register_RegisterList_i32(this, generator, registers, registers.register_count());
        this
    }

    pub unsafe fn CallProperty(
        this: *mut Self,
        callable: Register,
        args: RegisterList,
        feedback_slot: i32,
    ) -> *mut Self {
        if args.register_count() == 1 {
            Self::OutputCallProperty0_Register_Register_i32(this, callable, args.op_index(0), feedback_slot);
        } else if args.register_count() == 2 {
            Self::OutputCallProperty1_Register_Register_Register_i32(
                this,
                callable,
                args.op_index(0),
                args.op_index(1),
                feedback_slot,
            );
        } else if args.register_count() == 3 {
            Self::OutputCallProperty2_Register_4fcf(
                this,
                callable,
                args.op_index(0),
                args.op_index(1),
                args.op_index(2),
                feedback_slot,
            );
        } else {
            Self::OutputCallProperty_Register_RegisterList_i32_i32(
                this,
                callable,
                args,
                args.register_count(),
                feedback_slot,
            );
        }
        this
    }

    pub unsafe fn CallUndefinedReceiver(
        this: *mut Self,
        callable: Register,
        args: RegisterList,
        feedback_slot: i32,
    ) -> *mut Self {
        if args.register_count() == 0 {
            Self::OutputCallUndefinedReceiver0_Register_i32(this, callable, feedback_slot);
        } else if args.register_count() == 1 {
            Self::OutputCallUndefinedReceiver1_Register_Register_i32(this, callable, args.op_index(0), feedback_slot);
        } else if args.register_count() == 2 {
            Self::OutputCallUndefinedReceiver2_Register_Register_Register_i32(
                this,
                callable,
                args.op_index(0),
                args.op_index(1),
                feedback_slot,
            );
        } else {
            Self::OutputCallUndefinedReceiver_Register_RegisterList_i32_i32(
                this,
                callable,
                args,
                args.register_count(),
                feedback_slot,
            );
        }
        this
    }

    pub unsafe fn CallAnyReceiver(
        this: *mut Self,
        callable: Register,
        args: RegisterList,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::OutputCallAnyReceiver_Register_RegisterList_i32_i32(
            this,
            callable,
            args,
            args.register_count(),
            feedback_slot,
        );
        this
    }

    pub unsafe fn CallWithSpread(
        this: *mut Self,
        callable: Register,
        args: RegisterList,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::OutputCallWithSpread_Register_RegisterList_i32_i32(
            this,
            callable,
            args,
            args.register_count(),
            feedback_slot,
        );
        this
    }

    pub unsafe fn Construct(
        this: *mut Self,
        constructor: Register,
        args: RegisterList,
        feedback_slot_id: i32,
    ) -> *mut Self {
        Self::OutputConstruct_Register_RegisterList_i32_i32(
            this,
            constructor,
            args,
            args.register_count(),
            feedback_slot_id,
        );
        this
    }

    pub unsafe fn ConstructWithSpread(
        this: *mut Self,
        constructor: Register,
        args: RegisterList,
        feedback_slot_id: i32,
    ) -> *mut Self {
        Self::OutputConstructWithSpread_Register_RegisterList_i32_i32(
            this,
            constructor,
            args,
            args.register_count(),
            feedback_slot_id,
        );
        this
    }

    pub unsafe fn ConstructForwardAllArgs(this: *mut Self, constructor: Register, feedback_slot_id: i32) -> *mut Self {
        Self::OutputConstructForwardAllArgs_Register_i32(this, constructor, feedback_slot_id);
        this
    }

    pub unsafe fn CallRuntime_RegisterList(
        this: *mut Self,
        function_id: Runtime_FunctionId,
        args: RegisterList,
    ) -> *mut Self {
        Self::UpdateMaxArguments(this, args.register_count());
        if IntrinsicsHelper::IsSupported(function_id) {
            let intrinsic_id = IntrinsicsHelper::FromRuntimeId(function_id);
            Self::OutputInvokeIntrinsic_i32_RegisterList_i32(this, intrinsic_id, args, args.register_count());
        } else {
            Self::OutputCallRuntime_i32_RegisterList_i32(this, function_id, args, args.register_count());
        }
        this
    }

    pub unsafe fn CallRuntime_Register(this: *mut Self, function_id: Runtime_FunctionId, arg: Register) -> *mut Self {
        Self::CallRuntime_RegisterList(this, function_id, RegisterList::new_Register(arg))
    }

    pub unsafe fn CallRuntime(this: *mut Self, function_id: Runtime_FunctionId) -> *mut Self {
        Self::CallRuntime_RegisterList(this, function_id, RegisterList::new())
    }

    pub unsafe fn CallRuntimeForPair_RegisterList(
        this: *mut Self,
        function_id: Runtime_FunctionId,
        args: RegisterList,
        return_pair: RegisterList,
    ) -> *mut Self {
        Self::UpdateMaxArguments(this, args.register_count());
        Self::OutputCallRuntimeForPair_u16_RegisterList_2e69(
            this,
            function_id as u16,
            args,
            args.register_count(),
            return_pair,
        );
        this
    }

    pub unsafe fn CallRuntimeForPair(
        this: *mut Self,
        function_id: Runtime_FunctionId,
        arg: Register,
        return_pair: RegisterList,
    ) -> *mut Self {
        Self::CallRuntimeForPair_RegisterList(this, function_id, RegisterList::new_Register(arg), return_pair)
    }

    pub unsafe fn CallJSRuntime(this: *mut Self, context_index: i32, args: RegisterList) -> *mut Self {
        Self::UpdateMaxArguments(this, args.register_count());
        Self::OutputCallJSRuntime_i32_RegisterList_i32(this, context_index, args, args.register_count());
        this
    }

    pub unsafe fn Delete(this: *mut Self, object: Register, language_mode: LanguageMode) -> *mut Self {
        if language_mode == language_mode::kSloppy {
            Self::OutputDeletePropertySloppy_Register(this, object);
        } else {
            Self::OutputDeletePropertyStrict_Register(this, object);
        }
        this
    }

    pub unsafe fn GetConstantPoolEntry_AstRawString_ptr(this: *mut Self, raw_string: *const AstRawString) -> usize {
        ConstantArrayBuilder::Insert_AstRawString_ptr(Self::constant_array_builder(this), raw_string)
    }

    pub unsafe fn GetConstantPoolEntry_AstConsString_ptr(this: *mut Self, cons_string: *const AstConsString) -> usize {
        ConstantArrayBuilder::Insert_AstConsString_ptr(Self::constant_array_builder(this), cons_string)
    }

    pub unsafe fn GetConstantPoolEntry_AstBigInt(this: *mut Self, bigint: AstBigInt) -> usize {
        ConstantArrayBuilder::Insert_AstBigInt(Self::constant_array_builder(this), bigint)
    }

    pub unsafe fn GetConstantPoolEntry_Scope_ptr(this: *mut Self, scope: *const Scope) -> usize {
        ConstantArrayBuilder::Insert_Scope_ptr(Self::constant_array_builder(this), scope)
    }

    pub unsafe fn GetConstantPoolEntry(this: *mut Self, number: f64) -> usize {
        ConstantArrayBuilder::Insert(Self::constant_array_builder(this), number)
    }

    pub unsafe fn AsyncIteratorSymbolConstantPoolEntry(this: *mut Self) -> usize {
        ConstantArrayBuilder::InsertAsyncIteratorSymbol(Self::constant_array_builder(this))
    }

    pub unsafe fn ClassFieldsSymbolConstantPoolEntry(this: *mut Self) -> usize {
        ConstantArrayBuilder::InsertClassFieldsSymbol(Self::constant_array_builder(this))
    }

    pub unsafe fn EmptyArrayBoilerplateDescriptionConstantPoolEntry(this: *mut Self) -> usize {
        ConstantArrayBuilder::InsertEmptyArrayBoilerplateDescription(Self::constant_array_builder(this))
    }

    pub unsafe fn EmptyFixedArrayConstantPoolEntry(this: *mut Self) -> usize {
        ConstantArrayBuilder::InsertEmptyFixedArray(Self::constant_array_builder(this))
    }

    pub unsafe fn EmptyObjectBoilerplateDescriptionConstantPoolEntry(this: *mut Self) -> usize {
        ConstantArrayBuilder::InsertEmptyObjectBoilerplateDescription(Self::constant_array_builder(this))
    }

    pub unsafe fn InterpreterTrampolineSymbolConstantPoolEntry(this: *mut Self) -> usize {
        ConstantArrayBuilder::InsertInterpreterTrampolineSymbol(Self::constant_array_builder(this))
    }

    pub unsafe fn IteratorSymbolConstantPoolEntry(this: *mut Self) -> usize {
        ConstantArrayBuilder::InsertIteratorSymbol(Self::constant_array_builder(this))
    }

    pub unsafe fn NaNConstantPoolEntry(this: *mut Self) -> usize {
        ConstantArrayBuilder::InsertNaN(Self::constant_array_builder(this))
    }

    pub unsafe fn AllocateJumpTable(
        this: *mut Self,
        mut size: i32,
        mut case_value_base: i32,
    ) -> *mut BytecodeJumpTable {
        let mut constant_pool_index =
            ConstantArrayBuilder::InsertJumpTable(Self::constant_array_builder(this), size as usize);
        Zone::New_2db0(
            Self::zone(this),
            &raw mut constant_pool_index,
            &raw mut size,
            &raw mut case_value_base,
            &mut Self::zone(this),
        )
    }

    pub unsafe fn TrimJumpTable(this: *mut Self, jump_table: *mut BytecodeJumpTable, size: i32) {
        if size == BytecodeJumpTable::size(jump_table) {
            return;
        }
        BytecodeArrayWriter::PatchJumpTableSize(&raw mut (*this).bytecode_array_writer_, jump_table, size);
    }

    pub unsafe fn AllocateDeferredConstantPoolEntry(this: *mut Self) -> usize {
        ConstantArrayBuilder::InsertDeferred(Self::constant_array_builder(this))
    }

    pub unsafe fn SetDeferredConstantPoolEntry(this: *mut Self, entry: usize, object: Handle_Object) {
        ConstantArrayBuilder::SetDeferredAt(Self::constant_array_builder(this), entry, object);
    }

    pub unsafe fn RegisterIsValid(this: *const Self, reg: Register) -> bool {
        if !reg.is_valid() {
            return false;
        }
        if reg.is_current_context() || reg.is_function_closure() {
            true
        } else if reg.is_parameter() {
            let parameter_index: i32 = reg.ToParameterIndex();
            parameter_index >= 0 && parameter_index < Self::parameter_count(this) as i32
        } else if reg.index() < Self::fixed_register_count(this) {
            true
        } else {
            BytecodeRegisterAllocator::RegisterIsLive(Self::register_allocator_const(this), reg)
        }
    }

    pub unsafe fn RegisterListIsValid(this: *const Self, reg_list: RegisterList) -> bool {
        if reg_list.register_count() == 0 {
            reg_list.first_register().op_eq(Register::new(0))
        } else {
            let first_reg_index: i32 = reg_list.first_register().index();
            for i in 0..reg_list.register_count() {
                if !Self::RegisterIsValid(this, Register::new(first_reg_index.wrapping_add(i))) {
                    return false;
                }
            }
            true
        }
    }

    pub unsafe fn PrepareToOutputBytecode_199_0(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_199_0((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_68_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_68_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_81_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_81_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_80_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_80_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_196_5(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_196_5((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_76_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_76_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_89_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_89_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_96_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_96_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_74_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_74_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_87_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_87_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_75_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_75_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_88_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_88_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_104_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_104_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_116_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_116_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_105_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_105_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_106_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_106_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_107_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_107_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_108_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_108_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_114_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_114_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_115_4(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_115_4((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_109_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_109_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_110_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_110_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_111_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_111_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_112_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_112_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_113_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_113_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_141_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_141_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_118_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_118_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_120_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_120_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_119_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_119_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_137_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_137_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_136_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_136_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_144_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_144_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_145_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_145_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_143_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_143_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_138_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_138_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_140_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_140_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_148_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_148_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_146_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_146_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_147_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_147_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_150_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_150_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_139_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_139_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_135_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_135_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_152_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_152_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_151_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_151_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_149_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_149_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_197_4(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_197_4((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_94_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_94_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_63_5(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_63_5((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_65_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_65_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_60_5(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_60_5((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_61_5(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_61_5((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_101_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_101_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_100_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_100_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_71_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_71_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_84_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_84_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_73_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_73_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_86_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_86_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_103_0(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_103_0((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_179_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_179_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_181_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_181_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_180_5(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_180_5((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_182_0(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_182_0((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_183_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_183_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_55_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_55_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_195_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_195_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_54_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_54_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_52_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_52_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_53_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_53_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_56_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_56_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_102_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_102_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_142_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_142_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_93_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_93_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_198_0(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_198_0((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_117_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_117_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_154_0(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_154_0((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_170_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_170_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_177_0(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_177_0((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_176_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_176_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_172_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_172_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_174_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_174_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_171_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_171_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_168_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_168_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_167_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_167_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_169_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_169_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_173_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_173_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_175_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_175_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_153_4(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_153_4((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_20_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_20_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_22_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_22_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_21_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_21_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_25_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_25_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_24_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_24_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_19_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_19_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_36_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_36_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_37_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_37_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_23_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_23_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_26_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_26_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_45_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_45_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_49_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_49_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_44_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_44_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_48_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_48_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_46_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_46_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_50_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_50_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_43_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_43_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_47_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_47_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_57_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_57_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_15_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_15_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_13_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_13_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_17_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_17_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_16_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_16_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_18_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_18_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_14_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_14_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_12_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_12_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_11_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_11_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_98_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_98_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_72_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_72_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_85_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_85_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_28_0(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_28_0((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_70_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_70_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_83_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_83_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_95_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_95_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_30_0(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_30_0((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_29_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_29_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_186_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_186_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_194_2(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_194_2((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_187_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_187_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_62_5(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_62_5((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_59_5(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_59_5((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_184_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_184_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_67_5(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_67_5((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_66_5(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_66_5((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_77_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_77_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_90_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_90_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_78_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_78_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_79_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_79_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_92_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_92_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_91_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_91_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_41_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_41_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_39_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_39_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_42_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_42_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_40_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_40_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_38_5(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_38_5((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_64_5(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_64_5((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_51_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_51_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_58_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_58_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_69_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_69_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_82_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_82_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_193_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_193_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_192_0(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_192_0((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_178_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_178_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_121_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_121_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_122_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_122_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_124_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_124_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_126_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_126_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_128_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_128_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_127_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_127_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_123_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_123_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_125_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_125_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_33_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_33_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_31_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_31_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_35_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_35_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_34_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_34_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_32_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_32_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_185_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_185_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_191_0(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_191_0((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_188_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_188_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_190_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_190_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_189_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_189_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_134_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_134_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_97_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_97_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_129_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_129_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_130_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_130_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_131_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_131_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_132_1(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_132_1((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_133_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_133_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn PrepareToOutputBytecode_99_3(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode_99_3((*this).register_optimizer_);
        }
    }

    pub unsafe fn GetInputRegisterOperand(this: *mut Self, mut reg: Register) -> u32 {
        if !(*this).register_optimizer_.is_null() {
            reg = BytecodeRegisterOptimizer::GetInputRegister((*this).register_optimizer_, reg);
        }
        reg.ToOperand() as u32
    }

    pub unsafe fn GetOutputRegisterOperand(this: *mut Self, reg: Register) -> u32 {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareOutputRegister((*this).register_optimizer_, reg);
        }
        reg.ToOperand() as u32
    }

    pub unsafe fn GetInputOutputRegisterOperand(this: *mut Self, reg: Register) -> u32 {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareOutputRegister((*this).register_optimizer_, reg);
        }
        reg.ToOperand() as u32
    }

    pub unsafe fn GetInputRegisterListOperand(this: *mut Self, mut reg_list: RegisterList) -> u32 {
        if !(*this).register_optimizer_.is_null() {
            reg_list = BytecodeRegisterOptimizer::GetInputRegisterList((*this).register_optimizer_, reg_list);
        }
        reg_list.first_register().ToOperand() as u32
    }

    pub unsafe fn GetOutputRegisterListOperand(this: *mut Self, reg_list: RegisterList) -> u32 {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareOutputRegisterList((*this).register_optimizer_, reg_list);
        }
        reg_list.first_register().ToOperand() as u32
    }

    pub unsafe fn EmitFunctionStartSourcePosition(this: *mut Self, position: i32) {
        BytecodeArrayWriter::SetFunctionEntrySourcePosition(&raw mut (*this).bytecode_array_writer_, position);
        // Force an expression position to make sure we have one. If the next bytecode
        // overwrites it, it’s fine since it would mean we have a source position
        // anyway.
        BytecodeSourceInfo::ForceExpressionPosition(&raw mut (*this).latest_source_info_, position);
    }
}

pub unsafe fn op_shl(os: *mut ostream, mode: *const BytecodeArrayBuilder_ToBooleanMode) -> *mut ostream {
    match *mode {
        bytecode_array_builder_to_boolean_mode::kAlreadyBoolean => {
            return op_shl_char_traits_i8_i8_ptr(os, c"AlreadyBoolean".as_ptr());
        }
        bytecode_array_builder_to_boolean_mode::kConvertToBoolean => {
            return op_shl_char_traits_i8_i8_ptr(os, c"ConvertToBoolean".as_ptr());
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilder {
    pub zone_: *mut Zone,
    pub feedback_vector_spec_: *mut FeedbackVectorSpec,
    pub bytecode_generated_: bool,
    pub constant_array_builder_: ConstantArrayBuilder,
    pub handler_table_builder_: HandlerTableBuilder,
    pub parameter_count_: u16,
    pub max_arguments_: u16,
    pub local_register_count_: i32,
    pub register_allocator_: BytecodeRegisterAllocator,
    pub bytecode_array_writer_: BytecodeArrayWriter,
    pub register_optimizer_: *mut BytecodeRegisterOptimizer,
    pub latest_source_info_: BytecodeSourceInfo,
    pub deferred_source_info_: BytecodeSourceInfo,
    pub potentially_throwing_bytecode_count_: i32,
}

impl rt::Destroy for BytecodeArrayBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeArrayBuilder) { BytecodeArrayBuilder::dtor(this) }
}

impl BytecodeArrayBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConstantArrayBuilder::dtor(&raw mut (*this).constant_array_builder_); }

    // Get the number of parameters expected by function.
    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> u16 { (*this).parameter_count_ }

    #[inline]
    pub unsafe fn max_arguments(this: *const Self) -> u16 { (*this).max_arguments_ }

    #[inline]
    pub unsafe fn UpdateMaxArguments(this: *mut Self, max_arguments: i32) {
        let _cmp = CmpLEImpl_i32_i32(max_arguments, Code::kMaxArguments);
        rt::check!(_cmp, V8_Fatal, c"max_arguments <= Code::kMaxArguments");
        (*this).max_arguments_ = (*this).max_arguments_.max(max_arguments as u16);
    }

    // Get the number of locals required for bytecode array.
    #[inline]
    pub unsafe fn locals_count(this: *const Self) -> i32 { (*this).local_register_count_ }

    #[inline]
    pub unsafe fn potentially_throwing_bytecode_count(this: *const Self) -> i32 {
        (*this).potentially_throwing_bytecode_count_
    }

    // Returns the number of fixed (non-temporary) registers.
    #[inline]
    pub unsafe fn fixed_register_count(this: *const Self) -> i32 { Self::locals_count(this) }

    // Returns the number of fixed and temporary registers.
    #[inline]
    pub unsafe fn total_register_count(this: *const Self) -> i32 {
        BytecodeRegisterAllocator::maximum_register_count(Self::register_allocator_const(this))
    }
}

pub type BytecodeArrayBuilder_ToBooleanMode = i32;
pub mod bytecode_array_builder_to_boolean_mode {
    pub const kConvertToBoolean: i32 = 0;
    pub const kAlreadyBoolean: i32 = 1;
}

// JavaScript defines two kinds of 'nil'.
pub type BytecodeArrayBuilder_NilValue = u32;
impl BytecodeArrayBuilder {
    pub const kNullValue: BytecodeArrayBuilder_NilValue = 0;
    pub const kUndefinedValue: BytecodeArrayBuilder_NilValue = 1;

    // Creates a new handler table entry and returns a {hander_id} identifying the
    // entry, so that it can be referenced by above exception handling support.
    #[inline]
    pub unsafe fn NewHandlerEntry(this: *mut Self) -> i32 {
        HandlerTableBuilder::NewHandlerEntry(Self::handler_table_builder(this))
    }

    #[inline]
    pub unsafe fn GetRegisterOptimizer(this: *mut Self) -> *mut BytecodeRegisterOptimizer {
        (*this).register_optimizer_
    }

    #[inline]
    pub unsafe fn SetStatementPosition_Statement_ptr(this: *mut Self, stmt: *mut Statement, is_breakable: bool) {
        Self::SetStatementPosition(this, (*stmt).base.position(), is_breakable);
    }

    #[inline]
    pub unsafe fn MaybePopSourcePosition(this: *mut Self, scope_start: i32) -> optional_BytecodeSourceInfo {
        if !(*this).latest_source_info_.is_valid() || (*this).latest_source_info_.source_position() < scope_start {
            return optional_BytecodeSourceInfo::new(nullopt);
        }
        let source_info = (*this).latest_source_info_;
        BytecodeSourceInfo::set_invalid(&raw mut (*this).latest_source_info_);
        optional_BytecodeSourceInfo::new_BytecodeSourceInfo_0(source_info)
    }

    #[inline]
    pub unsafe fn PushSourcePosition(this: *mut Self, source_info: BytecodeSourceInfo) {
        (*this).latest_source_info_ = source_info;
    }

    #[inline]
    pub unsafe fn SetStatementPosition(this: *mut Self, position: i32, is_breakable: bool) {
        if position == kNoSourcePosition {
            return;
        }
        BytecodeSourceInfo::MakeStatementPosition(&raw mut (*this).latest_source_info_, position, is_breakable);
    }

    #[inline]
    pub unsafe fn SetExpressionPosition_Expression_ptr(this: *mut Self, expr: *mut Expression) {
        Self::SetExpressionPosition(this, (*expr).base.position());
    }

    #[inline]
    pub unsafe fn SetExpressionPosition(this: *mut Self, position: i32) {
        if position == kNoSourcePosition {
            return;
        }
        if !(*this).latest_source_info_.is_statement() {
            // Ensure the current expression position is overwritten with the
            // latest value.
            BytecodeSourceInfo::MakeExpressionPosition(&raw mut (*this).latest_source_info_, position);
        }
    }

    #[inline]
    pub unsafe fn SetExpressionAsStatementPosition(this: *mut Self, mut expr: *mut Expression, is_breakable: bool) {
        // A binary comma expression is positioned at its right operand, which the
        // parser uses as the end of the preceding arrow function parameter's
        // initializer. As a statement, it starts at its leftmost operand instead,
        // which can also be nested in the first operand of an n-ary one.
        loop {
            if (*expr).base.IsBinaryOperation()
                && BinaryOperation::op(AstNode::AsBinaryOperation(expr as *mut AstNode)) == Token::kComma
            {
                expr = BinaryOperation::left(AstNode::AsBinaryOperation(expr as *mut AstNode));
            } else if (*expr).base.IsNaryOperation()
                && NaryOperation::op(AstNode::AsNaryOperation(expr as *mut AstNode)) == Token::kComma
            {
                expr = NaryOperation::first(AstNode::AsNaryOperation(expr as *mut AstNode));
            } else {
                break;
            }
        }
        Self::SetStatementPosition(this, (*expr).base.position(), is_breakable);
    }

    #[inline]
    pub unsafe fn RemainderOfBlockIsDead(this: *const Self) -> bool {
        BytecodeArrayWriter::RemainderOfBlockIsDead(&raw const (*this).bytecode_array_writer_)
    }

    #[inline]
    pub unsafe fn current_bytecode_size(this: *const Self) -> usize {
        BytecodeArrayWriter::current_bytecode_size(&raw const (*this).bytecode_array_writer_)
    }

    // Accessors
    #[inline]
    pub unsafe fn register_allocator(this: *mut Self) -> *mut BytecodeRegisterAllocator {
        &raw mut (*this).register_allocator_
    }

    #[inline]
    pub unsafe fn register_allocator_const(this: *const Self) -> *const BytecodeRegisterAllocator {
        &raw const (*this).register_allocator_
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn constant_array_builder(this: *mut Self) -> *mut ConstantArrayBuilder {
        &raw mut (*this).constant_array_builder_
    }

    #[inline]
    pub unsafe fn handler_table_builder(this: *mut Self) -> *mut HandlerTableBuilder {
        &raw mut (*this).handler_table_builder_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowTrackingScope {
    pub builder_: *mut BytecodeArrayBuilder,
    pub start_count_: i32,
}

impl ThrowTrackingScope {
    #[inline]
    pub unsafe fn new(builder: *mut BytecodeArrayBuilder) -> Self {
        Self { builder_: builder, start_count_: BytecodeArrayBuilder::potentially_throwing_bytecode_count(builder) }
    }

    #[inline]
    pub unsafe fn HasEmittedThrowingBytecode(self) -> bool {
        BytecodeArrayBuilder::potentially_throwing_bytecode_count(self.builder_) > self.start_count_
    }
}
