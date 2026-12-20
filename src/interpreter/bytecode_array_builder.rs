// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-array-builder.cc, src/interpreter/bytecode-array-builder.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::ast::ast::{AstNode, BinaryOperation, Expression, NaryOperation, Statement};
use crate::src::ast::ast_value_factory::{AstBigInt, AstConsString, AstRawString};
use crate::src::ast::scopes::Scope;
use crate::src::ast::variables::Variable;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal};
use crate::src::base::numerics::safe_conversions::checked_cast;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::handler_table::HandlerTable_CatchPrediction;
use crate::src::codegen::source_position_table::{SourcePositionTableBuilder, SourcePositionTableBuilder_RecordingMode};
use crate::src::common::globals::{
    AddStringConstantAndInternalizeVariant, ContextMode, CreateArgumentsType, LanguageMode, LookupHoistingMode,
    TypeofMode, context_mode, create_arguments_type, kNoSourcePosition, kNotAssigned, kUninitializedEmbeddedFeedback,
    language_mode, typeof_mode,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::interpreter::bytecode_array_writer::BytecodeArrayWriter;
use crate::src::interpreter::bytecode_flags_and_tokens::{
    StoreLookupSlotFlags, TestTypeOfFlags, TestTypeOfFlags_LiteralFlag,
};
use crate::src::interpreter::bytecode_jump_table::BytecodeJumpTable;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLoopHeader};
use crate::src::interpreter::bytecode_node::BytecodeNode;
use crate::src::interpreter::bytecode_operands::implicit_register_use;
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::src::interpreter::bytecode_register_optimizer::{
    BytecodeRegisterOptimizer, BytecodeRegisterOptimizer_BytecodeWriter,
};
use crate::src::interpreter::bytecode_source_info::{BytecodeSourceInfo, bytecode_source_info_position_type};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes, bytecode};
use crate::src::interpreter::constant_array_builder::ConstantArrayBuilder;
use crate::src::interpreter::handler_table_builder::HandlerTableBuilder;
use crate::src::interpreter::interpreter_intrinsics::IntrinsicsHelper;
use crate::src::numbers::conversions::DoubleToSmiInteger;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::feedback_vector::FeedbackVectorSpec;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::objects::Object;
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
        zone: *mut Zone,
        parameter_count: i32,
        locals_count: i32,
        feedback_vector_spec: *mut FeedbackVectorSpec,
        source_position_mode: SourcePositionTableBuilder_RecordingMode,
    ) {
        (*this).zone_ = zone;
        (*this).feedback_vector_spec_ = feedback_vector_spec;
        (*this).bytecode_generated_ = false;
        ConstantArrayBuilder::ctor(&raw mut (*this).constant_array_builder_, zone);
        HandlerTableBuilder::ctor(&raw mut (*this).handler_table_builder_, zone);
        (*this).parameter_count_ = checked_cast(parameter_count);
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
            (*this).register_optimizer_ = Zone::New_BytecodeRegisterOptimizer(
                zone,
                zone,
                &raw mut (*this).register_allocator_,
                Self::fixed_register_count(this),
                parameter_count,
                Zone::internal_New_T_102_41a51::<RegisterTransferWriter>(zone, RegisterTransferWriter::new(this))
                    as *mut BytecodeRegisterOptimizer_BytecodeWriter,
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

    pub unsafe fn ToBytecodeArray_Isolate(this: *mut Self, isolate: *mut Isolate) -> Handle<BytecodeArray> {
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

    pub unsafe fn ToBytecodeArray_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate) -> Handle<BytecodeArray> {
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
    ) -> DirectHandle<TrustedByteArray> {
        BytecodeArrayWriter::ToSourcePositionTable_Isolate(&raw mut (*this).bytecode_array_writer_, isolate)
    }

    pub unsafe fn ToSourcePositionTable_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> DirectHandle<TrustedByteArray> {
        BytecodeArrayWriter::ToSourcePositionTable_LocalIsolate(&raw mut (*this).bytecode_array_writer_, isolate)
    }

    /// Returns the current source position for the given |bytecode|.
    #[inline(always)]
    pub unsafe fn CurrentSourcePosition(ret: *mut BytecodeSourceInfo, this: *mut Self, bytecode: Bytecode) {
        *ret = BytecodeSourceInfo::new();
        if BytecodeSourceInfo::is_valid(&raw const (*this).latest_source_info_) {
            // Statement positions need to be emitted immediately.  Expression
            // positions can be pushed back until a bytecode is found that can
            // throw (if expression position filtering is turned on). We only
            // invalidate the existing source position information if it is used.
            if BytecodeSourceInfo::is_statement(&raw const (*this).latest_source_info_)
                || !(*v8_flags.p()).ignition_filter_expression_positions.to_bool()
                || !Bytecodes::IsWithoutExternalSideEffects(bytecode)
                || Bytecodes::IsJumpIfToBoolean(bytecode)
            {
                *ret = (*this).latest_source_info_;
                BytecodeSourceInfo::set_invalid(&raw mut (*this).latest_source_info_);
            }
        }
    }

    /// Sets a deferred source info which should be emitted before any future
    /// source info (either attached to a following bytecode or as a nop).
    pub unsafe fn SetDeferredSourceInfo(this: *mut Self, source_info: *mut BytecodeSourceInfo) {
        if !BytecodeSourceInfo::is_valid(source_info) {
            return;
        }
        (*this).deferred_source_info_ = *source_info;
    }

    /// Either attach deferred source info to node, or emit it as a nop bytecode
    /// if node already have valid source info.
    pub unsafe fn AttachOrEmitDeferredSourceInfo(this: *mut Self, node: *mut BytecodeNode) {
        if !BytecodeSourceInfo::is_valid(&raw const (*this).deferred_source_info_) {
            return;
        }
        if !BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)) {
            BytecodeNode::set_source_info(node, &mut { (*this).deferred_source_info_ });
        } else if BytecodeSourceInfo::is_statement(&raw const (*this).deferred_source_info_)
            && BytecodeSourceInfo::is_expression(BytecodeNode::source_info(node))
        {
            let mut source_position = *BytecodeNode::source_info(node);
            BytecodeSourceInfo::MakeStatementPosition(
                &raw mut source_position,
                BytecodeSourceInfo::source_position(&raw const source_position),
                true,
            );
            BytecodeNode::set_source_info(node, &mut { source_position });
        }
        BytecodeSourceInfo::set_invalid(&raw mut (*this).deferred_source_info_);
    }

    /// All bytecodes but jumps and switches come through here. What C++ does in eight functions, in their order.
    #[inline(never)]
    pub unsafe fn Write(this: *mut Self, node: *mut BytecodeNode) {
        let bytecode = (*node).bytecode_;
        #[cfg(DEBUG)]
        compare_with_cpp(bytecode);
        let facts = FACTS[bytecode as usize];
        if (*this).deferred_source_info_.position_type_ != bytecode_source_info_position_type::kNone {
            Self::AttachOrEmitDeferredSourceInfo(this, node);
        }
        (*this).potentially_throwing_bytecode_count_ =
            (*this).potentially_throwing_bytecode_count_.wrapping_add((facts & ACTS != 0) as i32);

        let writer: *mut BytecodeArrayWriter = &raw mut (*this).bytecode_array_writer_;
        if (*writer).exit_seen_in_block_ {
            return;
        }
        (*writer).exit_seen_in_block_ = facts & LEAVES != 0;
        let has_position = (*node).source_info_.position_type_ != bytecode_source_info_position_type::kNone;
        if (*writer).elide_noneffectful_bytecodes_ {
            let bytes = &raw mut (*writer).bytecodes_;
            let mut one_has = has_position;
            // The last bytecode loaded the accumulator, and this one writes it without reading it: only this one stays.
            if FACTS[(*writer).last_bytecode_ as usize] & LOADS != 0
                && Bytecodes::GetImplicitRegisterUse(bytecode) == implicit_register_use::kWriteAccumulator
                && !((*writer).last_bytecode_had_source_info_ && has_position)
            {
                (*bytes).end_ = (*bytes).data_.add((*writer).last_bytecode_offset_);
                one_has |= (*writer).last_bytecode_had_source_info_;
            }
            (*writer).last_bytecode_ = bytecode;
            (*writer).last_bytecode_had_source_info_ = one_has;
            (*writer).last_bytecode_offset_ = ((*bytes).end_ as usize).wrapping_sub((*bytes).data_ as usize);
        }
        // Most functions are compiled without positions, and again if an error needs them.
        if has_position && !SourcePositionTableBuilder::Omit(&raw const (*writer).source_position_table_builder_) {
            BytecodeArrayWriter::UpdateSourcePositionTable(writer, node);
        }
        BytecodeArrayWriter::EmitBytecode(writer, node);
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

    /// Outputs raw register transfer bytecodes without going through the register
    /// optimizer.
    pub unsafe fn OutputLdarRaw(this: *mut Self, reg: Register) {
        let operand = reg.ToOperand() as u32;
        let mut node = BytecodeNode::Ldar_u32(&mut BytecodeSourceInfo::new(), operand);
        Self::Write(this, &raw mut node);
    }

    pub unsafe fn OutputStarRaw(this: *mut Self, reg: Register) {
        let operand = reg.ToOperand() as u32;
        let mut short_code = reg.TryToShortStar();
        let mut node: BytecodeNode = if short_code.__Cr_to_bool_const_b2e93() {
            BytecodeNode::new(
                *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut short_code),
                &mut BytecodeSourceInfo::new(),
            )
        } else {
            BytecodeNode::Star_u32(&mut BytecodeSourceInfo::new(), operand)
        };
        Self::Write(this, &raw mut node);
    }

    pub unsafe fn OutputMovRaw(this: *mut Self, src: Register, dest: Register) {
        let operand0 = src.ToOperand() as u32;
        let operand1 = dest.ToOperand() as u32;
        let mut node = BytecodeNode::Mov_u32_u32(&mut BytecodeSourceInfo::new(), operand0, operand1);
        Self::Write(this, &raw mut node);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsignedOperandHelper<const TYPE_INFO: u8> {
    pub _empty: u8,
}

impl<const TYPE_INFO: u8> UnsignedOperandHelper<TYPE_INFO> {
    #[inline(always)]
    pub unsafe fn Convert_usize(builder: *mut BytecodeArrayBuilder, value: usize) -> u32 { value as u32 }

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
pub struct interpreter_BytecodeNodeBuilder_211bf<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES0: u8,
> {
    pub _empty: u8,
}

pub type BytecodeNodeBuilder_199_0_6 = interpreter_BytecodeNodeBuilder_211bf<199, 0, 6>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct interpreter_BytecodeNodeBuilder_d6385<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES0: u8,
    const OPERAND_TYPES1: u8,
> {
    pub _empty: u8,
}

pub type BytecodeNodeBuilder_68_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<68, 3, 15, 7>;

pub type BytecodeNodeBuilder_81_3_14_7 = interpreter_BytecodeNodeBuilder_d6385<81, 3, 14, 7>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct interpreter_BytecodeNodeBuilder_a3ea9<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES0: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
> {
    pub _empty: u8,
}

pub type BytecodeNodeBuilder_80_3_15_9_1 = interpreter_BytecodeNodeBuilder_a3ea9<80, 3, 15, 9, 1>;

pub type BytecodeNodeBuilder_196_5_19_13 = interpreter_BytecodeNodeBuilder_d6385<196, 5, 19, 13>;

pub type BytecodeNodeBuilder_76_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<76, 3, 15, 7>;

pub type BytecodeNodeBuilder_89_3_14_7 = interpreter_BytecodeNodeBuilder_d6385<89, 3, 14, 7>;

pub type BytecodeNodeBuilder_96_3_7 = interpreter_BytecodeNodeBuilder_211bf<96, 3, 7>;

pub type BytecodeNodeBuilder_74_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<74, 3, 15, 7>;

pub type BytecodeNodeBuilder_87_3_14_7 = interpreter_BytecodeNodeBuilder_d6385<87, 3, 14, 7>;

pub type BytecodeNodeBuilder_75_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<75, 3, 15, 7>;

pub type BytecodeNodeBuilder_88_3_14_7 = interpreter_BytecodeNodeBuilder_d6385<88, 3, 14, 7>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct interpreter_BytecodeNodeBuilder_3a01d<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES0: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
    const OPERAND_TYPES3: u8,
> {
    pub _empty: u8,
}

pub type BytecodeNodeBuilder_104_2_15_16_13_9 = interpreter_BytecodeNodeBuilder_3a01d<104, 2, 15, 16, 13, 9>;

pub type BytecodeNodeBuilder_116_2_5_16_13 = interpreter_BytecodeNodeBuilder_a3ea9<116, 2, 5, 16, 13>;

pub type BytecodeNodeBuilder_105_2_15_16_13_9 = interpreter_BytecodeNodeBuilder_3a01d<105, 2, 15, 16, 13, 9>;

pub type BytecodeNodeBuilder_106_2_15_15_9 = interpreter_BytecodeNodeBuilder_a3ea9<106, 2, 15, 15, 9>;

pub type BytecodeNodeBuilder_107_2_15_15_15_9 = interpreter_BytecodeNodeBuilder_3a01d<107, 2, 15, 15, 15, 9>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct interpreter_BytecodeNodeBuilder_2ceeb<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
> {
    pub _empty: u8,
}

pub type BytecodeNodeBuilder_108_2_15_15_15_15_9 = interpreter_BytecodeNodeBuilder_2ceeb<108, 2, 15, 15>;

pub type BytecodeNodeBuilder_114_2_4_16_13 = interpreter_BytecodeNodeBuilder_a3ea9<114, 2, 4, 16, 13>;

pub type BytecodeNodeBuilder_115_4_4_16_13_20 = interpreter_BytecodeNodeBuilder_3a01d<115, 4, 4, 16, 13, 20>;

pub type BytecodeNodeBuilder_109_2_15_16_13_9 = interpreter_BytecodeNodeBuilder_3a01d<109, 2, 15, 16, 13, 9>;

pub type BytecodeNodeBuilder_110_2_15_9 = interpreter_BytecodeNodeBuilder_d6385<110, 2, 15, 9>;

pub type BytecodeNodeBuilder_111_2_15_15_9 = interpreter_BytecodeNodeBuilder_a3ea9<111, 2, 15, 15, 9>;

pub type BytecodeNodeBuilder_112_2_15_15_15_9 = interpreter_BytecodeNodeBuilder_3a01d<112, 2, 15, 15, 15, 9>;

pub type BytecodeNodeBuilder_113_2_15_16_13_9 = interpreter_BytecodeNodeBuilder_3a01d<113, 2, 15, 16, 13, 9>;

pub type BytecodeNodeBuilder_141_2_15_1_9 = interpreter_BytecodeNodeBuilder_a3ea9<141, 2, 15, 1, 9>;

pub type BytecodeNodeBuilder_118_3_15_16_13_9 = interpreter_BytecodeNodeBuilder_3a01d<118, 3, 15, 16, 13, 9>;

pub type BytecodeNodeBuilder_120_3_15_9 = interpreter_BytecodeNodeBuilder_d6385<120, 3, 15, 9>;

pub type BytecodeNodeBuilder_119_3_15_16_13_9 = interpreter_BytecodeNodeBuilder_3a01d<119, 3, 15, 16, 13, 9>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct interpreter_BytecodeNodeBuilder_bdea3<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8> {
    pub _empty: u8,
}

pub type BytecodeNodeBuilder_136_2_8_9_1 = interpreter_BytecodeNodeBuilder_a3ea9<136, 2, 8, 9, 1>;

pub type BytecodeNodeBuilder_144_2_8 = interpreter_BytecodeNodeBuilder_211bf<144, 2, 8>;

pub type BytecodeNodeBuilder_145_2_15_8 = interpreter_BytecodeNodeBuilder_d6385<145, 2, 15, 8>;

pub type BytecodeNodeBuilder_143_2_8_9_1 = interpreter_BytecodeNodeBuilder_a3ea9<143, 2, 8, 9, 1>;

pub type BytecodeNodeBuilder_138_2_9 = interpreter_BytecodeNodeBuilder_211bf<138, 2, 9>;

pub type BytecodeNodeBuilder_148_2_8_12 = interpreter_BytecodeNodeBuilder_d6385<148, 2, 8, 12>;

pub type BytecodeNodeBuilder_146_2_8_12 = interpreter_BytecodeNodeBuilder_d6385<146, 2, 8, 12>;

pub type BytecodeNodeBuilder_147_2_8_12 = interpreter_BytecodeNodeBuilder_d6385<147, 2, 8, 12>;

pub type BytecodeNodeBuilder_139_2_8_9_1 = interpreter_BytecodeNodeBuilder_a3ea9<139, 2, 8, 9, 1>;

pub type BytecodeNodeBuilder_135_2_8_9_2 = interpreter_BytecodeNodeBuilder_a3ea9<135, 2, 8, 9, 2>;

pub type BytecodeNodeBuilder_149_2_15_8 = interpreter_BytecodeNodeBuilder_d6385<149, 2, 15, 8>;

pub type BytecodeNodeBuilder_94_3_7 = interpreter_BytecodeNodeBuilder_211bf<94, 3, 7>;

pub type BytecodeNodeBuilder_63_5_15_15_1_9 = interpreter_BytecodeNodeBuilder_3a01d<63, 5, 15, 15, 1, 9>;

pub type BytecodeNodeBuilder_65_1_15_15_1_9 = interpreter_BytecodeNodeBuilder_3a01d<65, 1, 15, 15, 1, 9>;

pub type BytecodeNodeBuilder_60_5_15_8_9 = interpreter_BytecodeNodeBuilder_a3ea9<60, 5, 15, 8, 9>;

pub type BytecodeNodeBuilder_61_5_15_8_9 = interpreter_BytecodeNodeBuilder_a3ea9<61, 5, 15, 8, 9>;

pub type BytecodeNodeBuilder_101_3_15 = interpreter_BytecodeNodeBuilder_211bf<101, 3, 15>;

pub type BytecodeNodeBuilder_100_3_15 = interpreter_BytecodeNodeBuilder_211bf<100, 3, 15>;

pub type BytecodeNodeBuilder_71_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<71, 3, 15, 7>;

pub type BytecodeNodeBuilder_84_3_14_7 = interpreter_BytecodeNodeBuilder_d6385<84, 3, 14, 7>;

pub type BytecodeNodeBuilder_73_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<73, 3, 15, 7>;

pub type BytecodeNodeBuilder_86_3_14_7 = interpreter_BytecodeNodeBuilder_d6385<86, 3, 14, 7>;

pub type BytecodeNodeBuilder_103_0_15_15_20 = interpreter_BytecodeNodeBuilder_a3ea9<103, 0, 15, 15, 20>;

pub type BytecodeNodeBuilder_179_2_15 = interpreter_BytecodeNodeBuilder_211bf<179, 2, 15>;

pub type BytecodeNodeBuilder_181_2_15_15_17_9 = interpreter_BytecodeNodeBuilder_3a01d<181, 2, 15, 15, 17, 9>;

pub type BytecodeNodeBuilder_180_5_21_9 = interpreter_BytecodeNodeBuilder_d6385<180, 5, 21, 9>;

pub type BytecodeNodeBuilder_182_0_22 = interpreter_BytecodeNodeBuilder_211bf<182, 0, 22>;

pub type BytecodeNodeBuilder_183_2_15_15_9 = interpreter_BytecodeNodeBuilder_a3ea9<183, 2, 15, 15, 9>;

pub type BytecodeNodeBuilder_55_3_15_15_15_9 = interpreter_BytecodeNodeBuilder_3a01d<55, 3, 15, 15, 15, 9>;

pub type BytecodeNodeBuilder_195_2_15_9_9 = interpreter_BytecodeNodeBuilder_a3ea9<195, 2, 15, 9, 9>;

pub type BytecodeNodeBuilder_54_3_15_9 = interpreter_BytecodeNodeBuilder_d6385<54, 3, 15, 9>;

pub type BytecodeNodeBuilder_52_2_15_8_9 = interpreter_BytecodeNodeBuilder_a3ea9<52, 2, 15, 8, 9>;

pub type BytecodeNodeBuilder_53_3_15_8_9 = interpreter_BytecodeNodeBuilder_a3ea9<53, 3, 15, 8, 9>;

pub type BytecodeNodeBuilder_56_2_15_10_12_15_9 = interpreter_BytecodeNodeBuilder_2ceeb<56, 2, 10, 12>;

pub type BytecodeNodeBuilder_102_1_18 = interpreter_BytecodeNodeBuilder_211bf<102, 1, 18>;

pub type BytecodeNodeBuilder_142_2_8_9 = interpreter_BytecodeNodeBuilder_d6385<142, 2, 8, 9>;

pub type BytecodeNodeBuilder_93_3_7 = interpreter_BytecodeNodeBuilder_211bf<93, 3, 7>;

pub type BytecodeNodeBuilder_198_0_11 = interpreter_BytecodeNodeBuilder_211bf<198, 0, 11>;

pub type BytecodeNodeBuilder_117_2_3_16_13 = interpreter_BytecodeNodeBuilder_a3ea9<117, 2, 3, 16, 13>;

pub type BytecodeNodeBuilder_154_0_12 = interpreter_BytecodeNodeBuilder_211bf<154, 0, 12>;

pub type BytecodeNodeBuilder_170_1_12 = interpreter_BytecodeNodeBuilder_211bf<170, 1, 12>;

pub type BytecodeNodeBuilder_177_0_12_15_15 = interpreter_BytecodeNodeBuilder_a3ea9<177, 0, 12, 15, 15>;

pub type BytecodeNodeBuilder_176_1_12 = interpreter_BytecodeNodeBuilder_211bf<176, 1, 12>;

pub type BytecodeNodeBuilder_172_1_12 = interpreter_BytecodeNodeBuilder_211bf<172, 1, 12>;

pub type BytecodeNodeBuilder_174_1_12 = interpreter_BytecodeNodeBuilder_211bf<174, 1, 12>;

pub type BytecodeNodeBuilder_171_1_12 = interpreter_BytecodeNodeBuilder_211bf<171, 1, 12>;

pub type BytecodeNodeBuilder_168_1_12 = interpreter_BytecodeNodeBuilder_211bf<168, 1, 12>;

pub type BytecodeNodeBuilder_167_1_12 = interpreter_BytecodeNodeBuilder_211bf<167, 1, 12>;

pub type BytecodeNodeBuilder_169_1_12 = interpreter_BytecodeNodeBuilder_211bf<169, 1, 12>;

pub type BytecodeNodeBuilder_173_1_12 = interpreter_BytecodeNodeBuilder_211bf<173, 1, 12>;

pub type BytecodeNodeBuilder_175_1_12 = interpreter_BytecodeNodeBuilder_211bf<175, 1, 12>;

pub type BytecodeNodeBuilder_153_4_12_14_9 = interpreter_BytecodeNodeBuilder_a3ea9<153, 4, 12, 14, 9>;

pub type BytecodeNodeBuilder_20_2_8 = interpreter_BytecodeNodeBuilder_211bf<20, 2, 8>;

pub type BytecodeNodeBuilder_22_2_15_10_12 = interpreter_BytecodeNodeBuilder_a3ea9<22, 2, 15, 10, 12>;

pub type BytecodeNodeBuilder_21_2_15_10_12 = interpreter_BytecodeNodeBuilder_a3ea9<21, 2, 15, 10, 12>;

pub type BytecodeNodeBuilder_25_2_10 = interpreter_BytecodeNodeBuilder_211bf<25, 2, 10>;

pub type BytecodeNodeBuilder_24_2_10 = interpreter_BytecodeNodeBuilder_211bf<24, 2, 10>;

pub type BytecodeNodeBuilder_36_2_8_9 = interpreter_BytecodeNodeBuilder_d6385<36, 2, 8, 9>;

pub type BytecodeNodeBuilder_37_2_8_9 = interpreter_BytecodeNodeBuilder_d6385<37, 2, 8, 9>;

pub type BytecodeNodeBuilder_23_2_15_10_12 = interpreter_BytecodeNodeBuilder_a3ea9<23, 2, 15, 10, 12>;

pub type BytecodeNodeBuilder_26_2_10 = interpreter_BytecodeNodeBuilder_211bf<26, 2, 10>;

pub type BytecodeNodeBuilder_45_2_8_10_12 = interpreter_BytecodeNodeBuilder_a3ea9<45, 2, 8, 10, 12>;

pub type BytecodeNodeBuilder_49_2_8_10_12 = interpreter_BytecodeNodeBuilder_a3ea9<49, 2, 8, 10, 12>;

pub type BytecodeNodeBuilder_44_2_8_10_12 = interpreter_BytecodeNodeBuilder_a3ea9<44, 2, 8, 10, 12>;

pub type BytecodeNodeBuilder_48_2_8_10_12 = interpreter_BytecodeNodeBuilder_a3ea9<48, 2, 8, 10, 12>;

pub type BytecodeNodeBuilder_46_2_8_9_12 = interpreter_BytecodeNodeBuilder_a3ea9<46, 2, 8, 9, 12>;

pub type BytecodeNodeBuilder_50_2_8_9_12 = interpreter_BytecodeNodeBuilder_a3ea9<50, 2, 8, 9, 12>;

pub type BytecodeNodeBuilder_43_2_8 = interpreter_BytecodeNodeBuilder_211bf<43, 2, 8>;

pub type BytecodeNodeBuilder_47_2_8 = interpreter_BytecodeNodeBuilder_211bf<47, 2, 8>;

pub type BytecodeNodeBuilder_57_2_14_12 = interpreter_BytecodeNodeBuilder_d6385<57, 2, 14, 12>;

pub type BytecodeNodeBuilder_13_2_14 = interpreter_BytecodeNodeBuilder_211bf<13, 2, 14>;

pub type BytecodeNodeBuilder_11_2_15 = interpreter_BytecodeNodeBuilder_211bf<11, 2, 15>;

pub type BytecodeNodeBuilder_72_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<72, 3, 15, 7>;

pub type BytecodeNodeBuilder_85_3_14_7 = interpreter_BytecodeNodeBuilder_d6385<85, 3, 14, 7>;

pub type BytecodeNodeBuilder_28_0_15_18 = interpreter_BytecodeNodeBuilder_d6385<28, 0, 15, 18>;

pub type BytecodeNodeBuilder_70_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<70, 3, 15, 7>;

pub type BytecodeNodeBuilder_83_3_14_7 = interpreter_BytecodeNodeBuilder_d6385<83, 3, 14, 7>;

pub type BytecodeNodeBuilder_95_3_7 = interpreter_BytecodeNodeBuilder_211bf<95, 3, 7>;

pub type BytecodeNodeBuilder_30_0_15 = interpreter_BytecodeNodeBuilder_211bf<30, 0, 15>;

pub type BytecodeNodeBuilder_29_1_18 = interpreter_BytecodeNodeBuilder_211bf<29, 1, 18>;

pub type BytecodeNodeBuilder_194_2_15_19_13 = interpreter_BytecodeNodeBuilder_a3ea9<194, 2, 15, 19, 13>;

pub type BytecodeNodeBuilder_62_5_15_15_9 = interpreter_BytecodeNodeBuilder_a3ea9<62, 5, 15, 15, 9>;

pub type BytecodeNodeBuilder_59_5_15_8_9 = interpreter_BytecodeNodeBuilder_a3ea9<59, 5, 15, 8, 9>;

pub type BytecodeNodeBuilder_67_5_15_10_12_15_9 = interpreter_BytecodeNodeBuilder_2ceeb<67, 5, 10, 12>;

pub type BytecodeNodeBuilder_66_5_8_9 = interpreter_BytecodeNodeBuilder_d6385<66, 5, 8, 9>;

pub type BytecodeNodeBuilder_77_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<77, 3, 15, 7>;

pub type BytecodeNodeBuilder_90_3_14_7 = interpreter_BytecodeNodeBuilder_d6385<90, 3, 14, 7>;

pub type BytecodeNodeBuilder_78_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<78, 3, 15, 7>;

pub type BytecodeNodeBuilder_79_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<79, 3, 15, 7>;

pub type BytecodeNodeBuilder_92_3_14_7 = interpreter_BytecodeNodeBuilder_d6385<92, 3, 14, 7>;

pub type BytecodeNodeBuilder_91_3_14_7 = interpreter_BytecodeNodeBuilder_d6385<91, 3, 14, 7>;

pub type BytecodeNodeBuilder_41_1_15_10_12 = interpreter_BytecodeNodeBuilder_a3ea9<41, 1, 15, 10, 12>;

pub type BytecodeNodeBuilder_39_1_15_10_12 = interpreter_BytecodeNodeBuilder_a3ea9<39, 1, 15, 10, 12>;

pub type BytecodeNodeBuilder_42_1_10 = interpreter_BytecodeNodeBuilder_211bf<42, 1, 10>;

pub type BytecodeNodeBuilder_40_1_10 = interpreter_BytecodeNodeBuilder_211bf<40, 1, 10>;

pub type BytecodeNodeBuilder_38_5_8_9 = interpreter_BytecodeNodeBuilder_d6385<38, 5, 8, 9>;

pub type BytecodeNodeBuilder_64_5_15_15_9 = interpreter_BytecodeNodeBuilder_a3ea9<64, 5, 15, 15, 9>;

pub type BytecodeNodeBuilder_51_3_8_1 = interpreter_BytecodeNodeBuilder_d6385<51, 3, 8, 1>;

pub type BytecodeNodeBuilder_58_1_14_12 = interpreter_BytecodeNodeBuilder_d6385<58, 1, 14, 12>;

pub type BytecodeNodeBuilder_69_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<69, 3, 15, 7>;

pub type BytecodeNodeBuilder_82_3_14_7 = interpreter_BytecodeNodeBuilder_d6385<82, 3, 14, 7>;

pub type BytecodeNodeBuilder_193_1_15_16_13_12 = interpreter_BytecodeNodeBuilder_3a01d<193, 1, 15, 16, 13, 12>;

pub type BytecodeNodeBuilder_192_0_15_8_12 = interpreter_BytecodeNodeBuilder_a3ea9<192, 0, 15, 8, 12>;

pub type BytecodeNodeBuilder_178_1_8_12_14 = interpreter_BytecodeNodeBuilder_a3ea9<178, 1, 8, 12, 14>;

pub type BytecodeNodeBuilder_121_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<121, 3, 15, 7>;

pub type BytecodeNodeBuilder_122_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<122, 3, 15, 7>;

pub type BytecodeNodeBuilder_124_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<124, 3, 15, 7>;

pub type BytecodeNodeBuilder_126_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<126, 3, 15, 7>;

pub type BytecodeNodeBuilder_128_3_15_9 = interpreter_BytecodeNodeBuilder_d6385<128, 3, 15, 9>;

pub type BytecodeNodeBuilder_127_3_15_9 = interpreter_BytecodeNodeBuilder_d6385<127, 3, 15, 9>;

pub type BytecodeNodeBuilder_123_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<123, 3, 15, 7>;

pub type BytecodeNodeBuilder_125_3_15_7 = interpreter_BytecodeNodeBuilder_d6385<125, 3, 15, 7>;

pub type BytecodeNodeBuilder_31_3_15 = interpreter_BytecodeNodeBuilder_211bf<31, 3, 15>;

pub type BytecodeNodeBuilder_35_3_1 = interpreter_BytecodeNodeBuilder_211bf<35, 3, 1>;

pub type BytecodeNodeBuilder_191_0_15 = interpreter_BytecodeNodeBuilder_211bf<191, 0, 15>;

pub type BytecodeNodeBuilder_188_1_8 = interpreter_BytecodeNodeBuilder_211bf<188, 1, 8>;

pub type BytecodeNodeBuilder_130_3_9 = interpreter_BytecodeNodeBuilder_211bf<130, 3, 9>;

pub type BytecodeNodeBuilder_131_3_9 = interpreter_BytecodeNodeBuilder_211bf<131, 3, 9>;

pub type BytecodeNodeBuilder_132_1_18 = interpreter_BytecodeNodeBuilder_211bf<132, 1, 18>;

pub type BytecodeNodeBuilder_99_3_9 = interpreter_BytecodeNodeBuilder_211bf<99, 3, 9>;

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8, const OPERAND_TYPES0: u8>
    interpreter_BytecodeNodeBuilder_211bf<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES0>
{
    #[inline(always)]
    pub unsafe fn Make<const N: u8>(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_157::<BYTECODE, OPERAND_TYPES0>(
                &raw mut t_1,
                UnsignedOperandHelper::<N>::Convert(builder, operands),
            )
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8, const OPERAND_TYPES1: u8>
    interpreter_BytecodeNodeBuilder_d6385<BYTECODE, IMPLICIT_REGISTER_USE, 15, OPERAND_TYPES1>
{
    #[inline(always)]
    pub unsafe fn Make_BytecodeArrayBuilder_ptr_Register_i32_362<const N: u8>(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_167::<BYTECODE, 15, OPERAND_TYPES1>(
                &raw mut t_1,
                OperandHelper_15::Convert(builder, operands),
                UnsignedOperandHelper::<N>::Convert(builder, operands_3),
            )
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8, const OPERAND_TYPES1: u8>
    interpreter_BytecodeNodeBuilder_d6385<BYTECODE, IMPLICIT_REGISTER_USE, 14, OPERAND_TYPES1>
{
    #[inline(always)]
    pub unsafe fn Make<const N: u8>(
        builder: *mut BytecodeArrayBuilder,
        operands: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_167::<BYTECODE, 14, OPERAND_TYPES1>(
                &raw mut t_1,
                OperandHelper_14::Convert(builder, operands),
                UnsignedOperandHelper::<N>::Convert(builder, operands_3),
            )
        }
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
        BytecodeArrayBuilder::PrepareToOutputBytecode::<80, 3>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 80);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_180::<80, 15, 9, 1>(
                &raw mut t_1,
                OperandHelper_15::Convert(builder, operands),
                UnsignedOperandHelper::<2>::Convert(builder, operands_3),
                UnsignedOperandHelper::<3>::Convert(builder, operands_4 as i32),
            )
        }
    }
}

impl BytecodeNodeBuilder_196_5_19_13 {
    #[inline(always)]
    pub unsafe fn interpreter_Make_RegisterList_i32_BytecodeArrayBuilder_ptr_RegisterList_i32_362_167d1(
        builder: *mut BytecodeArrayBuilder,
        operands: RegisterList,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<196, 5>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 196);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_167::<196, 19, 13>(
                &raw mut t_1,
                OperandHelper_19::Convert(builder, operands),
                UnsignedOperandHelper::<2>::Convert(builder, operands_3),
            )
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8, const OPERAND_TYPES3: u8>
    interpreter_BytecodeNodeBuilder_3a01d<BYTECODE, IMPLICIT_REGISTER_USE, 15, 16, 13, OPERAND_TYPES3>
{
    #[inline(always)]
    pub unsafe fn Make_RegisterList(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: RegisterList,
        operands_4: i32,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_u32_197::<BYTECODE, 15, 16, 13, OPERAND_TYPES3>(
                &raw mut t_1,
                OperandHelper_15::Convert(builder, operands),
                OperandHelper_16::Convert(builder, operands_3),
                UnsignedOperandHelper::<2>::Convert(builder, operands_4),
                UnsignedOperandHelper::<2>::Convert(builder, operands_5),
            )
        }
    }
}

impl<const BYTECODE: u8, const OPERAND_TYPES0: u8>
    interpreter_BytecodeNodeBuilder_a3ea9<BYTECODE, 2, OPERAND_TYPES0, 16, 13>
{
    #[inline(always)]
    pub unsafe fn Make_i32<const N: u8>(
        builder: *mut BytecodeArrayBuilder,
        operands: i32,
        operands_3: RegisterList,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, 2>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_180::<BYTECODE, OPERAND_TYPES0, 16, 13>(
                &raw mut t_1,
                UnsignedOperandHelper::<N>::Convert(builder, operands),
                OperandHelper_16::Convert(builder, operands_3),
                UnsignedOperandHelper::<2>::Convert(builder, operands_4),
            )
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8>
    interpreter_BytecodeNodeBuilder_a3ea9<BYTECODE, IMPLICIT_REGISTER_USE, 15, 15, 9>
{
    #[inline(always)]
    pub unsafe fn Make_BytecodeArrayBuilder_ptr_Register_Register_i32_(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_180::<BYTECODE, 15, 15, 9>(
                &raw mut t_1,
                OperandHelper_15::Convert(builder, operands),
                OperandHelper_15::Convert(builder, operands_3),
                UnsignedOperandHelper::<2>::Convert(builder, operands_4),
            )
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8>
    interpreter_BytecodeNodeBuilder_3a01d<BYTECODE, IMPLICIT_REGISTER_USE, 15, 15, 15, 9>
{
    #[inline(always)]
    pub unsafe fn Make_Register(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
        operands_4: Register,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_u32_197::<BYTECODE, 15, 15, 15, 9>(
                &raw mut t_1,
                OperandHelper_15::Convert(builder, operands),
                OperandHelper_15::Convert(builder, operands_3),
                OperandHelper_15::Convert(builder, operands_4),
                UnsignedOperandHelper::<2>::Convert(builder, operands_5),
            )
        }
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
        BytecodeArrayBuilder::PrepareToOutputBytecode::<108, 2>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 108);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_u32_u32_217::<108, 15, 15>(
                &raw mut t_1,
                OperandHelper_15::Convert(builder, operands),
                OperandHelper_15::Convert(builder, operands_3),
                OperandHelper_15::Convert(builder, operands_4),
                OperandHelper_15::Convert(builder, operands_5),
                UnsignedOperandHelper::<2>::Convert(builder, operands_6),
            )
        }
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
        BytecodeArrayBuilder::PrepareToOutputBytecode::<115, 4>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 115);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_u32_197::<115, 4, 16, 13, 20>(
                &raw mut t_1,
                UnsignedOperandHelper::<4>::Convert(builder, operands as i32),
                OperandHelper_16::Convert(builder, operands_3),
                UnsignedOperandHelper::<2>::Convert(builder, operands_4),
                OperandHelper_20::Convert(builder, operands_5),
            )
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8, const OPERAND_TYPES1: u8, const OPERAND_TYPES2: u8>
    interpreter_BytecodeNodeBuilder_a3ea9<BYTECODE, IMPLICIT_REGISTER_USE, 15, OPERAND_TYPES1, OPERAND_TYPES2>
{
    #[inline(always)]
    pub unsafe fn Make_BytecodeArrayBuilder_ptr_Register_i32_i32_362<const N: u8>(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_180::<BYTECODE, 15, OPERAND_TYPES1, OPERAND_TYPES2>(
                &raw mut t_1,
                OperandHelper_15::Convert(builder, operands),
                UnsignedOperandHelper::<N>::Convert(builder, operands_3),
                UnsignedOperandHelper::<2>::Convert(builder, operands_4),
            )
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8>
    interpreter_BytecodeNodeBuilder_bdea3<BYTECODE, IMPLICIT_REGISTER_USE>
{
    #[inline(always)]
    pub unsafe fn Make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create::<BYTECODE>(&raw mut t_1)
        }
    }
}

impl<const BYTECODE: u8, const OPERAND_TYPES1: u8, const OPERAND_TYPES2: u8>
    interpreter_BytecodeNodeBuilder_a3ea9<BYTECODE, 2, 8, OPERAND_TYPES1, OPERAND_TYPES2>
{
    #[inline(always)]
    pub unsafe fn Make<const N: u8>(
        builder: *mut BytecodeArrayBuilder,
        operands: usize,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, 2>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_180::<BYTECODE, 8, OPERAND_TYPES1, OPERAND_TYPES2>(
                &raw mut t_1,
                UnsignedOperandHelper::<2>::Convert_usize(builder, operands),
                UnsignedOperandHelper::<2>::Convert(builder, operands_3),
                UnsignedOperandHelper::<N>::Convert(builder, operands_4),
            )
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8>
    interpreter_BytecodeNodeBuilder_211bf<BYTECODE, IMPLICIT_REGISTER_USE, 8>
{
    #[inline(always)]
    pub unsafe fn Make_usize(builder: *mut BytecodeArrayBuilder, operands: usize) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_157::<BYTECODE, 8>(
                &raw mut t_1,
                UnsignedOperandHelper::<2>::Convert_usize(builder, operands),
            )
        }
    }
}

impl<const BYTECODE: u8> interpreter_BytecodeNodeBuilder_d6385<BYTECODE, 2, 15, 8> {
    #[inline(always)]
    pub unsafe fn Make_BytecodeArrayBuilder_ptr_Register_usize_362(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: usize,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, 2>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_167::<BYTECODE, 15, 8>(
                &raw mut t_1,
                OperandHelper_15::Convert(builder, operands),
                UnsignedOperandHelper::<2>::Convert_usize(builder, operands_3),
            )
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8, const OPERAND_TYPES1: u8>
    interpreter_BytecodeNodeBuilder_d6385<BYTECODE, IMPLICIT_REGISTER_USE, 8, OPERAND_TYPES1>
{
    #[inline(always)]
    pub unsafe fn Make_usize(builder: *mut BytecodeArrayBuilder, operands: usize, operands_3: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_167::<BYTECODE, 8, OPERAND_TYPES1>(
                &raw mut t_1,
                UnsignedOperandHelper::<2>::Convert_usize(builder, operands),
                UnsignedOperandHelper::<2>::Convert(builder, operands_3),
            )
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8>
    interpreter_BytecodeNodeBuilder_3a01d<BYTECODE, IMPLICIT_REGISTER_USE, 15, 15, 1, 9>
{
    #[inline(always)]
    pub unsafe fn Make(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
        operands_4: Flags<i32>,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_u32_197::<BYTECODE, 15, 15, 1, 9>(
                &raw mut t_1,
                OperandHelper_15::Convert(builder, operands),
                OperandHelper_15::Convert(builder, operands_3),
                UnsignedOperandHelper::<3>::Convert(builder, operands_4.to_i32()),
                UnsignedOperandHelper::<2>::Convert(builder, operands_5),
            )
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8, const OPERAND_TYPES2: u8>
    interpreter_BytecodeNodeBuilder_a3ea9<BYTECODE, IMPLICIT_REGISTER_USE, 15, 8, OPERAND_TYPES2>
{
    #[inline(always)]
    pub unsafe fn Make_BytecodeArrayBuilder_ptr_Register_usize_i32_362(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: usize,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_180::<BYTECODE, 15, 8, OPERAND_TYPES2>(
                &raw mut t_1,
                OperandHelper_15::Convert(builder, operands),
                UnsignedOperandHelper::<2>::Convert_usize(builder, operands_3),
                UnsignedOperandHelper::<2>::Convert(builder, operands_4),
            )
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8>
    interpreter_BytecodeNodeBuilder_211bf<BYTECODE, IMPLICIT_REGISTER_USE, 15>
{
    #[inline(always)]
    pub unsafe fn interpreter_Make_BytecodeArrayBuilder_ptr_Register_362_5fe89(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_157::<BYTECODE, 15>(
                &raw mut t_1,
                OperandHelper_15::Convert(builder, operands),
            )
        }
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
        BytecodeArrayBuilder::PrepareToOutputBytecode::<103, 0>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 103);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_180::<103, 15, 15, 20>(
                &raw mut t_1,
                OperandHelper_15::Convert(builder, operands),
                OperandHelper_15::Convert(builder, operands_3),
                OperandHelper_20::Convert(builder, operands_4),
            )
        }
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
        BytecodeArrayBuilder::PrepareToOutputBytecode::<181, 2>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 181);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_u32_197::<181, 15, 15, 17, 9>(
                &raw mut t_1,
                OperandHelper_15::Convert(builder, operands),
                OperandHelper_15::Convert(builder, operands_3),
                OperandHelper_17::Convert(builder, operands_4),
                UnsignedOperandHelper::<2>::Convert(builder, operands_5),
            )
        }
    }
}

impl BytecodeNodeBuilder_180_5_21_9 {
    #[inline(always)]
    pub unsafe fn interpreter_Make_RegisterList_i32_BytecodeArrayBuilder_ptr_RegisterList_i32_362_7b617(
        builder: *mut BytecodeArrayBuilder,
        operands: RegisterList,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<180, 5>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 180);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_167::<180, 21, 9>(
                &raw mut t_1,
                OperandHelper_21::Convert(builder, operands),
                UnsignedOperandHelper::<2>::Convert(builder, operands_3),
            )
        }
    }
}

impl BytecodeNodeBuilder_182_0_22 {
    #[inline(always)]
    pub unsafe fn Make_Register_BytecodeArrayBuilder_ptr_Register_362(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<182, 0>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 182);
            BytecodeNode::Create_BytecodeSourceInfo_u32_157::<182, 22>(
                &raw mut t_1,
                OperandHelper_22::Convert(builder, operands),
            )
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8>
    interpreter_BytecodeNodeBuilder_2ceeb<BYTECODE, IMPLICIT_REGISTER_USE, 10, 12>
{
    #[inline(always)]
    pub unsafe fn Make(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: i32,
        operands_4: i32,
        operands_5: Register,
        operands_6: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_u32_u32_217::<BYTECODE, 10, 12>(
                &raw mut t_1,
                OperandHelper_15::Convert(builder, operands),
                UnsignedOperandHelper::<2>::Convert(builder, operands_3),
                UnsignedOperandHelper::<2>::Convert(builder, operands_4),
                OperandHelper_15::Convert(builder, operands_5),
                UnsignedOperandHelper::<2>::Convert(builder, operands_6),
            )
        }
    }
}

impl<const BYTECODE: u8> interpreter_BytecodeNodeBuilder_211bf<BYTECODE, 1, 18> {
    #[inline(always)]
    pub unsafe fn interpreter_Make_BytecodeArrayBuilder_ptr_Register_362_be195(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<BYTECODE, 1>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, BYTECODE);
            BytecodeNode::Create_BytecodeSourceInfo_u32_157::<BYTECODE, 18>(
                &raw mut t_1,
                OperandHelper_18::Convert(builder, operands),
            )
        }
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
        BytecodeArrayBuilder::PrepareToOutputBytecode::<177, 0>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 177);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_180::<177, 12, 15, 15>(
                &raw mut t_1,
                UnsignedOperandHelper::<2>::Convert(builder, operands),
                OperandHelper_15::Convert(builder, operands_3),
                OperandHelper_15::Convert(builder, operands_4),
            )
        }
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
        BytecodeArrayBuilder::PrepareToOutputBytecode::<153, 4>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 153);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_180::<153, 12, 14, 9>(
                &raw mut t_1,
                UnsignedOperandHelper::<2>::Convert(builder, operands),
                OperandHelper_14::Convert(builder, operands_3),
                UnsignedOperandHelper::<2>::Convert(builder, operands_4),
            )
        }
    }
}

impl BytecodeNodeBuilder_13_2_14 {
    #[inline(always)]
    pub unsafe fn Make_i32(builder: *mut BytecodeArrayBuilder, operands: i32) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<13, 2>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 13);
            BytecodeNode::Create_BytecodeSourceInfo_u32_157::<13, 14>(
                &raw mut t_1,
                OperandHelper_14::Convert(builder, operands),
            )
        }
    }
}

impl BytecodeNodeBuilder_28_0_15_18 {
    #[inline(always)]
    pub unsafe fn Make_Register_Register(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_3: Register,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<28, 0>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 28);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_167::<28, 15, 18>(
                &raw mut t_1,
                OperandHelper_15::Convert(builder, operands),
                OperandHelper_18::Convert(builder, operands_3),
            )
        }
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
        BytecodeArrayBuilder::PrepareToOutputBytecode::<194, 2>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 194);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_180::<194, 15, 19, 13>(
                &raw mut t_1,
                OperandHelper_15::Convert(builder, operands),
                OperandHelper_19::Convert(builder, operands_3),
                UnsignedOperandHelper::<2>::Convert(builder, operands_4),
            )
        }
    }
}

impl BytecodeNodeBuilder_66_5_8_9 {
    #[inline(always)]
    pub unsafe fn Make_usize_usize(
        builder: *mut BytecodeArrayBuilder,
        operands: usize,
        operands_3: usize,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<66, 5>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 66);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_167::<66, 8, 9>(
                &raw mut t_1,
                UnsignedOperandHelper::<2>::Convert_usize(builder, operands),
                UnsignedOperandHelper::<2>::Convert_usize(builder, operands_3),
            )
        }
    }
}

impl BytecodeNodeBuilder_51_3_8_1 {
    #[inline(always)]
    pub unsafe fn Make_usize_u8(builder: *mut BytecodeArrayBuilder, operands: usize, operands_3: u8) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<51, 3>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 51);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_167::<51, 8, 1>(
                &raw mut t_1,
                UnsignedOperandHelper::<2>::Convert_usize(builder, operands),
                UnsignedOperandHelper::<3>::Convert(builder, operands_3 as i32),
            )
        }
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
        BytecodeArrayBuilder::PrepareToOutputBytecode::<178, 1>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 178);
            BytecodeNode::Create_BytecodeSourceInfo_u32_u32_u32_180::<178, 8, 12, 14>(
                &raw mut t_1,
                UnsignedOperandHelper::<2>::Convert_usize(builder, operands),
                UnsignedOperandHelper::<2>::Convert(builder, operands_3),
                OperandHelper_14::Convert(builder, operands_4),
            )
        }
    }
}

impl BytecodeNodeBuilder_35_3_1 {
    #[inline(always)]
    pub unsafe fn Make_u8(builder: *mut BytecodeArrayBuilder, operands: u8) -> BytecodeNode {
        BytecodeArrayBuilder::PrepareToOutputBytecode::<35, 3>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::kReg, OperandType::kImm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::kReg>::Convert(builder, reg),
        //    OperandHelper<OperandType::kImm>::Convert(builder, immediate),
        {
            let mut t_1 = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::CurrentSourcePosition(&raw mut t_1, builder, 35);
            BytecodeNode::Create_BytecodeSourceInfo_u32_157::<35, 1>(
                &raw mut t_1,
                UnsignedOperandHelper::<3>::Convert(builder, operands as i32),
            )
        }
    }
}

impl BytecodeArrayBuilder {
    #[inline(always)]
    pub unsafe fn CreateAbortNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_199_0_6::Make::<3>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateAddNode_Register_i32(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_68_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateAddSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_81_3_14_7::Make::<3>(this, operands, operands_2)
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
        BytecodeNodeBuilder_196_5_19_13::interpreter_Make_RegisterList_i32_BytecodeArrayBuilder_ptr_RegisterList_i32_362_167d1(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateBitwiseAndNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_76_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateBitwiseAndSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_89_3_14_7::Make::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateBitwiseNotNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_96_3_7::Make::<3>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateBitwiseOrNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_74_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateBitwiseOrSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_87_3_14_7::Make::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateBitwiseXorNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_75_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateBitwiseXorSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_88_3_14_7::Make::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateCallAnyReceiverNode_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_104_2_15_16_13_9::Make_RegisterList(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn CreateCallJSRuntimeNode_i32_RegisterList_i32(
        this: *mut Self,
        operands: i32,
        operands_2: RegisterList,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_116_2_5_16_13::Make_i32::<3>(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateCallProperty0Node_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_106_2_15_15_9::Make_BytecodeArrayBuilder_ptr_Register_Register_i32_(
            this, operands, operands_2, operands_3,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateCallProperty1Node_Register_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_107_2_15_15_15_9::Make_Register(this, operands, operands_2, operands_3, operands_4)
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
        BytecodeNodeBuilder_105_2_15_16_13_9::Make_RegisterList(this, operands, operands_2, operands_3, operands_4)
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
        BytecodeNodeBuilder_114_2_4_16_13::Make_i32::<4>(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateCallUndefinedReceiver0Node_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_110_2_15_9::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<2>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateCallUndefinedReceiver1Node_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_111_2_15_15_9::Make_BytecodeArrayBuilder_ptr_Register_Register_i32_(
            this, operands, operands_2, operands_3,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateCallUndefinedReceiver2Node_Register_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_112_2_15_15_15_9::Make_Register(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn CreateCallUndefinedReceiverNode_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_109_2_15_16_13_9::Make_RegisterList(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn CreateCallWithSpreadNode_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_113_2_15_16_13_9::Make_RegisterList(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn CreateCloneObjectNode_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_141_2_15_1_9::Make_BytecodeArrayBuilder_ptr_Register_i32_i32_362::<3>(
            this, operands, operands_2, operands_3,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateConstructForwardAllArgsNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_120_3_15_9::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<2>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateConstructNode_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_118_3_15_16_13_9::Make_RegisterList(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn CreateConstructWithSpreadNode_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_119_3_15_16_13_9::Make_RegisterList(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateArrayFromIterableNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<137, 3>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateArrayLiteralNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_136_2_8_9_1::Make::<3>(this, operands, operands_2, operands_3)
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
        BytecodeNodeBuilder_145_2_15_8::Make_BytecodeArrayBuilder_ptr_Register_usize_362(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateClosureNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_143_2_8_9_1::Make::<3>(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateEmptyArrayLiteralNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_138_2_9::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateEmptyObjectLiteralNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<140, 2>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateEvalContextNode_usize_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_148_2_8_12::Make_usize(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateFunctionContextNode_usize_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_146_2_8_12::Make_usize(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateFunctionContextWithCellsNode_usize_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_147_2_8_12::Make_usize(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateMappedArgumentsNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<150, 2>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateObjectLiteralNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_139_2_8_9_1::Make::<3>(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateRegExpLiteralNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_135_2_8_9_2::Make::<4>(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateRestParameterNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<152, 2>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateUnmappedArgumentsNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<151, 2>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateCreateWithContextNode_Register_usize(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_149_2_15_8::Make_BytecodeArrayBuilder_ptr_Register_usize_362(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateDebuggerNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<197, 4>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateDecNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_94_3_7::Make::<3>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateDefineKeyedOwnPropertyInLiteralNode_Register_b2d3(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Flags<i32>,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_65_1_15_15_1_9::Make(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn CreateDefineKeyedOwnPropertyNode_Register_bd56(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Flags<i32>,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_63_5_15_15_1_9::Make(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn CreateDefineNamedOwnPropertyInLiteralNode_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_61_5_15_8_9::Make_BytecodeArrayBuilder_ptr_Register_usize_i32_362(
            this, operands, operands_2, operands_3,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateDefineNamedOwnPropertyNode_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_60_5_15_8_9::Make_BytecodeArrayBuilder_ptr_Register_usize_i32_362(
            this, operands, operands_2, operands_3,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateDeletePropertySloppyNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_101_3_15::interpreter_Make_BytecodeArrayBuilder_ptr_Register_362_5fe89(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateDeletePropertyStrictNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_100_3_15::interpreter_Make_BytecodeArrayBuilder_ptr_Register_362_5fe89(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateDivNode_Register_i32(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_71_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateDivSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_84_3_14_7::Make::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateExpNode_Register_i32(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_73_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateExpSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_86_3_14_7::Make::<3>(this, operands, operands_2)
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
        BytecodeNodeBuilder_179_2_15::interpreter_Make_BytecodeArrayBuilder_ptr_Register_362_5fe89(this, operands)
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
        BytecodeNodeBuilder_180_5_21_9::interpreter_Make_RegisterList_i32_BytecodeArrayBuilder_ptr_RegisterList_i32_362_7b617(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateForInStepNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_182_0_22::Make_Register_BytecodeArrayBuilder_ptr_Register_362(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateForOfNextNode_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_183_2_15_15_9::Make_BytecodeArrayBuilder_ptr_Register_Register_i32_(
            this, operands, operands_2, operands_3,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateGetEnumeratedKeyedPropertyNode_Register_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_55_3_15_15_15_9::Make_Register(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn CreateGetIteratorNode_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_195_2_15_9_9::Make_BytecodeArrayBuilder_ptr_Register_i32_i32_362::<2>(
            this, operands, operands_2, operands_3,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateGetKeyedPropertyNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_54_3_15_9::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<2>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateGetNamedPropertyFromSuperNode_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_53_3_15_8_9::Make_BytecodeArrayBuilder_ptr_Register_usize_i32_362(
            this, operands, operands_2, operands_3,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateGetNamedPropertyNode_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_52_2_15_8_9::Make_BytecodeArrayBuilder_ptr_Register_usize_i32_362(
            this, operands, operands_2, operands_3,
        )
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
        BytecodeNodeBuilder_56_2_15_10_12_15_9::Make(this, operands, operands_2, operands_3, operands_4, operands_5)
    }

    #[inline(always)]
    pub unsafe fn CreateGetSuperConstructorNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_102_1_18::interpreter_Make_BytecodeArrayBuilder_ptr_Register_362_be195(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateGetTemplateObjectNode_usize_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_142_2_8_9::Make_usize(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateIncBlockCounterNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_198_0_11::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateIncNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_93_3_7::Make::<3>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateInvokeIntrinsicNode_i32_RegisterList_i32(
        this: *mut Self,
        operands: i32,
        operands_2: RegisterList,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_117_2_3_16_13::Make_i32::<3>(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfFalseNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_170_1_12::Make::<2>(this, operands)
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
        BytecodeNodeBuilder_176_1_12::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfNotNullNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_172_1_12::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfNotUndefinedNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_174_1_12::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfNullNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_171_1_12::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfToBooleanFalseNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_168_1_12::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfToBooleanTrueNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_167_1_12::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfTrueNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_169_1_12::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfUndefinedNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_173_1_12::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateJumpIfUndefinedOrNullNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_175_1_12::Make::<2>(this, operands)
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
        BytecodeNodeBuilder_154_0_12::Make::<2>(this, operands)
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
        BytecodeNodeBuilder_21_2_15_10_12::Make_BytecodeArrayBuilder_ptr_Register_i32_i32_362::<2>(
            this, operands, operands_2, operands_3,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateLdaContextSlotNode_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_22_2_15_10_12::Make_BytecodeArrayBuilder_ptr_Register_i32_i32_362::<2>(
            this, operands, operands_2, operands_3,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateLdaCurrentContextSlotNoCellNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_24_2_10::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaCurrentContextSlotNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_25_2_10::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaFalseNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<19, 2>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaGlobalInsideTypeofNode_usize_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_37_2_8_9::Make_usize(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaGlobalNode_usize_i32(this: *mut Self, operands: usize, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_36_2_8_9::Make_usize(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaImmutableContextSlotNode_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_23_2_15_10_12::Make_BytecodeArrayBuilder_ptr_Register_i32_i32_362::<2>(
            this, operands, operands_2, operands_3,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateLdaImmutableCurrentContextSlotNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_26_2_10::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaLookupContextSlotInsideTypeofNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_49_2_8_10_12::Make::<2>(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaLookupContextSlotNoCellInsideTypeofNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_48_2_8_10_12::Make::<2>(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaLookupContextSlotNoCellNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_44_2_8_10_12::Make::<2>(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaLookupContextSlotNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_45_2_8_10_12::Make::<2>(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaLookupGlobalSlotInsideTypeofNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_50_2_8_9_12::Make::<2>(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaLookupGlobalSlotNode_usize_i32_i32(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_46_2_8_9_12::Make::<2>(this, operands, operands_2, operands_3)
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
        BytecodeNodeBuilder_57_2_14_12::Make::<2>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaNullNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<15, 2>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaSmiNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_13_2_14::Make_i32(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaTdzHoleNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<17, 2>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaTheHoleNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<16, 2>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaTrueNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<18, 2>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaUndefinedNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<14, 2>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateLdaZeroNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<12, 2>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateLdarNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_11_2_15::interpreter_Make_BytecodeArrayBuilder_ptr_Register_362_5fe89(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateLogicalNotNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<98, 3>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateModNode_Register_i32(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_72_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateModSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_85_3_14_7::Make::<3>(this, operands, operands_2)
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
        BytecodeNodeBuilder_70_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateMulSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_83_3_14_7::Make::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateNegateNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_95_3_7::Make::<3>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreatePopContextNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_30_0_15::interpreter_Make_BytecodeArrayBuilder_ptr_Register_362_5fe89(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreatePushContextNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_29_1_18::interpreter_Make_BytecodeArrayBuilder_ptr_Register_362_be195(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateReThrowNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<186, 1>::Make(this)
    }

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
    pub unsafe fn CreateReturnNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<187, 1>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateSetKeyedPropertyNode_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_62_5_15_15_9::Make_BytecodeArrayBuilder_ptr_Register_Register_i32_(
            this, operands, operands_2, operands_3,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateSetNamedPropertyNode_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_59_5_15_8_9::Make_BytecodeArrayBuilder_ptr_Register_usize_i32_362(
            this, operands, operands_2, operands_3,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateSetPendingMessageNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<184, 3>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateSetPrivateFieldNode_Register_i32_i32_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
        operands_4: Register,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_67_5_15_10_12_15_9::Make(this, operands, operands_2, operands_3, operands_4, operands_5)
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
        BytecodeNodeBuilder_77_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateShiftLeftSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_90_3_14_7::Make::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateShiftRightLogicalNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_79_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateShiftRightLogicalSmiNode_i32_i32(
        this: *mut Self,
        operands: i32,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_92_3_14_7::Make::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateShiftRightNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_78_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateShiftRightSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_91_3_14_7::Make::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateStaContextSlotNoCellNode_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_39_1_15_10_12::Make_BytecodeArrayBuilder_ptr_Register_i32_i32_362::<2>(
            this, operands, operands_2, operands_3,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateStaContextSlotNode_Register_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_41_1_15_10_12::Make_BytecodeArrayBuilder_ptr_Register_i32_i32_362::<2>(
            this, operands, operands_2, operands_3,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateStaCurrentContextSlotNoCellNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_40_1_10::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateStaCurrentContextSlotNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_42_1_10::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateStaGlobalNode_usize_i32(this: *mut Self, operands: usize, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_38_5_8_9::Make_usize(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateStaInArrayLiteralNode_Register_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_64_5_15_15_9::Make_BytecodeArrayBuilder_ptr_Register_Register_i32_(
            this, operands, operands_2, operands_3,
        )
    }

    #[inline(always)]
    pub unsafe fn CreateStaLookupSlotNode_usize_u8(this: *mut Self, operands: usize, operands_2: u8) -> BytecodeNode {
        BytecodeNodeBuilder_51_3_8_1::Make_usize_u8(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateStaModuleVariableNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_58_1_14_12::Make::<2>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateSubNode_Register_i32(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_69_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateSubSmiNode_i32_i32(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_82_3_14_7::Make::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateSuspendGeneratorNode_Register_RegisterList_i32_i32(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_193_1_15_16_13_12::Make_RegisterList(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn CreateSwitchOnGeneratorStateNode_Register_usize_i32(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_192_0_15_8_12::Make_BytecodeArrayBuilder_ptr_Register_usize_i32_362(
            this, operands, operands_2, operands_3,
        )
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
        BytecodeNodeBuilder_121_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateTestEqualStrictNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_122_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateTestGreaterThanNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_124_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateTestGreaterThanOrEqualNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_126_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateTestInNode_Register_i32(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder_128_3_15_9::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<2>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateTestInstanceOfNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_127_3_15_9::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<2>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateTestLessThanNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_123_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateTestLessThanOrEqualNode_Register_i32(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder_125_3_15_7::Make_BytecodeArrayBuilder_ptr_Register_i32_362::<3>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn CreateTestNullNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<33, 3>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateTestReferenceEqualNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_31_3_15::interpreter_Make_BytecodeArrayBuilder_ptr_Register_362_5fe89(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateTestTypeOfNode_u8(this: *mut Self, operands: u8) -> BytecodeNode {
        BytecodeNodeBuilder_35_3_1::Make_u8(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateTestUndefinedNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<34, 3>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateTestUndetectableNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<32, 3>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateThrowIfNotSuperConstructorNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_191_0_15::interpreter_Make_BytecodeArrayBuilder_ptr_Register_362_5fe89(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateThrowNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<185, 1>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateThrowReferenceErrorIfTdzHoleNode_usize(this: *mut Self, operands: usize) -> BytecodeNode {
        BytecodeNodeBuilder_188_1_8::Make_usize(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateThrowSuperAlreadyCalledIfNotTdzHoleNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<190, 1>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateThrowSuperNotCalledIfTdzHoleNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<189, 1>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateToBooleanLogicalNotNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<97, 3>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateToBooleanNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<134, 3>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateToNameNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<129, 3>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateToNumberNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_130_3_9::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateToNumericNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_131_3_9::Make::<2>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateToObjectNode_Register(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder_132_1_18::interpreter_Make_BytecodeArrayBuilder_ptr_Register_362_be195(this, operands)
    }

    #[inline(always)]
    pub unsafe fn CreateToStringNode(this: *mut Self) -> BytecodeNode {
        interpreter_BytecodeNodeBuilder_bdea3::<133, 3>::Make(this)
    }

    #[inline(always)]
    pub unsafe fn CreateTypeOfNode_i32(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder_99_3_9::Make::<2>(this, operands)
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
        operands_3: Flags<i32>,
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
        operands_3: Flags<i32>,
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

    /// Operators (register holds the lhs value, accumulator holds the rhs value).
    /// Type feedback will be recorded in the |feedback_slot|
    pub unsafe fn BinaryOperation(this: *mut Self, op: Token_Value, reg: Register, feedback_slot: i32) -> *mut Self {
        // feedback is embedded into bytecode array for binary operations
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

    /// Same as above, but lhs in the accumulator and rhs in |literal|.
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

    /// Unary and Count Operators (value stored in accumulator).
    /// Type feedback will be recorded in the |feedback_slot|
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

    /// Unary Operators.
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

    /// Expects a heap object in the accumulator. Returns its super constructor in
    /// the register |out| if it passes the IsConstructor test. Otherwise, it
    /// throws a TypeError exception.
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

    /// Tests.
    pub unsafe fn CompareOperation(this: *mut Self, op: Token_Value, reg: Register, feedback_slot: i32) -> *mut Self {
        match op {
            Token::kEq => {
                Self::OutputTestEqual_Register_i32(this, reg, kUninitializedEmbeddedFeedback);
            }
            Token::kEqStrict => {
                // feedback is embedded into bytecode array for strict equal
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
        } else if nil == Self::kUndefinedValue {
            Self::CompareUndefined(this)
        } else {
            Self::CompareNull(this)
        }
    }

    pub unsafe fn CompareTypeOf(this: *mut Self, literal_flag: TestTypeOfFlags_LiteralFlag) -> *mut Self {
        Self::OutputTestTypeOf_u8(this, TestTypeOfFlags::Encode(literal_flag));
        this
    }

    /// Constant loads to accumulator.
    pub unsafe fn LoadConstantPoolEntry(this: *mut Self, entry: usize) -> *mut Self {
        Self::OutputLdaConstant_usize(this, entry);
        this
    }

    pub unsafe fn LoadLiteral_Tagged_Smi(this: *mut Self, smi: Tagged_Smi) -> *mut Self {
        let raw_smi = smi.value();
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

    /// Register-accumulator transfers.
    pub unsafe fn LoadAccumulatorWithRegister(this: *mut Self, reg: Register) -> *mut Self {
        if !(*this).register_optimizer_.is_null() {
            // Defer source info so that if we elide the bytecode transfer, we attach
            // the source info to a subsequent bytecode if it exists.
            {
                let mut t_1 = rt::room!(BytecodeSourceInfo);
                Self::CurrentSourcePosition(&raw mut t_1, this, bytecode::kLdar);
                Self::SetDeferredSourceInfo(this, &raw mut t_1);
            }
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
            {
                let mut t_1 = rt::room!(BytecodeSourceInfo);
                Self::CurrentSourcePosition(&raw mut t_1, this, bytecode::kStar);
                Self::SetDeferredSourceInfo(this, &raw mut t_1);
            }
            BytecodeRegisterOptimizer::DoStar((*this).register_optimizer_, reg);
        } else {
            Self::OutputStarRaw(this, reg);
        }
        this
    }

    /// Register-register transfer.
    pub unsafe fn MoveRegister(this: *mut Self, from: Register, to: Register) -> *mut Self {
        if !(*this).register_optimizer_.is_null() {
            // Defer source info so that if we elide the bytecode transfer, we attach
            // the source info to a subsequent bytecode if it exists.
            {
                let mut t_1 = rt::room!(BytecodeSourceInfo);
                Self::CurrentSourcePosition(&raw mut t_1, this, bytecode::kMov);
                Self::SetDeferredSourceInfo(this, &raw mut t_1);
            }
            BytecodeRegisterOptimizer::DoMov((*this).register_optimizer_, from, to);
        } else {
            Self::OutputMov_Register_Register(this, from, to);
        }
        this
    }

    /// Merges the boilerplate definition at index_obj into the prototype of the
    /// function object in accumulator
    pub unsafe fn SetPrototypeProperties(this: *mut Self, index_obj: usize, slot: usize) -> *mut Self {
        Self::OutputSetPrototypeProperties_usize_usize(this, index_obj, slot);
        this
    }

    /// Global loads to the accumulator and stores from the accumulator.
    pub unsafe fn LoadGlobal(
        this: *mut Self,
        name: *const AstRawString,
        feedback_slot: i32,
        typeof_mode: TypeofMode,
    ) -> *mut Self {
        let name_index = Self::GetConstantPoolEntry_AstRawString_ptr(this, name);
        // Ensure that typeof mode is in sync with the IC slot kind.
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

    /// Load the object at |variable| at |depth| in the context chain starting
    /// with |context| into the accumulator.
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

    /// Stores the object in the accumulator into |variable| at |depth| in the
    /// context chain starting with |context|.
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

    /// Lookup the variable with |name|.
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

    /// Lookup the variable with |name|, which is known to be at |slot_index| at
    /// |depth| in the context chain if not shadowed by a context extension
    /// somewhere in that context chain.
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

    /// Lookup the variable with |name|, which has its feedback in |feedback_slot|
    /// and is known to be global if not shadowed by a context extension somewhere
    /// up to |depth| in that context chain.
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

    /// Store value in the accumulator into the variable with |name|.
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

    /// Named load property.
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

    /// Keyed load property. The key should be in the accumulator.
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

    /// Named load property of the @@iterator symbol.
    pub unsafe fn LoadIteratorProperty(this: *mut Self, object: Register, feedback_slot: i32) -> *mut Self {
        let name_index = Self::IteratorSymbolConstantPoolEntry(this);
        Self::OutputGetNamedProperty_Register_usize_i32(this, object, name_index, feedback_slot);
        this
    }

    /// Load and call property of the @@iterator symbol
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

    /// Named load property of the @@asyncIterator symbol.
    pub unsafe fn LoadAsyncIteratorProperty(this: *mut Self, object: Register, feedback_slot: i32) -> *mut Self {
        let name_index = Self::AsyncIteratorSymbolConstantPoolEntry(this);
        Self::OutputGetNamedProperty_Register_usize_i32(this, object, name_index, feedback_slot);
        this
    }

    /// Store properties. Flag for NeedsSetFunctionName() should
    /// be in the accumulator.
    pub unsafe fn DefineKeyedOwnPropertyInLiteral(
        this: *mut Self,
        object: Register,
        name: Register,
        flags: Flags<i32>,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::OutputDefineKeyedOwnPropertyInLiteral_Register_2f5a(this, object, name, flags, feedback_slot);
        this
    }

    /// Set a property named by a constant from the constant pool,
    /// trigger the setters and set traps if necessary. The value to be
    /// set should be in the accumulator.
    pub unsafe fn SetNamedProperty(
        this: *mut Self,
        object: Register,
        name_index: usize,
        feedback_slot: i32,
        language_mode: LanguageMode,
    ) -> *mut Self {
        // Ensure that language mode is in sync with the IC slot kind.
        Self::OutputSetNamedProperty_Register_usize_i32(this, object, name_index, feedback_slot);
        this
    }

    /// Set a property named by a property name, trigger the setters and
    /// set traps if necessary. The value to be set should be in the
    /// accumulator.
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

    /// Define an own property named by a constant from the constant pool,
    /// trigger the defineProperty traps if necessary. The value to be
    /// defined should be in the accumulator.
    pub unsafe fn DefineNamedOwnProperty(
        this: *mut Self,
        object: Register,
        name: *const AstRawString,
        feedback_slot: i32,
    ) -> *mut Self {
        let name_index = Self::GetConstantPoolEntry_AstRawString_ptr(this, name);
        // Ensure that the store operation is in sync with the IC slot kind.
        Self::OutputDefineNamedOwnProperty_Register_usize_i32(this, object, name_index, feedback_slot);
        this
    }

    /// Like DefineNamedOwnProperty, but may only be used for the initializing
    /// store of a property of an object literal created from a boilerplate: the
    /// property exists in the object's map and still holds the uninitialized
    /// value.
    pub unsafe fn DefineNamedOwnPropertyInLiteral(
        this: *mut Self,
        object: Register,
        name: *const AstRawString,
        feedback_slot: i32,
    ) -> *mut Self {
        let name_index = Self::GetConstantPoolEntry_AstRawString_ptr(this, name);
        // Ensure that the store operation is in sync with the IC slot kind.
        Self::OutputDefineNamedOwnPropertyInLiteral_Register_usize_i32(this, object, name_index, feedback_slot);
        this
    }

    /// Set a property keyed by a value in a register, trigger the setters and
    /// set traps if necessary. The value to be set should be in the
    /// accumulator.
    pub unsafe fn SetKeyedProperty(
        this: *mut Self,
        object: Register,
        key: Register,
        feedback_slot: i32,
        language_mode: LanguageMode,
    ) -> *mut Self {
        // Ensure that language mode is in sync with the IC slot kind.
        Self::OutputSetKeyedProperty_Register_Register_i32(this, object, key, feedback_slot);
        this
    }

    /// Define an own property keyed by a value in a register, trigger the
    /// defineProperty traps if necessary. The value to be defined should be
    /// in the accumulator.
    pub unsafe fn DefineKeyedOwnProperty(
        this: *mut Self,
        object: Register,
        key: Register,
        flags: Flags<i32>,
        feedback_slot: i32,
    ) -> *mut Self {
        // Ensure that the IC uses a strict language mode, as this is the only
        // supported mode for this use case.
        Self::OutputDefineKeyedOwnProperty_Register_be77(this, object, key, flags, feedback_slot);
        this
    }

    /// Store an own element in an array literal. The value to be stored should be
    /// in the accumulator.
    pub unsafe fn StoreInArrayLiteral(
        this: *mut Self,
        array: Register,
        index: Register,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::OutputStaInArrayLiteral_Register_Register_i32(this, array, index, feedback_slot);
        this
    }

    /// Store the class fields property. The initializer to be stored should
    /// be in the accumulator.
    pub unsafe fn StoreClassFieldsInitializer(this: *mut Self, constructor: Register, feedback_slot: i32) -> *mut Self {
        let name_index = Self::ClassFieldsSymbolConstantPoolEntry(this);
        Self::SetNamedProperty(this, constructor, name_index, feedback_slot, language_mode::kStrict)
    }

    /// Load class fields property.
    pub unsafe fn LoadClassFieldsInitializer(this: *mut Self, constructor: Register, feedback_slot: i32) -> *mut Self {
        let name_index = Self::ClassFieldsSymbolConstantPoolEntry(this);
        Self::OutputGetNamedProperty_Register_usize_i32(this, constructor, name_index, feedback_slot);
        this
    }

    /// Create a new closure for a SharedFunctionInfo which will be inserted at
    /// constant pool index |shared_function_info_entry|.
    pub unsafe fn CreateClosure(
        this: *mut Self,
        shared_function_info_entry: usize,
        slot: i32,
        flags: i32,
    ) -> *mut Self {
        Self::OutputCreateClosure_usize_i32_i32(this, shared_function_info_entry, slot, flags);
        this
    }

    /// Create a new local context for a |scope|.
    pub unsafe fn CreateBlockContext(this: *mut Self, scope: *const Scope) -> *mut Self {
        let entry = Self::GetConstantPoolEntry_Scope_ptr(this, scope);
        Self::OutputCreateBlockContext_usize(this, entry);
        this
    }

    /// Create a new context for a catch block with |exception| and |scope|.
    pub unsafe fn CreateCatchContext(this: *mut Self, exception: Register, scope: *const Scope) -> *mut Self {
        let scope_index = Self::GetConstantPoolEntry_Scope_ptr(this, scope);
        Self::OutputCreateCatchContext_Register_usize(this, exception, scope_index);
        this
    }

    /// Create a new context with the given |scope| and size |slots|.
    pub unsafe fn CreateFunctionContext(this: *mut Self, scope: *const Scope, slots: i32) -> *mut Self {
        let scope_index = Self::GetConstantPoolEntry_Scope_ptr(this, scope);
        if Scope::has_context_cells(scope) {
            Self::OutputCreateFunctionContextWithCells_usize_i32(this, scope_index, slots);
        } else {
            Self::OutputCreateFunctionContext_usize_i32(this, scope_index, slots);
        }
        this
    }

    /// Create a new eval context with the given |scope| and size |slots|.
    pub unsafe fn CreateEvalContext(this: *mut Self, scope: *const Scope, slots: i32) -> *mut Self {
        let scope_index = Self::GetConstantPoolEntry_Scope_ptr(this, scope);
        Self::OutputCreateEvalContext_usize_i32(this, scope_index, slots);
        this
    }

    /// Creates a new context with the given |scope| for a with-statement
    /// with the |object| in a register.
    pub unsafe fn CreateWithContext(this: *mut Self, object: Register, scope: *const Scope) -> *mut Self {
        let scope_index = Self::GetConstantPoolEntry_Scope_ptr(this, scope);
        Self::OutputCreateWithContext_Register_usize(this, object, scope_index);
        this
    }

    /// Create a new arguments object in the accumulator.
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

    /// Literals creation.  Constant elements should be in the accumulator.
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

    /// Gets or creates the template for a TemplateObjectDescription which will
    /// be inserted at constant pool index |template_object_description_entry|.
    pub unsafe fn GetTemplateObject(
        this: *mut Self,
        template_object_description_entry: usize,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::OutputGetTemplateObject_usize_i32(this, template_object_description_entry, feedback_slot);
        this
    }

    /// Push the context in accumulator as the new context, and store in register
    /// |context|.
    pub unsafe fn PushContext(this: *mut Self, context: Register) -> *mut Self {
        Self::OutputPushContext_Register(this, context);
        this
    }

    /// Pop the current context and replace with |context|.
    pub unsafe fn PopContext(this: *mut Self, context: Register) -> *mut Self {
        Self::OutputPopContext_Register(this, context);
        this
    }

    /// Converts accumulator and stores result in register |out|.
    pub unsafe fn ToObject(this: *mut Self, out: Register) -> *mut Self {
        Self::OutputToObject_Register(this, out);
        this
    }

    /// Converts accumulator and stores result back in accumulator.
    pub unsafe fn ToName(this: *mut Self) -> *mut Self {
        Self::OutputToName(this);
        this
    }

    pub unsafe fn ToString(this: *mut Self) -> *mut Self {
        Self::OutputToString(this);
        this
    }

    pub unsafe fn ToBoolean(this: *mut Self, mode: BytecodeArrayBuilder_ToBooleanMode) -> *mut Self {
        if mode == bytecode_array_builder_to_boolean_mode::kAlreadyBoolean {
            // No-op, the accumulator is already a boolean and ToBoolean both reads and
            // writes the accumulator.
        } else {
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

    /// Flow Control.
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

    /// Exception handling.
    pub unsafe fn MarkHandler(
        this: *mut Self,
        handler_id: i32,
        catch_prediction: HandlerTable_CatchPrediction,
    ) -> *mut Self {
        // The handler starts a new basic block, and any reasonable try block won't
        // let control fall through into it.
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
        } else if nil == Self::kUndefinedValue {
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
        } else if nil == Self::kUndefinedValue {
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

    /// Sets the pending message to the value in the accumulator, and returns the
    /// previous pending message in the accumulator.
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

    /// Debugger.
    pub unsafe fn Debugger(this: *mut Self) -> *mut Self {
        Self::OutputDebugger(this);
        this
    }

    /// Increment the block counter at the given slot (block code coverage).
    pub unsafe fn IncBlockCounter(this: *mut Self, coverage_array_slot: i32) -> *mut Self {
        Self::OutputIncBlockCounter_i32(this, coverage_array_slot);
        this
    }

    /// Complex flow control.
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

    /// Store from the accumulator into a module variable. |depth| is the depth of
    /// the current context relative to the module context.
    pub unsafe fn StoreModuleVariable(this: *mut Self, cell_index: i32, depth: i32) -> *mut Self {
        Self::OutputStaModuleVariable_i32_i32(this, cell_index, depth);
        this
    }

    /// Load from a module variable into the accumulator. |depth| is the depth of
    /// the current context relative to the module context.
    pub unsafe fn LoadModuleVariable(this: *mut Self, cell_index: i32, depth: i32) -> *mut Self {
        Self::OutputLdaModuleVariable_i32_i32(this, cell_index, depth);
        this
    }

    /// Generators.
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

    /// Call a JS function which is known to be a property of a JS object. The
    /// JSFunction or Callable to be called should be in |callable|. The arguments
    /// should be in |args|, with the receiver in |args[0]|. Type feedback is
    /// recorded in the |feedback_slot| in the type feedback vector.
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

    /// Call a JS function with an known undefined receiver. The JSFunction or
    /// Callable to be called should be in |callable|. The arguments should be in
    /// |args|, with no receiver as it is implicitly set to undefined. Type
    /// feedback is recorded in the |feedback_slot| in the type feedback vector.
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

    /// Call a JS function with an any receiver, possibly (but not necessarily)
    /// undefined. The JSFunction or Callable to be called should be in |callable|.
    /// The arguments should be in |args|, with the receiver in |args[0]|. Type
    /// feedback is recorded in the |feedback_slot| in the type feedback vector.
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

    /// Call a JS function. The JSFunction or Callable to be called should be in
    /// |callable|, the receiver in |args[0]| and the arguments in |args[1]|
    /// onwards. The final argument must be a spread.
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

    /// Call the Construct operator. The accumulator holds the |new_target|.
    /// The |constructor| is in a register and arguments are in |args|.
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

    /// Call the Construct operator for use with a spread. The accumulator holds
    /// the |new_target|. The |constructor| is in a register and arguments are in
    /// |args|. The final argument must be a spread.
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

    /// Call the Construct operator, forwarding all arguments passed to the current
    /// interpreted frame, including the receiver. The accumulator holds the
    /// |new_target|. The |constructor| is in a register.
    pub unsafe fn ConstructForwardAllArgs(this: *mut Self, constructor: Register, feedback_slot_id: i32) -> *mut Self {
        Self::OutputConstructForwardAllArgs_Register_i32(this, constructor, feedback_slot_id);
        this
    }

    /// Call the runtime function with |function_id| and arguments |args|.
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

    /// Call the runtime function with |function_id| with single argument |arg|.
    pub unsafe fn CallRuntime_Register(this: *mut Self, function_id: Runtime_FunctionId, arg: Register) -> *mut Self {
        Self::CallRuntime_RegisterList(this, function_id, RegisterList::new_Register(arg))
    }

    /// Call the runtime function with |function_id| with no arguments.
    pub unsafe fn CallRuntime(this: *mut Self, function_id: Runtime_FunctionId) -> *mut Self {
        Self::CallRuntime_RegisterList(this, function_id, RegisterList::new())
    }

    /// Call the runtime function with |function_id| and arguments |args|, that
    /// returns a pair of values. The return values will be returned in
    /// |return_pair|.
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

    /// Call the runtime function with |function_id| with single argument |arg|
    /// that returns a pair of values. The return values will be returned in
    /// |return_pair|.
    pub unsafe fn CallRuntimeForPair(
        this: *mut Self,
        function_id: Runtime_FunctionId,
        arg: Register,
        return_pair: RegisterList,
    ) -> *mut Self {
        Self::CallRuntimeForPair_RegisterList(this, function_id, RegisterList::new_Register(arg), return_pair)
    }

    /// Call the JS runtime function with |context_index| and arguments |args|,
    /// with no receiver as it is implicitly set to undefined.
    pub unsafe fn CallJSRuntime(this: *mut Self, context_index: i32, args: RegisterList) -> *mut Self {
        Self::UpdateMaxArguments(this, args.register_count());
        Self::OutputCallJSRuntime_i32_RegisterList_i32(this, context_index, args, args.register_count());
        this
    }

    /// Deletes property from an object. This expects that accumulator contains
    /// the key to be deleted and the register contains a reference to the object.
    pub unsafe fn Delete(this: *mut Self, object: Register, language_mode: LanguageMode) -> *mut Self {
        if language_mode == language_mode::kSloppy {
            Self::OutputDeletePropertySloppy_Register(this, object);
        } else {
            Self::OutputDeletePropertyStrict_Register(this, object);
        }
        this
    }

    /// Gets a constant pool entry.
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

    /// Allocates a new jump table of given |size| and |case_value_base| in the
    /// constant pool.
    pub unsafe fn AllocateJumpTable(this: *mut Self, size: i32, case_value_base: i32) -> *mut BytecodeJumpTable {
        let constant_pool_index =
            ConstantArrayBuilder::InsertJumpTable(Self::constant_array_builder(this), size as usize);
        Zone::internal_New_T_102_41a51::<BytecodeJumpTable>(
            Self::zone(this),
            BytecodeJumpTable::new(constant_pool_index, size, case_value_base, Self::zone(this)),
        )
    }

    pub unsafe fn TrimJumpTable(this: *mut Self, jump_table: *mut BytecodeJumpTable, size: i32) {
        if size == BytecodeJumpTable::size(jump_table) {
            return;
        }
        BytecodeArrayWriter::PatchJumpTableSize(&raw mut (*this).bytecode_array_writer_, jump_table, size);
    }

    /// Allocates a slot in the constant pool which can later be set.
    pub unsafe fn AllocateDeferredConstantPoolEntry(this: *mut Self) -> usize {
        ConstantArrayBuilder::InsertDeferred(Self::constant_array_builder(this))
    }

    /// Sets the deferred value into an allocated constant pool entry.
    pub unsafe fn SetDeferredConstantPoolEntry(this: *mut Self, entry: usize, object: Handle<Object>) {
        ConstantArrayBuilder::SetDeferredAt(Self::constant_array_builder(this), entry, object);
    }

    pub unsafe fn RegisterIsValid(this: *const Self, reg: Register) -> bool {
        if !reg.is_valid() {
            return false;
        }
        if reg.is_current_context() || reg.is_function_closure() {
            true
        } else if reg.is_parameter() {
            let parameter_index = reg.ToParameterIndex();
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
            let first_reg_index = reg_list.first_register().index();
            for i in 0..reg_list.register_count() {
                if !Self::RegisterIsValid(this, Register::new(first_reg_index.wrapping_add(i))) {
                    return false;
                }
            }
            true
        }
    }

    pub unsafe fn PrepareToOutputBytecode<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8>(this: *mut Self) {
        if !(*this).register_optimizer_.is_null() {
            BytecodeRegisterOptimizer::PrepareForBytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(
                (*this).register_optimizer_,
            );
        }
    }

    /// Returns the raw operand value for the given register or register list.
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

    /// Get the number of parameters expected by function.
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

    /// Get the number of locals required for bytecode array.
    #[inline]
    pub unsafe fn locals_count(this: *const Self) -> i32 { (*this).local_register_count_ }

    #[inline]
    pub unsafe fn potentially_throwing_bytecode_count(this: *const Self) -> i32 {
        (*this).potentially_throwing_bytecode_count_
    }

    /// Returns the number of fixed (non-temporary) registers.
    #[inline]
    pub unsafe fn fixed_register_count(this: *const Self) -> i32 { Self::locals_count(this) }

    /// Returns the number of fixed and temporary registers.
    #[inline]
    pub unsafe fn total_register_count(this: *const Self) -> i32 {
        BytecodeRegisterAllocator::maximum_register_count(Self::register_allocator_const(this))
    }
}

pub type BytecodeArrayBuilder_ToBooleanMode = i32;
pub mod bytecode_array_builder_to_boolean_mode {
    /// Perform ToBoolean conversion on accumulator.
    pub const kConvertToBoolean: i32 = 0;
    /// Accumulator is already a Boolean.
    pub const kAlreadyBoolean: i32 = 1;
}

/// JavaScript defines two kinds of 'nil'.
pub type BytecodeArrayBuilder_NilValue = u32;
impl BytecodeArrayBuilder {
    pub const kNullValue: BytecodeArrayBuilder_NilValue = 0;
    pub const kUndefinedValue: BytecodeArrayBuilder_NilValue = 1;

    /// Creates a new handler table entry and returns a {hander_id} identifying the
    /// entry, so that it can be referenced by above exception handling support.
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
    pub unsafe fn MaybePopSourcePosition(this: *mut Self, scope_start: i32) -> __Cr_optional_15d95<BytecodeSourceInfo> {
        if !BytecodeSourceInfo::is_valid(&raw const (*this).latest_source_info_)
            || BytecodeSourceInfo::source_position(&raw const (*this).latest_source_info_) < scope_start
        {
            return __Cr_optional_15d95::<BytecodeSourceInfo>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let mut source_info = (*this).latest_source_info_;
        BytecodeSourceInfo::set_invalid(&raw mut (*this).latest_source_info_);
        __Cr_optional_15d95::<BytecodeSourceInfo>::__Cr_new_T_389_566ab(&raw mut source_info)
    }

    #[inline]
    pub unsafe fn PushSourcePosition(this: *mut Self, source_info: *mut BytecodeSourceInfo) {
        (*this).latest_source_info_ = *source_info;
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
        if !BytecodeSourceInfo::is_statement(&raw const (*this).latest_source_info_) {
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

    /// Accessors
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

/// It loads the accumulator and does nothing else.
const LOADS: u8 = 1;

/// Nothing behind it in its block is reached.
const LEAVES: u8 = 2;

/// It may throw, or somebody else sees what it does.
const ACTS: u8 = 4;

/// What `Write` has to know about each bytecode. C++ compares it with one range after the other.
static FACTS: [u8; 256] = {
    let all = [ACTS; 256];
    let all = set(all, bytecode::kLdar, bytecode::kLdaImmutableCurrentContextSlot, LOADS);
    let all = set(all, bytecode::kFirstShortStar, bytecode::kLastShortStar, 0);
    let all = set(all, bytecode::kStar, bytecode::kPopContext, 0);
    let all = set(all, bytecode::kTestReferenceEqual, bytecode::kTestTypeOf, 0);
    let all = set(all, bytecode::kJumpLoop, bytecode::kJumpIfForInDone, 0);
    let all = set(all, bytecode::kSwitchOnSmiNoFeedback, bytecode::kSwitchOnSmiNoFeedback, 0);
    let all = set(all, bytecode::kSwitchOnGeneratorState, bytecode::kSwitchOnGeneratorState, 0);
    let all = set(all, bytecode::kReturn, bytecode::kReturn, LEAVES);
    let all = set(all, bytecode::kJump, bytecode::kJump, LEAVES);
    let all = set(all, bytecode::kJumpConstant, bytecode::kJumpConstant, LEAVES);
    let all = set(all, bytecode::kJumpLoop, bytecode::kJumpLoop, LEAVES | ACTS);
    let all = set(all, bytecode::kThrow, bytecode::kThrow, LEAVES | ACTS);
    let all = set(all, bytecode::kReThrow, bytecode::kReThrow, LEAVES | ACTS);
    let all = set(all, bytecode::kAbort, bytecode::kAbort, LEAVES | ACTS);
    set(all, bytecode::kSuspendGenerator, bytecode::kSuspendGenerator, LEAVES | ACTS)
};

const fn set(mut all: [u8; 256], first: Bytecode, last: Bytecode, what: u8) -> [u8; 256] {
    let mut at = first as usize;
    while at <= last as usize {
        all[at] = what;
        at += 1;
    }
    all
}
