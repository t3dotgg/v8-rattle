// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-array-writer.cc, src/interpreter/bytecode-array-writer.h

use crate::src::base::logging::{check, check_ge, check_le, check_lt, unreachable, v8_fatal};
use crate::src::base::memory::write_unaligned_value;
use crate::src::base::numerics::safe_conversions::{checked_cast, checked_cast_u32_i32, checked_cast_u8_i32};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::source_position_table::{RecordingMode, SourcePositionTableBuilder};
use crate::src::common::globals::{FUNCTION_ENTRY_BYTECODE_OFFSET, MAX_UINT32, SYSTEM_POINTER_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::interpreter::bytecode_array_builder::{ToBytecodeArray, ToSourcePositionTable};
use crate::src::interpreter::bytecode_jump_table::BytecodeJumpTable;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLoopHeader};
use crate::src::interpreter::bytecode_node::BytecodeNode;
use crate::src::interpreter::bytecode_operands::{OperandSize, implicit_register_use, operand_scale};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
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
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::interpreter::bytecode_operands::OperandType};

/// Class for emitting bytecode as the final stage of the bytecode
/// generation pipeline.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriter {
    /// Constants that act as placeholders for jump operands to be
    /// patched. These have operand sizes that match the sizes of
    /// reserved constant pool entries.
    pub _8_bit_jump_placeholder: u32,
    pub _16_bit_jump_placeholder: u32,
    pub _32_bit_jump_placeholder: u32,
    pub bytecodes: ZoneVector<u8>,
    pub unbound_jumps: i32,
    pub source_position_table_builder: SourcePositionTableBuilder,
    pub constant_array_builder: Ptr<ConstantArrayBuilder>,
    pub last_bytecode: Bytecode,
    pub last_bytecode_offset: usize,
    pub last_bytecode_had_source_info: bool,
    pub elide_noneffectful_bytecodes: bool,
    pub exit_seen_in_block: bool,
}

impl BytecodeArrayWriter {
    #[inline]
    pub unsafe fn remainder_of_block_is_dead(&self) -> bool { self.exit_seen_in_block }

    #[inline]
    pub unsafe fn current_bytecode_size(&self) -> usize { self.bytecodes.size() }

    /// Maximum sized packed bytecode is comprised of a prefix bytecode,
    /// plus the actual bytecode, plus the maximum number of operands times
    /// the maximum operand size.
    pub const MAX_SIZE_OF_PACKED_BYTECODE: usize =
        2 * size_of::<Bytecode>() + Bytecodes::MAX_OPERANDS as usize * OperandSize::LAST as usize;

    pub unsafe fn update_source_position_table_raw(p0: *mut Self, p1: *const BytecodeNode) {
        (*p0).update_source_position_table(Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn bytecodes(&self) -> Ptr<ZoneVector<u8>> { self.bytecodes.p() }

    #[inline]
    pub unsafe fn source_position_table_builder(&self) -> Ptr<SourcePositionTableBuilder> {
        self.source_position_table_builder.p()
    }

    #[inline]
    pub unsafe fn constant_array_builder(&self) -> Ptr<ConstantArrayBuilder> { self.constant_array_builder }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.bytecodes.zone() }

    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        constant_array_builder: Ptr<ConstantArrayBuilder>,
        source_position_mode: RecordingMode,
    ) {
        self.m()._8_bit_jump_placeholder = 0x7f;
        self.m()._16_bit_jump_placeholder = self._8_bit_jump_placeholder | (self._8_bit_jump_placeholder << 8);
        self.m()._32_bit_jump_placeholder = self._16_bit_jump_placeholder | (self._16_bit_jump_placeholder << 16);
        self.m().bytecodes = ZoneVector::<u8>::new(zone);
        self.m().unbound_jumps = 0;
        self.source_position_table_builder.construct(zone, source_position_mode);
        self.m().constant_array_builder = constant_array_builder;
        self.m().last_bytecode = Bytecode::Illegal;
        self.m().last_bytecode_offset = 0;
        self.m().last_bytecode_had_source_info = false;
        self.m().elide_noneffectful_bytecodes = V8_FLAGS.ignition_elide_noneffectful_bytecodes.to_value();
        self.m().exit_seen_in_block = false;
        self.bytecodes.reserve(512); // Derived via experimentation.
    }

    pub unsafe fn to_bytecode_array_isolate(
        &self,
        isolate: Ptr<Isolate>,
        register_count: i32,
        parameter_count: u16,
        max_arguments: u16,
        handler_table: DirectHandle<TrustedByteArray>,
    ) -> Handle_2<BytecodeArray> {
        // DCHECK_EQ(0, unbound_jumps);
        let bytecode_size = self.bytecodes().size() as i32;
        let frame_size = register_count.wrapping_mul(SYSTEM_POINTER_SIZE);
        let constant_pool = <DirectHandle<TrustedFixedArray>>::from_handle(
            self.constant_array_builder().to_fixed_array_isolate(isolate),
        );
        let bytecode_array = isolate.factory().new_bytecode_array::<Isolate>(
            bytecode_size,
            self.bytecodes().front_mut(),
            frame_size,
            parameter_count,
            max_arguments,
            constant_pool,
            handler_table,
        );
        BytecodeVerifier::verify(IsolateForSandbox::from_isolate(isolate), bytecode_array, self.zone());
        bytecode_array
    }

    pub unsafe fn to_bytecode_array_local_isolate(
        &self,
        isolate: Ptr<LocalIsolate>,
        register_count: i32,
        parameter_count: u16,
        max_arguments: u16,
        handler_table: DirectHandle<TrustedByteArray>,
    ) -> Handle_2<BytecodeArray> {
        // DCHECK_EQ(0, unbound_jumps);
        let bytecode_size = self.bytecodes().size() as i32;
        let frame_size = register_count.wrapping_mul(SYSTEM_POINTER_SIZE);
        let constant_pool = <DirectHandle<TrustedFixedArray>>::from_handle(
            self.constant_array_builder().to_fixed_array_local_isolate(isolate),
        );
        let bytecode_array = isolate.factory().new_bytecode_array::<LocalIsolate>(
            bytecode_size,
            self.bytecodes().front_mut(),
            frame_size,
            parameter_count,
            max_arguments,
            constant_pool,
            handler_table,
        );
        BytecodeVerifier::verify(IsolateForSandbox::from_local_isolate(isolate), bytecode_array, self.zone());
        bytecode_array
    }
}

rt::forward!(BytecodeArrayWriter as ToBytecodeArray<Isolate>: to_bytecode_array(&self, isolate: Ptr<Isolate>, register_count: i32, parameter_count: u16, max_arguments: u16, handler_table: DirectHandle<TrustedByteArray>) -> Handle_2<BytecodeArray> = Self::to_bytecode_array_isolate);
rt::forward!(BytecodeArrayWriter as ToBytecodeArray<LocalIsolate>: to_bytecode_array(&self, isolate: Ptr<LocalIsolate>, register_count: i32, parameter_count: u16, max_arguments: u16, handler_table: DirectHandle<TrustedByteArray>) -> Handle_2<BytecodeArray> = Self::to_bytecode_array_local_isolate);

impl BytecodeArrayWriter {
    pub unsafe fn to_source_position_table_isolate(&self, isolate: Ptr<Isolate>) -> DirectHandle<TrustedByteArray> {
        // DCHECK(!source_position_table_builder.lazy());
        let source_position_table =
            <DirectHandle<TrustedByteArray>>::from_handle(if self.source_position_table_builder.omit() {
                isolate.factory().empty_trusted_byte_array()
            } else {
                self.source_position_table_builder.to_source_position_table_isolate(isolate)
            });
        source_position_table
    }

    pub unsafe fn to_source_position_table_local_isolate(
        &self,
        isolate: Ptr<LocalIsolate>,
    ) -> DirectHandle<TrustedByteArray> {
        // DCHECK(!source_position_table_builder.lazy());
        let source_position_table =
            <DirectHandle<TrustedByteArray>>::from_handle(if self.source_position_table_builder.omit() {
                isolate.factory().empty_trusted_byte_array()
            } else {
                self.source_position_table_builder.to_source_position_table_local_isolate(isolate)
            });
        source_position_table
    }
}

rt::forward!(BytecodeArrayWriter as ToSourcePositionTable<Isolate>: to_source_position_table(&self, isolate: Ptr<Isolate>) -> DirectHandle<TrustedByteArray> = Self::to_source_position_table_isolate);
rt::forward!(BytecodeArrayWriter as ToSourcePositionTable<LocalIsolate>: to_source_position_table(&self, isolate: Ptr<LocalIsolate>) -> DirectHandle<TrustedByteArray> = Self::to_source_position_table_local_isolate);

impl BytecodeArrayWriter {
    pub unsafe fn write(&self, node: Ptr<BytecodeNode>) {
        rt::dcheck!(!Bytecodes::is_jump(node.bytecode()));
        if self.exit_seen_in_block {
            // Don't emit dead code.
            return;
        }
        self.update_exit_seen_in_block(node.bytecode());
        self.maybe_elide_last_bytecode(node.bytecode(), node.source_info().is_valid());
        self.update_source_position_table(node);
        Self::emit_bytecode(self.p().raw(), node.raw());
    }

    pub unsafe fn write_jump(&self, node: Ptr<BytecodeNode>, label: Ptr<BytecodeLabel>) {
        rt::dcheck!(Bytecodes::is_forward_jump(node.bytecode()));
        if self.exit_seen_in_block {
            // Don't emit dead code.
            return;
        }
        self.update_exit_seen_in_block(node.bytecode());
        self.maybe_elide_last_bytecode(node.bytecode(), node.source_info().is_valid());
        self.update_source_position_table(node);
        self.emit_jump(node, label);
    }

    pub unsafe fn write_jump_loop(&self, node: Ptr<BytecodeNode>, loop_header: Ptr<BytecodeLoopHeader>) {
        rt::dcheck!(matches!(node.bytecode(), Bytecode::JumpLoop));
        if self.exit_seen_in_block {
            // Don't emit dead code.
            return;
        }
        self.update_exit_seen_in_block(node.bytecode());
        self.maybe_elide_last_bytecode(node.bytecode(), node.source_info().is_valid());
        self.update_source_position_table(node);
        self.emit_jump_loop(node, loop_header);
    }

    pub unsafe fn write_switch(&self, node: Ptr<BytecodeNode>, jump_table: Ptr<BytecodeJumpTable>) {
        rt::dcheck!(Bytecodes::is_switch(node.bytecode()));
        check!(!self.exit_seen_in_block, c"!exit_seen_in_block_");
        self.update_exit_seen_in_block(node.bytecode());
        self.maybe_elide_last_bytecode(node.bytecode(), node.source_info().is_valid());
        self.update_source_position_table(node);
        self.emit_switch(node, jump_table);
    }

    pub unsafe fn bind_label(&self, label: Ptr<BytecodeLabel>) {
        rt::dcheck!(label.has_referrer_jump());
        let current_offset = self.bytecodes().size();
        // Update the jump instruction's location.
        self.patch_jump(current_offset, label.jump_offset());
        label.bind();
        self.start_basic_block();
    }

    pub unsafe fn bind_loop_header(&self, loop_header: Ptr<BytecodeLoopHeader>) {
        let current_offset = self.bytecodes().size();
        loop_header.bind_to(current_offset);
        // Don't start a basic block when the entire loop is dead.
        if self.exit_seen_in_block {
            return;
        }
        self.start_basic_block();
    }

    pub unsafe fn bind_jump_table_entry(&self, jump_table: Ptr<BytecodeJumpTable>, case_value: i32) {
        // DCHECK(!jump_table->is_bound(case_value));
        let current_offset = self.bytecodes().size();
        let relative_jump = current_offset.wrapping_sub(jump_table.switch_bytecode_offset());
        self.constant_array_builder()
            .set_jump_table_smi(jump_table.constant_pool_entry_for(case_value), Smi::from_int(relative_jump as i32));
        self.start_basic_block();
    }

    pub unsafe fn bind_handler_target(&self, handler_table_builder: Ptr<HandlerTableBuilder>, handler_id: i32) {
        let current_offset = self.bytecodes().size();
        self.start_basic_block();
        handler_table_builder.set_handler_target(handler_id, current_offset);
    }

    pub unsafe fn bind_try_region_start(&self, handler_table_builder: Ptr<HandlerTableBuilder>, handler_id: i32) {
        let current_offset = self.bytecodes().size();
        // Try blocks don't have to be in a separate basic block, but we do have to
        // invalidate the bytecode to avoid eliding it and changing the offset.
        self.invalidate_last_bytecode();
        handler_table_builder.set_try_region_start(handler_id, current_offset);
    }

    pub unsafe fn bind_try_region_end(&self, handler_table_builder: Ptr<HandlerTableBuilder>, handler_id: i32) {
        // Try blocks don't have to be in a separate basic block, but we do have to
        // invalidate the bytecode to avoid eliding it and changing the offset.
        self.invalidate_last_bytecode();
        let current_offset = self.bytecodes().size();
        handler_table_builder.set_try_region_end(handler_id, current_offset);
    }

    pub unsafe fn set_function_entry_source_position(&self, position: i32) {
        let is_statement = false;
        self.source_position_table_builder.add_position(
            FUNCTION_ENTRY_BYTECODE_OFFSET as usize,
            SourcePosition::new(position, SourcePosition::NOT_INLINED),
            is_statement,
            true,
        );
    }

    pub unsafe fn start_basic_block(&self) {
        self.invalidate_last_bytecode();
        self.m().exit_seen_in_block = false;
    }

    pub unsafe fn update_source_position_table(&self, node: Ptr<BytecodeNode>) {
        let bytecode_offset = self.bytecodes().size() as i32;
        let source_info = node.source_info();
        if source_info.is_valid() {
            self.source_position_table_builder().add_position(
                bytecode_offset as usize,
                SourcePosition::new(source_info.source_position(), SourcePosition::NOT_INLINED),
                source_info.is_statement(),
                source_info.is_breakable(),
            );
        }
    }

    pub unsafe fn update_exit_seen_in_block(&self, bytecode: Bytecode) {
        match bytecode {
            Bytecode::Return
            | Bytecode::Throw
            | Bytecode::ReThrow
            | Bytecode::Abort
            | Bytecode::Jump
            | Bytecode::JumpLoop
            | Bytecode::JumpConstant
            | Bytecode::SuspendGenerator => {
                self.m().exit_seen_in_block = true;
            }
            _ => {}
        }
    }

    pub unsafe fn maybe_elide_last_bytecode(&self, next_bytecode: Bytecode, mut has_source_info: bool) {
        if !self.elide_noneffectful_bytecodes {
            return;
        }
        // If the last bytecode loaded the accumulator without any external effect,
        // and the next bytecode clobbers this load without reading the accumulator,
        // then the previous bytecode can be elided as it has no effect.
        if Bytecodes::is_accumulator_load_without_effects(self.last_bytecode)
            && Bytecodes::get_implicit_register_use(next_bytecode) == implicit_register_use::WRITE_ACCUMULATOR
            && (!self.last_bytecode_had_source_info || !has_source_info)
        {
            // DCHECK_GT(bytecodes()->size(), last_bytecode_offset);
            self.bytecodes().resize_u8(self.last_bytecode_offset);
            // If the last bytecode had source info we will transfer the source info
            // to this bytecode.
            has_source_info |= self.last_bytecode_had_source_info;
        }
        self.m().last_bytecode = next_bytecode;
        self.m().last_bytecode_had_source_info = has_source_info;
        self.m().last_bytecode_offset = self.bytecodes().size();
    }

    pub unsafe fn invalidate_last_bytecode(&self) { self.m().last_bytecode = Bytecode::Illegal; }

    /// C++ appends byte by byte and asks for room each time. Here the room is there before, so a bytecode with two operands takes 30 instructions and not 120.
    pub unsafe fn emit_bytecode(this: *mut Self, node: *const BytecodeNode) {
        let bytes: *mut ZoneVector<u8> = &raw mut (*this).bytecodes;
        let address = |p| rt::Pointer::address(p) as usize;
        if address((*bytes).capacity).wrapping_sub(address((*bytes).end)) < LARGEST {
            let size = address((*bytes).end).wrapping_sub(address((*bytes).data));
            ZoneVector::<u8>::reserve_raw(bytes, size.wrapping_add(LARGEST));
        }
        let mut to = rt::Pointer::address((*bytes).end);
        let (bytecode, scale) = ((*node).bytecode, (*node).operand_scale);
        if scale != operand_scale::SINGLE {
            *to = Bytecodes::operand_scale_to_prefix_bytecode(scale) as u8;
            to = to.add(1);
        }
        *to = bytecode as u8;
        to = to.add(1);
        let sizes = rt::Pointer::address(Bytecodes::get_operand_sizes_raw(bytecode, scale));
        let operands = (&raw const (*node).operands).cast::<u32>();
        for i in 0..(*node).operand_count as isize {
            // An operand's size is its number of bytes. What these four are too many the next operand overwrites.
            to.cast::<u32>().write_unaligned(*operands.offset(i));
            to = to.add(*sizes.offset(i) as usize);
        }
        (*bytes).end = to.into();
    }
}

pub unsafe fn get_jump_with_constant_operand(jump_bytecode: Bytecode) -> Bytecode {
    match jump_bytecode {
        Bytecode::Jump => Bytecode::JumpConstant,
        Bytecode::JumpIfTrue => Bytecode::JumpIfTrueConstant,
        Bytecode::JumpIfFalse => Bytecode::JumpIfFalseConstant,
        Bytecode::JumpIfToBooleanTrue => Bytecode::JumpIfToBooleanTrueConstant,
        Bytecode::JumpIfToBooleanFalse => Bytecode::JumpIfToBooleanFalseConstant,
        Bytecode::JumpIfNull => Bytecode::JumpIfNullConstant,
        Bytecode::JumpIfNotNull => Bytecode::JumpIfNotNullConstant,
        Bytecode::JumpIfUndefined => Bytecode::JumpIfUndefinedConstant,
        Bytecode::JumpIfNotUndefined => Bytecode::JumpIfNotUndefinedConstant,
        Bytecode::JumpIfUndefinedOrNull => Bytecode::JumpIfUndefinedOrNullConstant,
        Bytecode::JumpIfJSReceiver => Bytecode::JumpIfJSReceiverConstant,
        Bytecode::JumpIfForInDone => Bytecode::JumpIfForInDoneConstant,
        _ => unreachable!(),
    }
}

impl BytecodeArrayWriter {
    pub unsafe fn patch_jump_with8_bit_operand(&self, jump_location: usize, delta: i32) {
        let mut jump_bytecode = Bytecodes::from_byte(*self.bytecodes().at_mut(jump_location));
        rt::dcheck!(Bytecodes::is_forward_jump(jump_bytecode));
        rt::dcheck!(Bytecodes::is_jump_immediate(jump_bytecode));
        rt::dcheck!(matches!(Bytecodes::get_operand_type(jump_bytecode, 0), OperandType::UImm));
        rt::dcheck!(delta > 0);
        let operand_location = jump_location.wrapping_add(1);
        // DCHECK_EQ(bytecodes()->at(operand_location), k8BitJumpPlaceholder);
        if Bytecodes::scale_for_unsigned_operand(delta as u32) == operand_scale::SINGLE {
            // The jump fits within the range of an UImm8 operand, so cancel
            // the reservation and jump directly.
            self.constant_array_builder().discard_reserved_entry(OperandSize::Byte);
            *self.bytecodes().at_mut(operand_location).m() = delta as u8;
        } else {
            // The jump does not fit within the range of an UImm8 operand, so
            // commit reservation putting the offset into the constant pool,
            // and update the jump instruction and operand.
            let entry = self.constant_array_builder().commit_reserved_entry(OperandSize::Byte, Smi::from_int(delta));
            rt::dcheck!(matches!(Bytecodes::size_for_unsigned_operand(entry as u32), OperandSize::Byte));
            jump_bytecode = get_jump_with_constant_operand(jump_bytecode);
            *self.bytecodes().at_mut(jump_location).m() = Bytecodes::to_byte(jump_bytecode);
            *self.bytecodes().at_mut(operand_location).m() = entry as u8;
        }
    }

    pub unsafe fn patch_jump_with16_bit_operand(&self, jump_location: usize, delta: i32) {
        let mut jump_bytecode = Bytecodes::from_byte(*self.bytecodes().at_mut(jump_location));
        rt::dcheck!(Bytecodes::is_forward_jump(jump_bytecode));
        rt::dcheck!(Bytecodes::is_jump_immediate(jump_bytecode));
        rt::dcheck!(matches!(Bytecodes::get_operand_type(jump_bytecode, 0), OperandType::UImm));
        rt::dcheck!(delta > 0);
        let mut operand_location = jump_location.wrapping_add(1);
        let mut operand_bytes = rt::room!([u8; 2]);
        if Bytecodes::scale_for_unsigned_operand(delta as u32) <= operand_scale::DOUBLE {
            // The jump fits within the range of an Imm16 operand, so cancel
            // the reservation and jump directly.
            self.constant_array_builder().discard_reserved_entry(OperandSize::Short);
            write_unaligned_value(operand_bytes.p().cast::<u8>().raw() as usize, delta as u16);
        } else {
            // The jump does not fit within the range of an Imm16 operand, so
            // commit reservation putting the offset into the constant pool,
            // and update the jump instruction and operand.
            let entry = self.constant_array_builder().commit_reserved_entry(OperandSize::Short, Smi::from_int(delta));
            jump_bytecode = get_jump_with_constant_operand(jump_bytecode);
            *self.bytecodes().at_mut(jump_location).m() = Bytecodes::to_byte(jump_bytecode);
            write_unaligned_value(operand_bytes.p().cast::<u8>().raw() as usize, entry as u16);
        }
        // DCHECK(bytecodes()->at(operand_location) == k8BitJumpPlaceholder && bytecodes()->at(operand_location + 1) ==
        //     k8BitJumpPlaceholder);
        *self
            .bytecodes()
            .at_mut({
                let v = operand_location;
                operand_location = v.wrapping_add(1);
                v
            })
            .m() = operand_bytes[0];
        *self.bytecodes().at_mut(operand_location).m() = operand_bytes[1];
    }

    pub unsafe fn patch_jump_with32_bit_operand(&self, jump_location: usize, delta: i32) {
        // DCHECK(Bytecodes::is_jump_immediate(Bytecodes::from_byte(bytecodes()->at(jump_location))));
        self.constant_array_builder().discard_reserved_entry(OperandSize::Quad);
        let mut operand_bytes = rt::room!([u8; 4]);
        write_unaligned_value(operand_bytes.p().cast::<u8>().raw() as usize, delta as u32);
        let mut operand_location = jump_location.wrapping_add(1);
        // DCHECK(bytecodes()->at(operand_location) == k8BitJumpPlaceholder && bytecodes()->at(operand_location + 1) ==
        //     k8BitJumpPlaceholder && bytecodes()->at(operand_location + 2) == k8BitJumpPlaceholder &&
        //     bytecodes()->at(operand_location + 3) == k8BitJumpPlaceholder);
        *self
            .bytecodes()
            .at_mut({
                let v = operand_location;
                operand_location = v.wrapping_add(1);
                v
            })
            .m() = operand_bytes[0];
        *self
            .bytecodes()
            .at_mut({
                let v = operand_location;
                operand_location = v.wrapping_add(1);
                v
            })
            .m() = operand_bytes[1];
        *self
            .bytecodes()
            .at_mut({
                let v = operand_location;
                operand_location = v.wrapping_add(1);
                v
            })
            .m() = operand_bytes[2];
        *self.bytecodes().at_mut(operand_location).m() = operand_bytes[3];
    }

    pub unsafe fn patch_jump(&self, jump_target: usize, jump_location: usize) {
        let mut jump_bytecode = Bytecodes::from_byte(*self.bytecodes().at_mut(jump_location));
        let mut delta = jump_target.wrapping_sub(jump_location) as i32;
        let mut prefix_offset: i32 = 0;
        let mut operand_scale = operand_scale::SINGLE;
        if Bytecodes::is_prefix_scaling_bytecode(jump_bytecode) {
            // If a prefix scaling bytecode is emitted the target offset is one
            // less than the case of no prefix scaling bytecode.
            delta = delta.wrapping_sub(1);
            prefix_offset = 1;
            operand_scale = Bytecodes::prefix_bytecode_to_operand_scale(jump_bytecode);
            jump_bytecode =
                Bytecodes::from_byte(*self.bytecodes().at_mut(jump_location.wrapping_add(prefix_offset as usize)));
        }
        rt::dcheck!(Bytecodes::is_jump(jump_bytecode));
        match operand_scale {
            operand_scale::SINGLE => {
                self.patch_jump_with8_bit_operand(jump_location, delta);
            }
            operand_scale::DOUBLE => {
                self.patch_jump_with16_bit_operand(jump_location.wrapping_add(prefix_offset as usize), delta);
            }
            operand_scale::QUADRUPLE => {
                self.patch_jump_with32_bit_operand(jump_location.wrapping_add(prefix_offset as usize), delta);
            }
            _ => {
                unreachable!();
            }
        }
        self.m().unbound_jumps = self.unbound_jumps.wrapping_sub(1);
    }

    pub unsafe fn patch_jump_table_size(&self, table: Ptr<BytecodeJumpTable>, size: i32) {
        check_lt!(size, table.size(), c"size < table->size()");
        let switch_location = table.switch_bytecode_offset();
        let operand_scale = table.switch_bytecode_operand_scale();
        let switch_bytecode = Bytecodes::from_byte(*self.bytecodes().at_mut(switch_location));
        // Currently only switch_on_generator_state is supported, since uses of
        // switch_on_smi_no_feedback can ensure that it is correctly sized.
        let _cmp = matches!(switch_bytecode, Bytecode::SwitchOnGeneratorState);
        rt::check!(_cmp, v8_fatal, c"switch_bytecode == Bytecode::kSwitchOnGeneratorState");
        rt::dcheck!(Bytecodes::is_switch(switch_bytecode));
        // Verify that there is a prefix bytecode if the operand scale would need one.
        // DCHECK_IMPLIES(operand_scale > OperandScale::SINGLE, operand_scale ==
        //     Bytecodes::prefix_bytecode_to_operand_scale(Bytecodes::from_byte(bytecodes()->at(switch_location - 1))));
        rt::dcheck!(matches!(Bytecodes::get_operand_type(switch_bytecode, 0), OperandType::Reg));
        rt::dcheck!(matches!(Bytecodes::get_operand_type(switch_bytecode, 1), OperandType::ConstantPoolIndex));
        rt::dcheck!(matches!(Bytecodes::get_operand_type(switch_bytecode, 2), OperandType::UImm));
        let size_operand_location =
            switch_location.wrapping_add(Bytecodes::get_operand_offset(switch_bytecode, 2, operand_scale) as usize);
        let operand_ptr = self.bytecodes().at_mut(size_operand_location);
        match operand_scale {
            operand_scale::SINGLE => {
                write_unaligned_value(operand_ptr.raw() as usize, checked_cast_u8_i32(size));
            }
            operand_scale::DOUBLE => {
                write_unaligned_value(operand_ptr.raw() as usize, checked_cast(size));
            }
            operand_scale::QUADRUPLE => {
                write_unaligned_value(operand_ptr.raw() as usize, checked_cast_u32_i32(size));
            }
            _ => {
                unreachable!();
            }
        }
        // Set the dead constant pool entries to Smi::zero, so that an invalid access
        // to one of them ends up hanging rather than jumping randomly.
        let constant_pool_index = table.constant_pool_index();
        let mut i = size;
        while i < table.size() {
            self.constant_array_builder.set_jump_table_smi(constant_pool_index.wrapping_add(i as usize), Smi::zero());
            i += 1;
        }
        table.set_size(size);
    }

    pub unsafe fn emit_jump_loop(&self, node: Ptr<BytecodeNode>, loop_header: Ptr<BytecodeLoopHeader>) {
        rt::dcheck!(matches!(node.bytecode(), Bytecode::JumpLoop));
        rt::dcheck!(0 == node.operand(0));
        let current_offset = self.bytecodes().size();
        check_ge!(current_offset, (*loop_header).offset(), c"current_offset >= loop_header->offset()");
        check_le!(current_offset, MAX_UINT32 as usize, c"current_offset <= static_cast<size_t>(kMaxUInt32)");
        // Update the actual jump offset now that we know the bytecode offset of both
        // the target loop header and this JumpLoop bytecode.
        //
        // The label has been bound already so this is a backwards jump.
        let mut delta = current_offset.wrapping_sub((*loop_header).offset()) as u32;
        // This JumpLoop bytecode itself may have a Wide or ExtraWide prefix; if
        // so, bump the delta to account for it.
        let emits_prefix_bytecode = Bytecodes::operand_scale_requires_prefix_bytecode(node.operand_scale())
            || Bytecodes::operand_scale_requires_prefix_bytecode(Bytecodes::scale_for_unsigned_operand(delta));
        if emits_prefix_bytecode {
            delta = delta.wrapping_add(PREFIX_BYTECODE_SIZE as u32);
            rt::dcheck!(Bytecodes::size(Bytecode::Wide, operand_scale::SINGLE) == PREFIX_BYTECODE_SIZE);
            rt::dcheck!(Bytecodes::size(Bytecode::ExtraWide, operand_scale::SINGLE) == PREFIX_BYTECODE_SIZE);
        }
        node.update_operand0(delta);
        rt::dcheck!(Bytecodes::operand_scale_requires_prefix_bytecode(node.operand_scale()) == emits_prefix_bytecode);
        Self::emit_bytecode(self.p().raw(), node.raw());
    }
}

pub const PREFIX_BYTECODE_SIZE: i32 = 1;

impl BytecodeArrayWriter {
    pub unsafe fn emit_jump(&self, node: Ptr<BytecodeNode>, label: Ptr<BytecodeLabel>) {
        rt::dcheck!(Bytecodes::is_forward_jump(node.bytecode()));
        rt::dcheck!(0 == node.operand(0));
        let current_offset = self.bytecodes().size();
        // The label has not yet been bound so this is a forward reference
        // that will be patched when the label is bound. We create a
        // reservation in the constant pool so the jump can be patched
        // when the label is bound. The reservation means the maximum size
        // of the operand for the constant is known and the jump can
        // be emitted into the bytecode stream with space for the operand.
        self.m().unbound_jumps = self.unbound_jumps.wrapping_add(1);
        label.set_referrer(current_offset);
        let reserved_operand_size =
            self.constant_array_builder().create_reserved_entry(OperandSize::from_raw(node.operand_scale()));
        rt::dcheck!(!matches!(node.bytecode(), Bytecode::JumpLoop));
        match reserved_operand_size {
            OperandSize::None => {
                unreachable!();
            }
            OperandSize::Byte => {
                node.update_operand0(self._8_bit_jump_placeholder);
            }
            OperandSize::Short => {
                node.update_operand0(self._16_bit_jump_placeholder);
            }
            OperandSize::Quad => {
                node.update_operand0(self._32_bit_jump_placeholder);
            }
        }
        Self::emit_bytecode(self.p().raw(), node.raw());
    }

    pub unsafe fn emit_switch(&self, node: Ptr<BytecodeNode>, jump_table: Ptr<BytecodeJumpTable>) {
        rt::dcheck!(Bytecodes::is_switch(node.bytecode()));
        let mut current_offset = self.bytecodes().size();
        if node.operand_scale() > operand_scale::SINGLE {
            // Adjust for scaling byte prefix.
            current_offset = current_offset.wrapping_add(1);
        }
        jump_table.set_switch_bytecode_offset(current_offset, node.operand_scale());
        Self::emit_bytecode(self.p().raw(), node.raw());
    }
}

/// The most bytes that one node becomes: a prefix, the bytecode and five operands of four bytes.
const LARGEST: usize = 2 + 5 * size_of::<u32>();
