// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-array-writer.cc, src/interpreter/bytecode-array-writer.h

use crate::src::base::logging::{
    CmpGEImpl_usize_usize, CmpLEImpl_usize_usize, CmpLTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_3247d,
};
use crate::src::base::memory::base_WriteUnalignedValue_usize_T_53_e5471;
use crate::src::base::numerics::safe_conversions::{
    checked_cast, checked_cast_u32_CheckOnFailure_i32, checked_cast_u8_CheckOnFailure_i32,
};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::source_position_table::{SourcePositionTableBuilder, SourcePositionTableBuilder_RecordingMode};
use crate::src::common::globals::{kFunctionEntryBytecodeOffset, kMaxUInt32, kSystemPointerSize};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::interpreter::bytecode_jump_table::BytecodeJumpTable;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLoopHeader};
use crate::src::interpreter::bytecode_node::BytecodeNode;
use crate::src::interpreter::bytecode_operands::{implicit_register_use, operand_scale, operand_size};
use crate::src::interpreter::bytecode_source_info::BytecodeSourceInfo;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes, bytecode};
use crate::src::interpreter::constant_array_builder::ConstantArrayBuilder;
use crate::src::interpreter::handler_table_builder::HandlerTableBuilder;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::fixed_array::TrustedFixedArray;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::smi::Smi;
use crate::src::sandbox::bytecode_verifier::BytecodeVerifier;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl BytecodeArrayWriter {
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        constant_array_builder: *mut ConstantArrayBuilder,
        source_position_mode: SourcePositionTableBuilder_RecordingMode,
    ) {
        (*this).k8BitJumpPlaceholder = 0x7f;
        (*this).k16BitJumpPlaceholder = (*this).k8BitJumpPlaceholder | ((*this).k8BitJumpPlaceholder << 8);
        (*this).k32BitJumpPlaceholder = (*this).k16BitJumpPlaceholder | ((*this).k16BitJumpPlaceholder << 16);
        (*this).bytecodes_ = ZoneVector::<u8>::new(zone);
        (*this).unbound_jumps_ = 0;
        SourcePositionTableBuilder::ctor(&raw mut (*this).source_position_table_builder_, zone, source_position_mode);
        (*this).constant_array_builder_ = constant_array_builder;
        (*this).last_bytecode_ = bytecode::kIllegal;
        (*this).last_bytecode_offset_ = 0;
        (*this).last_bytecode_had_source_info_ = false;
        (*this).elide_noneffectful_bytecodes_ = (*v8_flags.p()).ignition_elide_noneffectful_bytecodes.to_bool();
        (*this).exit_seen_in_block_ = false;
        ZoneVector::<u8>::internal_reserve_usize_5e1d3(&raw mut (*this).bytecodes_, 512); // Derived via experimentation.
    }

    pub unsafe fn ToBytecodeArray_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        register_count: i32,
        parameter_count: u16,
        max_arguments: u16,
        handler_table: DirectHandle<TrustedByteArray>,
    ) -> Handle<BytecodeArray> {
        let bytecode_size = ZoneVector::<u8>::size(Self::bytecodes(this)) as i32;
        let frame_size = register_count.wrapping_mul(kSystemPointerSize);
        let constant_pool = DirectHandle::<TrustedFixedArray>::internal_new_T_674_f08ef(
            ConstantArrayBuilder::ToFixedArray_Isolate(Self::constant_array_builder(this), isolate),
        );
        let bytecode_array =
            FactoryBase::<Factory>::internal_NewBytecodeArray_i32_u8_ptr_i32_u16_u16_DirectHandle_TrustedFixe_d8286(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                bytecode_size,
                ZoneVector::<u8>::front(Self::bytecodes(this)),
                frame_size,
                parameter_count,
                max_arguments,
                constant_pool,
                handler_table,
            );
        BytecodeVerifier::Verify(IsolateForSandbox::new_Isolate(isolate), bytecode_array, Self::zone(this));
        bytecode_array
    }

    pub unsafe fn ToBytecodeArray_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        register_count: i32,
        parameter_count: u16,
        max_arguments: u16,
        handler_table: DirectHandle<TrustedByteArray>,
    ) -> Handle<BytecodeArray> {
        let bytecode_size = ZoneVector::<u8>::size(Self::bytecodes(this)) as i32;
        let frame_size = register_count.wrapping_mul(kSystemPointerSize);
        let constant_pool = DirectHandle::<TrustedFixedArray>::internal_new_T_674_f08ef(
            ConstantArrayBuilder::ToFixedArray_LocalIsolate(Self::constant_array_builder(this), isolate),
        );
        let bytecode_array = FactoryBase::<LocalFactory>::internal_NewBytecodeArray_i32_u8_ptr_i32_u16_u16_DirectHandle_TrustedFixe_dbd4f(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, bytecode_size, ZoneVector::<u8>::front(Self::bytecodes(this)), frame_size, parameter_count, max_arguments, constant_pool, handler_table);
        BytecodeVerifier::Verify(IsolateForSandbox::new_LocalIsolate(isolate), bytecode_array, Self::zone(this));
        bytecode_array
    }

    pub unsafe fn ToSourcePositionTable_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
    ) -> DirectHandle<TrustedByteArray> {
        let source_position_table = DirectHandle::<TrustedByteArray>::internal_new_T_674_f08ef(
            if SourcePositionTableBuilder::Omit(&raw const (*this).source_position_table_builder_) {
                Factory::empty_trusted_byte_array(Isolate::factory(isolate))
            } else {
                SourcePositionTableBuilder::ToSourcePositionTable_Isolate(
                    &raw mut (*this).source_position_table_builder_,
                    isolate,
                )
            },
        );
        source_position_table
    }

    pub unsafe fn ToSourcePositionTable_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> DirectHandle<TrustedByteArray> {
        let source_position_table = DirectHandle::<TrustedByteArray>::internal_new_T_674_f08ef(
            if SourcePositionTableBuilder::Omit(&raw const (*this).source_position_table_builder_) {
                FactoryBase::<LocalFactory>::internal_empty_trusted_byte_array_224bf(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
                )
            } else {
                SourcePositionTableBuilder::ToSourcePositionTable_LocalIsolate(
                    &raw mut (*this).source_position_table_builder_,
                    isolate,
                )
            },
        );
        source_position_table
    }

    pub unsafe fn Write(this: *mut Self, node: *mut BytecodeNode) {
        if (*this).exit_seen_in_block_ {
            // Don't emit dead code.
            return;
        }
        Self::UpdateExitSeenInBlock(this, BytecodeNode::bytecode(node));
        Self::MaybeElideLastBytecode(
            this,
            BytecodeNode::bytecode(node),
            BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)),
        );
        Self::UpdateSourcePositionTable(this, node);
        Self::EmitBytecode(this, node);
    }

    pub unsafe fn WriteJump(this: *mut Self, node: *mut BytecodeNode, label: *mut BytecodeLabel) {
        if (*this).exit_seen_in_block_ {
            // Don't emit dead code.
            return;
        }
        Self::UpdateExitSeenInBlock(this, BytecodeNode::bytecode(node));
        Self::MaybeElideLastBytecode(
            this,
            BytecodeNode::bytecode(node),
            BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)),
        );
        Self::UpdateSourcePositionTable(this, node);
        Self::EmitJump(this, node, label);
    }

    pub unsafe fn WriteJumpLoop(this: *mut Self, node: *mut BytecodeNode, loop_header: *mut BytecodeLoopHeader) {
        if (*this).exit_seen_in_block_ {
            // Don't emit dead code.
            return;
        }
        Self::UpdateExitSeenInBlock(this, BytecodeNode::bytecode(node));
        Self::MaybeElideLastBytecode(
            this,
            BytecodeNode::bytecode(node),
            BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)),
        );
        Self::UpdateSourcePositionTable(this, node);
        Self::EmitJumpLoop(this, node, loop_header);
    }

    pub unsafe fn WriteSwitch(this: *mut Self, node: *mut BytecodeNode, jump_table: *mut BytecodeJumpTable) {
        rt::check!(!(*this).exit_seen_in_block_, V8_Fatal, c"!exit_seen_in_block_");
        Self::UpdateExitSeenInBlock(this, BytecodeNode::bytecode(node));
        Self::MaybeElideLastBytecode(
            this,
            BytecodeNode::bytecode(node),
            BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)),
        );
        Self::UpdateSourcePositionTable(this, node);
        Self::EmitSwitch(this, node, jump_table);
    }

    pub unsafe fn BindLabel(this: *mut Self, label: *mut BytecodeLabel) {
        let current_offset = ZoneVector::<u8>::size(Self::bytecodes(this));
        // Update the jump instruction's location.
        Self::PatchJump(this, current_offset, (*label).jump_offset());
        BytecodeLabel::bind(label);
        Self::StartBasicBlock(this);
    }

    pub unsafe fn BindLoopHeader(this: *mut Self, loop_header: *mut BytecodeLoopHeader) {
        let current_offset = ZoneVector::<u8>::size(Self::bytecodes(this));
        BytecodeLoopHeader::bind_to(loop_header, current_offset);
        // Don't start a basic block when the entire loop is dead.
        if (*this).exit_seen_in_block_ {
            return;
        }
        Self::StartBasicBlock(this);
    }

    pub unsafe fn BindJumpTableEntry(this: *mut Self, jump_table: *mut BytecodeJumpTable, case_value: i32) {
        let current_offset = ZoneVector::<u8>::size(Self::bytecodes(this));
        let relative_jump = current_offset.wrapping_sub(BytecodeJumpTable::switch_bytecode_offset(jump_table));
        ConstantArrayBuilder::SetJumpTableSmi(
            Self::constant_array_builder(this),
            BytecodeJumpTable::ConstantPoolEntryFor(jump_table, case_value),
            Smi::FromInt(relative_jump as i32),
        );
        Self::StartBasicBlock(this);
    }

    pub unsafe fn BindHandlerTarget(this: *mut Self, handler_table_builder: *mut HandlerTableBuilder, handler_id: i32) {
        let current_offset = ZoneVector::<u8>::size(Self::bytecodes(this));
        Self::StartBasicBlock(this);
        HandlerTableBuilder::SetHandlerTarget(handler_table_builder, handler_id, current_offset);
    }

    pub unsafe fn BindTryRegionStart(
        this: *mut Self,
        handler_table_builder: *mut HandlerTableBuilder,
        handler_id: i32,
    ) {
        let current_offset = ZoneVector::<u8>::size(Self::bytecodes(this));
        // Try blocks don't have to be in a separate basic block, but we do have to
        // invalidate the bytecode to avoid eliding it and changing the offset.
        Self::InvalidateLastBytecode(this);
        HandlerTableBuilder::SetTryRegionStart(handler_table_builder, handler_id, current_offset);
    }

    pub unsafe fn BindTryRegionEnd(this: *mut Self, handler_table_builder: *mut HandlerTableBuilder, handler_id: i32) {
        // Try blocks don't have to be in a separate basic block, but we do have to
        // invalidate the bytecode to avoid eliding it and changing the offset.
        Self::InvalidateLastBytecode(this);
        let current_offset = ZoneVector::<u8>::size(Self::bytecodes(this));
        HandlerTableBuilder::SetTryRegionEnd(handler_table_builder, handler_id, current_offset);
    }

    pub unsafe fn SetFunctionEntrySourcePosition(this: *mut Self, position: i32) {
        let is_statement = false;
        SourcePositionTableBuilder::AddPosition(
            &raw mut (*this).source_position_table_builder_,
            kFunctionEntryBytecodeOffset as usize,
            SourcePosition::new(position, SourcePosition::kNotInlined),
            is_statement,
            true,
        );
    }

    pub unsafe fn StartBasicBlock(this: *mut Self) {
        Self::InvalidateLastBytecode(this);
        (*this).exit_seen_in_block_ = false;
    }

    pub unsafe fn UpdateSourcePositionTable(this: *mut Self, node: *const BytecodeNode) {
        let bytecode_offset = ZoneVector::<u8>::size(Self::bytecodes(this)) as i32;
        let source_info = BytecodeNode::source_info(node);
        if BytecodeSourceInfo::is_valid(source_info) {
            SourcePositionTableBuilder::AddPosition(
                Self::source_position_table_builder(this),
                bytecode_offset as usize,
                SourcePosition::new(BytecodeSourceInfo::source_position(source_info), SourcePosition::kNotInlined),
                BytecodeSourceInfo::is_statement(source_info),
                BytecodeSourceInfo::is_breakable(source_info),
            );
        }
    }

    pub unsafe fn UpdateExitSeenInBlock(this: *mut Self, bytecode: Bytecode) {
        match bytecode {
            bytecode::kReturn
            | bytecode::kThrow
            | bytecode::kReThrow
            | bytecode::kAbort
            | bytecode::kJump
            | bytecode::kJumpLoop
            | bytecode::kJumpConstant
            | bytecode::kSuspendGenerator => {
                (*this).exit_seen_in_block_ = true;
            }
            _ => {}
        }
    }

    pub unsafe fn MaybeElideLastBytecode(this: *mut Self, next_bytecode: Bytecode, mut has_source_info: bool) {
        if !(*this).elide_noneffectful_bytecodes_ {
            return;
        }
        // If the last bytecode loaded the accumulator without any external effect,
        // and the next bytecode clobbers this load without reading the accumulator,
        // then the previous bytecode can be elided as it has no effect.
        if Bytecodes::IsAccumulatorLoadWithoutEffects((*this).last_bytecode_)
            && Bytecodes::GetImplicitRegisterUse(next_bytecode) == implicit_register_use::kWriteAccumulator
            && (!(*this).last_bytecode_had_source_info_ || !has_source_info)
        {
            ZoneVector::<u8>::internal_resize_usize_c794b(Self::bytecodes(this), (*this).last_bytecode_offset_);
            // If the last bytecode had source info we will transfer the source info
            // to this bytecode.
            has_source_info |= (*this).last_bytecode_had_source_info_;
        }
        (*this).last_bytecode_ = next_bytecode;
        (*this).last_bytecode_had_source_info_ = has_source_info;
        (*this).last_bytecode_offset_ = ZoneVector::<u8>::size(Self::bytecodes(this));
    }

    pub unsafe fn InvalidateLastBytecode(this: *mut Self) { (*this).last_bytecode_ = bytecode::kIllegal; }

    /// C++ appends byte by byte and asks for room each time. Here the room is there before, so a bytecode with two operands takes 30 instructions and not 120.
    pub unsafe fn EmitBytecode(this: *mut Self, node: *const BytecodeNode) {
        let bytes: *mut ZoneVector<u8> = &raw mut (*this).bytecodes_;
        let address = |p| rt::Pointer::address(p) as usize;
        if address((*bytes).capacity_).wrapping_sub(address((*bytes).end_)) < LARGEST {
            let size = address((*bytes).end_).wrapping_sub(address((*bytes).data_));
            ZoneVector::<u8>::internal_reserve_usize_5e1d3(bytes, size.wrapping_add(LARGEST));
        }
        let mut to = rt::Pointer::address((*bytes).end_);
        let (bytecode, scale) = ((*node).bytecode_, (*node).operand_scale_);
        if scale != operand_scale::kSingle {
            *to = Bytecodes::OperandScaleToPrefixBytecode(scale) as u8;
            to = to.add(1);
        }
        *to = bytecode as u8;
        to = to.add(1);
        let sizes = rt::Pointer::address(Bytecodes::GetOperandSizes(bytecode, scale));
        let operands = (&raw const (*node).operands_).cast::<u32>();
        for i in 0..(*node).operand_count_ as isize {
            // An operand's size is its number of bytes. What these four are too many the next operand overwrites.
            to.cast::<u32>().write_unaligned(*operands.offset(i));
            to = to.add(*sizes.offset(i) as usize);
        }
        (*bytes).end_ = to.into();
    }
}

pub unsafe fn GetJumpWithConstantOperand(jump_bytecode: Bytecode) -> Bytecode {
    match jump_bytecode {
        bytecode::kJump => bytecode::kJumpConstant,
        bytecode::kJumpIfTrue => bytecode::kJumpIfTrueConstant,
        bytecode::kJumpIfFalse => bytecode::kJumpIfFalseConstant,
        bytecode::kJumpIfToBooleanTrue => bytecode::kJumpIfToBooleanTrueConstant,
        bytecode::kJumpIfToBooleanFalse => bytecode::kJumpIfToBooleanFalseConstant,
        bytecode::kJumpIfNull => bytecode::kJumpIfNullConstant,
        bytecode::kJumpIfNotNull => bytecode::kJumpIfNotNullConstant,
        bytecode::kJumpIfUndefined => bytecode::kJumpIfUndefinedConstant,
        bytecode::kJumpIfNotUndefined => bytecode::kJumpIfNotUndefinedConstant,
        bytecode::kJumpIfUndefinedOrNull => bytecode::kJumpIfUndefinedOrNullConstant,
        bytecode::kJumpIfJSReceiver => bytecode::kJumpIfJSReceiverConstant,
        bytecode::kJumpIfForInDone => bytecode::kJumpIfForInDoneConstant,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

impl BytecodeArrayWriter {
    pub unsafe fn PatchJumpWith8BitOperand(this: *mut Self, jump_location: usize, delta: i32) {
        let mut jump_bytecode = Bytecodes::FromByte(*ZoneVector::<u8>::at(Self::bytecodes(this), jump_location));
        let operand_location = jump_location.wrapping_add(1);
        if Bytecodes::ScaleForUnsignedOperand(delta as u32) == operand_scale::kSingle {
            // The jump fits within the range of an UImm8 operand, so cancel
            // the reservation and jump directly.
            ConstantArrayBuilder::DiscardReservedEntry(Self::constant_array_builder(this), operand_size::kByte);
            *ZoneVector::<u8>::at(Self::bytecodes(this), operand_location) = delta as u8;
        } else {
            // The jump does not fit within the range of an UImm8 operand, so
            // commit reservation putting the offset into the constant pool,
            // and update the jump instruction and operand.
            let entry = ConstantArrayBuilder::CommitReservedEntry(
                Self::constant_array_builder(this),
                operand_size::kByte,
                Smi::FromInt(delta),
            );
            jump_bytecode = GetJumpWithConstantOperand(jump_bytecode);
            *ZoneVector::<u8>::at(Self::bytecodes(this), jump_location) = Bytecodes::ToByte(jump_bytecode);
            *ZoneVector::<u8>::at(Self::bytecodes(this), operand_location) = entry as u8;
        }
    }

    pub unsafe fn PatchJumpWith16BitOperand(this: *mut Self, jump_location: usize, delta: i32) {
        let mut jump_bytecode = Bytecodes::FromByte(*ZoneVector::<u8>::at(Self::bytecodes(this), jump_location));
        let mut operand_location = jump_location.wrapping_add(1);
        let mut operand_bytes = rt::room!([u8; 2]);
        if Bytecodes::ScaleForUnsignedOperand(delta as u32) <= operand_scale::kDouble {
            // The jump fits within the range of an Imm16 operand, so cancel
            // the reservation and jump directly.
            ConstantArrayBuilder::DiscardReservedEntry(Self::constant_array_builder(this), operand_size::kShort);
            base_WriteUnalignedValue_usize_T_53_e5471::<u16>(&raw mut operand_bytes as *mut u8 as usize, delta as u16);
        } else {
            // The jump does not fit within the range of an Imm16 operand, so
            // commit reservation putting the offset into the constant pool,
            // and update the jump instruction and operand.
            let entry = ConstantArrayBuilder::CommitReservedEntry(
                Self::constant_array_builder(this),
                operand_size::kShort,
                Smi::FromInt(delta),
            );
            jump_bytecode = GetJumpWithConstantOperand(jump_bytecode);
            *ZoneVector::<u8>::at(Self::bytecodes(this), jump_location) = Bytecodes::ToByte(jump_bytecode);
            base_WriteUnalignedValue_usize_T_53_e5471::<u16>(&raw mut operand_bytes as *mut u8 as usize, entry as u16);
        }
        *ZoneVector::<u8>::at(Self::bytecodes(this), {
            let v_1 = operand_location;
            operand_location = v_1.wrapping_add(1);
            v_1
        }) = operand_bytes[0];
        *ZoneVector::<u8>::at(Self::bytecodes(this), operand_location) = operand_bytes[1];
    }

    pub unsafe fn PatchJumpWith32BitOperand(this: *mut Self, jump_location: usize, delta: i32) {
        ConstantArrayBuilder::DiscardReservedEntry(Self::constant_array_builder(this), operand_size::kQuad);
        let mut operand_bytes = rt::room!([u8; 4]);
        base_WriteUnalignedValue_usize_T_53_e5471::<u32>(&raw mut operand_bytes as *mut u8 as usize, delta as u32);
        let mut operand_location = jump_location.wrapping_add(1);
        *ZoneVector::<u8>::at(Self::bytecodes(this), {
            let v_1 = operand_location;
            operand_location = v_1.wrapping_add(1);
            v_1
        }) = operand_bytes[0];
        *ZoneVector::<u8>::at(Self::bytecodes(this), {
            let v_2 = operand_location;
            operand_location = v_2.wrapping_add(1);
            v_2
        }) = operand_bytes[1];
        *ZoneVector::<u8>::at(Self::bytecodes(this), {
            let v_3 = operand_location;
            operand_location = v_3.wrapping_add(1);
            v_3
        }) = operand_bytes[2];
        *ZoneVector::<u8>::at(Self::bytecodes(this), operand_location) = operand_bytes[3];
    }

    pub unsafe fn PatchJump(this: *mut Self, jump_target: usize, jump_location: usize) {
        let mut jump_bytecode = Bytecodes::FromByte(*ZoneVector::<u8>::at(Self::bytecodes(this), jump_location));
        let mut delta = jump_target.wrapping_sub(jump_location) as i32;
        let mut prefix_offset: i32 = 0;
        let mut operand_scale = operand_scale::kSingle;
        if Bytecodes::IsPrefixScalingBytecode(jump_bytecode) {
            // If a prefix scaling bytecode is emitted the target offset is one
            // less than the case of no prefix scaling bytecode.
            delta = delta.wrapping_sub(1);
            prefix_offset = 1;
            operand_scale = Bytecodes::PrefixBytecodeToOperandScale(jump_bytecode);
            jump_bytecode = Bytecodes::FromByte(*ZoneVector::<u8>::at(
                Self::bytecodes(this),
                jump_location.wrapping_add(prefix_offset as usize),
            ));
        }
        match operand_scale {
            operand_scale::kSingle => {
                Self::PatchJumpWith8BitOperand(this, jump_location, delta);
            }
            operand_scale::kDouble => {
                Self::PatchJumpWith16BitOperand(this, jump_location.wrapping_add(prefix_offset as usize), delta);
            }
            operand_scale::kQuadruple => {
                Self::PatchJumpWith32BitOperand(this, jump_location.wrapping_add(prefix_offset as usize), delta);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        (*this).unbound_jumps_ = (*this).unbound_jumps_.wrapping_sub(1);
    }

    pub unsafe fn PatchJumpTableSize(this: *mut Self, table: *mut BytecodeJumpTable, size: i32) {
        let _cmp = CmpLTImpl_i32_i32(size, BytecodeJumpTable::size(table));
        rt::check!(_cmp, V8_Fatal, c"size < table->size()");
        let switch_location = BytecodeJumpTable::switch_bytecode_offset(table);
        let operand_scale = BytecodeJumpTable::switch_bytecode_operand_scale(table);
        let switch_bytecode = Bytecodes::FromByte(*ZoneVector::<u8>::at(Self::bytecodes(this), switch_location));
        // Currently only SwitchOnGeneratorState is supported, since uses of
        // SwitchOnSmiNoFeedback can ensure that it is correctly sized.
        let _cmp = base_CmpEQImpl_T_T_424_3247d(switch_bytecode, bytecode::kSwitchOnGeneratorState);
        rt::check!(_cmp, V8_Fatal, c"switch_bytecode == Bytecode::kSwitchOnGeneratorState");
        // Verify that there is a prefix bytecode if the operand scale would need one.
        let size_operand_location =
            switch_location.wrapping_add(Bytecodes::GetOperandOffset(switch_bytecode, 2, operand_scale) as usize);
        let operand_ptr = ZoneVector::<u8>::at(Self::bytecodes(this), size_operand_location);
        match operand_scale {
            operand_scale::kSingle => {
                base_WriteUnalignedValue_usize_T_53_e5471::<u8>(
                    operand_ptr as usize,
                    checked_cast_u8_CheckOnFailure_i32(size),
                );
            }
            operand_scale::kDouble => {
                base_WriteUnalignedValue_usize_T_53_e5471::<u16>(operand_ptr as usize, checked_cast(size));
            }
            operand_scale::kQuadruple => {
                base_WriteUnalignedValue_usize_T_53_e5471::<u32>(
                    operand_ptr as usize,
                    checked_cast_u32_CheckOnFailure_i32(size),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        // Set the dead constant pool entries to Smi::zero, so that an invalid access
        // to one of them ends up hanging rather than jumping randomly.
        let constant_pool_index = BytecodeJumpTable::constant_pool_index(table);
        let mut i = size;
        while i < BytecodeJumpTable::size(table) {
            ConstantArrayBuilder::SetJumpTableSmi(
                (*this).constant_array_builder_,
                constant_pool_index.wrapping_add(i as usize),
                Smi::zero(),
            );
            i = i.wrapping_add(1);
        }
        BytecodeJumpTable::set_size(table, size);
    }

    pub unsafe fn EmitJumpLoop(this: *mut Self, node: *mut BytecodeNode, loop_header: *mut BytecodeLoopHeader) {
        let current_offset = ZoneVector::<u8>::size(Self::bytecodes(this));
        let _cmp = CmpGEImpl_usize_usize(current_offset, (*loop_header).offset());
        rt::check!(_cmp, V8_Fatal, c"current_offset >= loop_header->offset()");
        let _cmp = CmpLEImpl_usize_usize(current_offset, kMaxUInt32 as usize);
        rt::check!(_cmp, V8_Fatal, c"current_offset <= static_cast<size_t>(kMaxUInt32)");
        // Update the actual jump offset now that we know the bytecode offset of both
        // the target loop header and this JumpLoop bytecode.
        //
        // The label has been bound already so this is a backwards jump.
        let mut delta = current_offset.wrapping_sub((*loop_header).offset()) as u32;
        // This JumpLoop bytecode itself may have a kWide or kExtraWide prefix; if
        // so, bump the delta to account for it.
        let emits_prefix_bytecode = Bytecodes::OperandScaleRequiresPrefixBytecode(BytecodeNode::operand_scale(node))
            || Bytecodes::OperandScaleRequiresPrefixBytecode(Bytecodes::ScaleForUnsignedOperand(delta));
        if emits_prefix_bytecode {
            delta = delta.wrapping_add(BytecodeArrayWriter_EmitJumpLoop_kPrefixBytecodeSize as u32);
        }
        BytecodeNode::update_operand0(node, delta);
        Self::EmitBytecode(this, node);
    }
}

pub const BytecodeArrayWriter_EmitJumpLoop_kPrefixBytecodeSize: i32 = 1;

impl BytecodeArrayWriter {
    pub unsafe fn EmitJump(this: *mut Self, node: *mut BytecodeNode, label: *mut BytecodeLabel) {
        let current_offset = ZoneVector::<u8>::size(Self::bytecodes(this));
        // The label has not yet been bound so this is a forward reference
        // that will be patched when the label is bound. We create a
        // reservation in the constant pool so the jump can be patched
        // when the label is bound. The reservation means the maximum size
        // of the operand for the constant is known and the jump can
        // be emitted into the bytecode stream with space for the operand.
        (*this).unbound_jumps_ = (*this).unbound_jumps_.wrapping_add(1);
        BytecodeLabel::set_referrer(label, current_offset);
        let reserved_operand_size = ConstantArrayBuilder::CreateReservedEntry(
            Self::constant_array_builder(this),
            BytecodeNode::operand_scale(node),
        );
        match reserved_operand_size {
            operand_size::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            operand_size::kByte => {
                BytecodeNode::update_operand0(node, (*this).k8BitJumpPlaceholder);
            }
            operand_size::kShort => {
                BytecodeNode::update_operand0(node, (*this).k16BitJumpPlaceholder);
            }
            operand_size::kQuad => {
                BytecodeNode::update_operand0(node, (*this).k32BitJumpPlaceholder);
            }
            _ => {}
        }
        Self::EmitBytecode(this, node);
    }

    pub unsafe fn EmitSwitch(this: *mut Self, node: *mut BytecodeNode, jump_table: *mut BytecodeJumpTable) {
        let mut current_offset = ZoneVector::<u8>::size(Self::bytecodes(this));
        if BytecodeNode::operand_scale(node) > operand_scale::kSingle {
            // Adjust for scaling byte prefix.
            current_offset = current_offset.wrapping_add(1);
        }
        BytecodeJumpTable::set_switch_bytecode_offset(jump_table, current_offset, BytecodeNode::operand_scale(node));
        Self::EmitBytecode(this, node);
    }
}

/// Class for emitting bytecode as the final stage of the bytecode
/// generation pipeline.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriter {
    /// Constants that act as placeholders for jump operands to be
    /// patched. These have operand sizes that match the sizes of
    /// reserved constant pool entries.
    pub k8BitJumpPlaceholder: u32,
    pub k16BitJumpPlaceholder: u32,
    pub k32BitJumpPlaceholder: u32,
    pub bytecodes_: ZoneVector<u8>,
    pub unbound_jumps_: i32,
    pub source_position_table_builder_: SourcePositionTableBuilder,
    pub constant_array_builder_: *mut ConstantArrayBuilder,
    pub last_bytecode_: Bytecode,
    pub last_bytecode_offset_: usize,
    pub last_bytecode_had_source_info_: bool,
    pub elide_noneffectful_bytecodes_: bool,
    pub exit_seen_in_block_: bool,
}

impl BytecodeArrayWriter {
    #[inline]
    pub unsafe fn RemainderOfBlockIsDead(this: *const Self) -> bool { (*this).exit_seen_in_block_ }

    #[inline]
    pub unsafe fn current_bytecode_size(this: *const Self) -> usize {
        ZoneVector::<u8>::size(&raw const (*this).bytecodes_)
    }

    /// Maximum sized packed bytecode is comprised of a prefix bytecode,
    /// plus the actual bytecode, plus the maximum number of operands times
    /// the maximum operand size.
    pub const kMaxSizeOfPackedBytecode: usize =
        2 * size_of::<Bytecode>() + Bytecodes::kMaxOperands as usize * operand_size::kLast as usize;

    #[inline]
    pub unsafe fn bytecodes(this: *mut Self) -> *mut ZoneVector<u8> { &raw mut (*this).bytecodes_ }

    #[inline]
    pub unsafe fn source_position_table_builder(this: *mut Self) -> *mut SourcePositionTableBuilder {
        &raw mut (*this).source_position_table_builder_
    }

    #[inline]
    pub unsafe fn constant_array_builder(this: *mut Self) -> *mut ConstantArrayBuilder {
        (*this).constant_array_builder_
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { ZoneVector::<u8>::zone(&raw const (*this).bytecodes_) }
}

/// The most bytes that one node becomes: a prefix, the bytecode and five operands of four bytes.
const LARGEST: usize = 2 + 5 * size_of::<u32>();
