// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-array-writer.cc, src/interpreter/bytecode-array-writer.h

use crate::src::ast::modules;
use crate::src::ast::ast::{NewNumber, TheHoleValue};
use crate::src::ast::ast_value_factory::{EmptyString, Factory};
use crate::src::base::logging::{check, check_ge_2, check_le, check_lt, unreachable, v8_fatal};
use crate::src::base::memory::write_unaligned_value;
use crate::src::base::numerics::safe_conversions::{checked_cast, checked_cast_u32_i32, checked_cast_u8_i32};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::source_position_table::{RecordingMode, SourcePositionTableBuilder};
use crate::src::common::globals::{FUNCTION_ENTRY_BYTECODE_OFFSET, MAX_UINT32, SYSTEM_POINTER_SIZE};
use crate::src::copies::base::logging::cmp_eq_impl_bytecode;
use crate::src::execution::isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::{factory, factory_base};
use crate::src::heap::factory_base::{
    AllocateRaw, AllocateRawWithImmortalMap, AllocationTypeForInPlaceInternalizableString, EmptyFixedArray,
    FactoryBase, InitDontPublish, Isolate, NewRawStringWithMap, ReadOnlyRoots, RootsTable,
};
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::interpreter::bytecode_array_builder::ToSourcePositionTable;
use crate::src::interpreter::bytecode_jump_table::BytecodeJumpTable;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLoopHeader};
use crate::src::interpreter::bytecode_node::BytecodeNode;
use crate::src::interpreter::bytecode_operands::{OperandSize, implicit_register_use, operand_scale};
use crate::src::interpreter::bytecode_source_info::BytecodeSourceInfo;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::interpreter::constant_array_builder::{
    ConstantArrayBuilder, IteratorSymbol, NanValue, NewTrustedFixedArray,
};
use crate::src::interpreter::handler_table_builder::HandlerTableBuilder;
use crate::src::numbers::conversions::{BigintProcessor, Construct, StringToBigIntHelper};
use crate::src::objects::bigint::{FreshlyAllocatedBigInt, MutableBigInt, Terminate, ThrowBigintTooBig};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString};
use crate::src::objects::tagged::{Tagged, TaggedSmi};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::sandbox::bytecode_verifier::BytecodeVerifier;
use crate::src::sandbox::isolate::{ForSandbox, IsolateForSandbox};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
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
    pub constant_array_builder: *mut ConstantArrayBuilder,
    pub last_bytecode: Bytecode,
    pub last_bytecode_offset: usize,
    pub last_bytecode_had_source_info: bool,
    pub elide_noneffectful_bytecodes: bool,
    pub exit_seen_in_block: bool,
}

impl BytecodeArrayWriter {
    #[inline]
    pub unsafe fn remainder_of_block_is_dead(this: *const Self) -> bool { (*this).exit_seen_in_block }

    #[inline]
    pub unsafe fn current_bytecode_size(this: *const Self) -> usize { ZoneVector::size(&raw const (*this).bytecodes) }

    /// Maximum sized packed bytecode is comprised of a prefix bytecode,
    /// plus the actual bytecode, plus the maximum number of operands times
    /// the maximum operand size.
    pub const MAX_SIZE_OF_PACKED_BYTECODE: usize =
        2 * size_of::<Bytecode>() + Bytecodes::MAX_OPERANDS as usize * OperandSize::LAST as usize;

    #[inline]
    pub unsafe fn bytecodes(this: *mut Self) -> *mut ZoneVector<u8> { &raw mut (*this).bytecodes }

    #[inline]
    pub unsafe fn source_position_table_builder(this: *mut Self) -> *mut SourcePositionTableBuilder {
        &raw mut (*this).source_position_table_builder
    }

    #[inline]
    pub unsafe fn constant_array_builder(this: *mut Self) -> *mut ConstantArrayBuilder {
        (*this).constant_array_builder
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { ZoneVector::zone(&raw const (*this).bytecodes) }

    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        constant_array_builder: *mut ConstantArrayBuilder,
        source_position_mode: RecordingMode,
    ) {
        (*this)._8_bit_jump_placeholder = 0x7f;
        (*this)._16_bit_jump_placeholder = (*this)._8_bit_jump_placeholder | ((*this)._8_bit_jump_placeholder << 8);
        (*this)._32_bit_jump_placeholder = (*this)._16_bit_jump_placeholder | ((*this)._16_bit_jump_placeholder << 16);
        (*this).bytecodes = ZoneVector::new(zone);
        (*this).unbound_jumps = 0;
        SourcePositionTableBuilder::construct(
            &raw mut (*this).source_position_table_builder,
            zone,
            source_position_mode,
        );
        (*this).constant_array_builder = constant_array_builder;
        (*this).last_bytecode = Bytecode::Illegal;
        (*this).last_bytecode_offset = 0;
        (*this).last_bytecode_had_source_info = false;
        (*this).elide_noneffectful_bytecodes = V8_FLAGS.ignition_elide_noneffectful_bytecodes.to_value();
        (*this).exit_seen_in_block = false;
        ZoneVector::reserve(&raw mut (*this).bytecodes, 512); // Derived via experimentation.
    }

    pub unsafe fn to_bytecode_array<IsolateT: Copy, T: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        register_count: i32,
        parameter_count: u16,
        max_arguments: u16,
        handler_table: DirectHandle<TrustedByteArray>,
    ) -> Handle<BytecodeArray>
    where
        StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
        FactoryBase<T>: NewTrustedFixedArray
            + TheHoleValue
            + EmptyString
            + ReadOnlyRoots
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>
            + NewNumber
            + AllocateRawWithImmortalMap
            + Isolate<IsolateT>
            + EmptyFixedArray
            + IteratorSymbol
            + NanValue,
        IsolateT: Factory<T> + BigintProcessor + RootsTable + ForSandbox,
        TaggedSmi: modules::Handle<IsolateT, Smi>,
        T: AllocationTypeForInPlaceInternalizableString + AllocateRaw,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
        *const BytecodeWrapper: factory_base::DirectHandle<IsolateT, BytecodeWrapper>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
        Tagged<BytecodeArray>: modules::Handle<IsolateT, BytecodeArray>,
    {
        // DCHECK_EQ(0, unbound_jumps);
        let bytecode_size = ZoneVector::size(Self::bytecodes(this)) as i32;
        let frame_size = register_count.wrapping_mul(SYSTEM_POINTER_SIZE);
        let constant_pool = DirectHandle::from_handle(ConstantArrayBuilder::to_fixed_array::<IsolateT, T>(
            Self::constant_array_builder(this),
            isolate,
        ));
        let bytecode_array = FactoryBase::<T>::new_bytecode_array::<IsolateT>(
            <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            bytecode_size,
            ZoneVector::front_mut(Self::bytecodes(this)),
            frame_size,
            parameter_count,
            max_arguments,
            constant_pool,
            handler_table,
        );
        BytecodeVerifier::verify(IsolateForSandbox::new(isolate), bytecode_array, Self::zone(this));
        bytecode_array
    }

    pub unsafe fn to_source_position_table_isolate(
        this: *mut Self,
        isolate: *mut isolate::Isolate,
    ) -> DirectHandle<TrustedByteArray> {
        // DCHECK(!source_position_table_builder.lazy());
        let source_position_table = DirectHandle::<TrustedByteArray>::from_handle(
            if SourcePositionTableBuilder::omit(&raw const (*this).source_position_table_builder) {
                factory::Factory::empty_trusted_byte_array(isolate::Isolate::factory(isolate))
            } else {
                SourcePositionTableBuilder::to_source_position_table_isolate(
                    &raw mut (*this).source_position_table_builder,
                    isolate,
                )
            },
        );
        source_position_table
    }

    pub unsafe fn to_source_position_table_local_isolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> DirectHandle<TrustedByteArray> {
        // DCHECK(!source_position_table_builder.lazy());
        let source_position_table = DirectHandle::<TrustedByteArray>::from_handle(
            if SourcePositionTableBuilder::omit(&raw const (*this).source_position_table_builder) {
                FactoryBase::<LocalFactory>::empty_trusted_byte_array::<LocalIsolate, LocalHeap>(LocalIsolate::factory(
                    isolate,
                )
                    as *mut FactoryBase<LocalFactory>)
            } else {
                SourcePositionTableBuilder::to_source_position_table_local_isolate(
                    &raw mut (*this).source_position_table_builder,
                    isolate,
                )
            },
        );
        source_position_table
    }
}

rt::forward!(BytecodeArrayWriter as ToSourcePositionTable<isolate::Isolate>: to_source_position_table(this: *mut Self, isolate: *mut isolate::Isolate) -> DirectHandle<TrustedByteArray> = Self::to_source_position_table_isolate);
rt::forward!(BytecodeArrayWriter as ToSourcePositionTable<LocalIsolate>: to_source_position_table(this: *mut Self, isolate: *mut LocalIsolate) -> DirectHandle<TrustedByteArray> = Self::to_source_position_table_local_isolate);

impl BytecodeArrayWriter {
    pub unsafe fn write(this: *mut Self, node: *mut BytecodeNode) {
        rt::dcheck!(!Bytecodes::is_jump(BytecodeNode::bytecode(node)));
        if (*this).exit_seen_in_block {
            // Don't emit dead code.
            return;
        }
        Self::update_exit_seen_in_block(this, BytecodeNode::bytecode(node));
        Self::maybe_elide_last_bytecode(
            this,
            BytecodeNode::bytecode(node),
            BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)),
        );
        Self::update_source_position_table(this, node);
        Self::emit_bytecode(this, node);
    }

    pub unsafe fn write_jump(this: *mut Self, node: *mut BytecodeNode, label: *mut BytecodeLabel) {
        rt::dcheck!(Bytecodes::is_forward_jump(BytecodeNode::bytecode(node)));
        if (*this).exit_seen_in_block {
            // Don't emit dead code.
            return;
        }
        Self::update_exit_seen_in_block(this, BytecodeNode::bytecode(node));
        Self::maybe_elide_last_bytecode(
            this,
            BytecodeNode::bytecode(node),
            BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)),
        );
        Self::update_source_position_table(this, node);
        Self::emit_jump(this, node, label);
    }

    pub unsafe fn write_jump_loop(this: *mut Self, node: *mut BytecodeNode, loop_header: *mut BytecodeLoopHeader) {
        rt::dcheck!(matches!(BytecodeNode::bytecode(node), Bytecode::JumpLoop));
        if (*this).exit_seen_in_block {
            // Don't emit dead code.
            return;
        }
        Self::update_exit_seen_in_block(this, BytecodeNode::bytecode(node));
        Self::maybe_elide_last_bytecode(
            this,
            BytecodeNode::bytecode(node),
            BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)),
        );
        Self::update_source_position_table(this, node);
        Self::emit_jump_loop(this, node, loop_header);
    }

    pub unsafe fn write_switch(this: *mut Self, node: *mut BytecodeNode, jump_table: *mut BytecodeJumpTable) {
        rt::dcheck!(Bytecodes::is_switch(BytecodeNode::bytecode(node)));
        check!(!(*this).exit_seen_in_block, c"!exit_seen_in_block_");
        Self::update_exit_seen_in_block(this, BytecodeNode::bytecode(node));
        Self::maybe_elide_last_bytecode(
            this,
            BytecodeNode::bytecode(node),
            BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)),
        );
        Self::update_source_position_table(this, node);
        Self::emit_switch(this, node, jump_table);
    }

    pub unsafe fn bind_label(this: *mut Self, label: *mut BytecodeLabel) {
        rt::dcheck!((*label).has_referrer_jump());
        let current_offset = ZoneVector::size(Self::bytecodes(this));
        // Update the jump instruction's location.
        Self::patch_jump(this, current_offset, (*label).jump_offset());
        BytecodeLabel::bind(label);
        Self::start_basic_block(this);
    }

    pub unsafe fn bind_loop_header(this: *mut Self, loop_header: *mut BytecodeLoopHeader) {
        let current_offset = ZoneVector::size(Self::bytecodes(this));
        BytecodeLoopHeader::bind_to(loop_header, current_offset);
        // Don't start a basic block when the entire loop is dead.
        if (*this).exit_seen_in_block {
            return;
        }
        Self::start_basic_block(this);
    }

    pub unsafe fn bind_jump_table_entry(this: *mut Self, jump_table: *mut BytecodeJumpTable, case_value: i32) {
        // DCHECK(!jump_table->is_bound(case_value));
        let current_offset = ZoneVector::size(Self::bytecodes(this));
        let relative_jump = current_offset.wrapping_sub(BytecodeJumpTable::switch_bytecode_offset(jump_table));
        ConstantArrayBuilder::set_jump_table_smi(
            Self::constant_array_builder(this),
            BytecodeJumpTable::constant_pool_entry_for(jump_table, case_value),
            Smi::from_int(relative_jump as i32),
        );
        Self::start_basic_block(this);
    }

    pub unsafe fn bind_handler_target(
        this: *mut Self,
        handler_table_builder: *mut HandlerTableBuilder,
        handler_id: i32,
    ) {
        let current_offset = ZoneVector::size(Self::bytecodes(this));
        Self::start_basic_block(this);
        HandlerTableBuilder::set_handler_target(handler_table_builder, handler_id, current_offset);
    }

    pub unsafe fn bind_try_region_start(
        this: *mut Self,
        handler_table_builder: *mut HandlerTableBuilder,
        handler_id: i32,
    ) {
        let current_offset = ZoneVector::size(Self::bytecodes(this));
        // Try blocks don't have to be in a separate basic block, but we do have to
        // invalidate the bytecode to avoid eliding it and changing the offset.
        Self::invalidate_last_bytecode(this);
        HandlerTableBuilder::set_try_region_start(handler_table_builder, handler_id, current_offset);
    }

    pub unsafe fn bind_try_region_end(
        this: *mut Self,
        handler_table_builder: *mut HandlerTableBuilder,
        handler_id: i32,
    ) {
        // Try blocks don't have to be in a separate basic block, but we do have to
        // invalidate the bytecode to avoid eliding it and changing the offset.
        Self::invalidate_last_bytecode(this);
        let current_offset = ZoneVector::size(Self::bytecodes(this));
        HandlerTableBuilder::set_try_region_end(handler_table_builder, handler_id, current_offset);
    }

    pub unsafe fn set_function_entry_source_position(this: *mut Self, position: i32) {
        let is_statement = false;
        SourcePositionTableBuilder::add_position(
            &raw mut (*this).source_position_table_builder,
            FUNCTION_ENTRY_BYTECODE_OFFSET as usize,
            SourcePosition::new(position, SourcePosition::NOT_INLINED),
            is_statement,
            true,
        );
    }

    pub unsafe fn start_basic_block(this: *mut Self) {
        Self::invalidate_last_bytecode(this);
        (*this).exit_seen_in_block = false;
    }

    pub unsafe fn update_source_position_table(this: *mut Self, node: *const BytecodeNode) {
        let bytecode_offset = ZoneVector::size(Self::bytecodes(this)) as i32;
        let source_info = BytecodeNode::source_info(node);
        if BytecodeSourceInfo::is_valid(source_info) {
            SourcePositionTableBuilder::add_position(
                Self::source_position_table_builder(this),
                bytecode_offset as usize,
                SourcePosition::new(BytecodeSourceInfo::source_position(source_info), SourcePosition::NOT_INLINED),
                BytecodeSourceInfo::is_statement(source_info),
                BytecodeSourceInfo::is_breakable(source_info),
            );
        }
    }

    pub unsafe fn update_exit_seen_in_block(this: *mut Self, bytecode: Bytecode) {
        match bytecode {
            Bytecode::Return
            | Bytecode::Throw
            | Bytecode::ReThrow
            | Bytecode::Abort
            | Bytecode::Jump
            | Bytecode::JumpLoop
            | Bytecode::JumpConstant
            | Bytecode::SuspendGenerator => {
                (*this).exit_seen_in_block = true;
            }
            _ => {}
        }
    }

    pub unsafe fn maybe_elide_last_bytecode(this: *mut Self, next_bytecode: Bytecode, mut has_source_info: bool) {
        if !(*this).elide_noneffectful_bytecodes {
            return;
        }
        // If the last bytecode loaded the accumulator without any external effect,
        // and the next bytecode clobbers this load without reading the accumulator,
        // then the previous bytecode can be elided as it has no effect.
        if Bytecodes::is_accumulator_load_without_effects((*this).last_bytecode)
            && Bytecodes::get_implicit_register_use(next_bytecode) == implicit_register_use::WRITE_ACCUMULATOR
            && (!(*this).last_bytecode_had_source_info || !has_source_info)
        {
            // DCHECK_GT(bytecodes()->size(), last_bytecode_offset);
            ZoneVector::<u8>::resize_u8(Self::bytecodes(this), (*this).last_bytecode_offset);
            // If the last bytecode had source info we will transfer the source info
            // to this bytecode.
            has_source_info |= (*this).last_bytecode_had_source_info;
        }
        (*this).last_bytecode = next_bytecode;
        (*this).last_bytecode_had_source_info = has_source_info;
        (*this).last_bytecode_offset = ZoneVector::size(Self::bytecodes(this));
    }

    pub unsafe fn invalidate_last_bytecode(this: *mut Self) { (*this).last_bytecode = Bytecode::Illegal; }

    /// C++ appends byte by byte and asks for room each time. Here the room is there before, so a bytecode with two operands takes 30 instructions and not 120.
    pub unsafe fn emit_bytecode(this: *mut Self, node: *const BytecodeNode) {
        let bytes: *mut ZoneVector<u8> = &raw mut (*this).bytecodes;
        let address = |p| rt::Pointer::address(p) as usize;
        if address((*bytes).capacity).wrapping_sub(address((*bytes).end)) < LARGEST {
            let size = address((*bytes).end).wrapping_sub(address((*bytes).data));
            ZoneVector::<u8>::reserve(bytes, size.wrapping_add(LARGEST));
        }
        let mut to = rt::Pointer::address((*bytes).end);
        let (bytecode, scale) = ((*node).bytecode, (*node).operand_scale);
        if scale != operand_scale::SINGLE {
            *to = Bytecodes::operand_scale_to_prefix_bytecode(scale) as u8;
            to = to.add(1);
        }
        *to = bytecode as u8;
        to = to.add(1);
        let sizes = rt::Pointer::address(Bytecodes::get_operand_sizes(bytecode, scale));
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
    pub unsafe fn patch_jump_with8_bit_operand(this: *mut Self, jump_location: usize, delta: i32) {
        let mut jump_bytecode = Bytecodes::from_byte(*ZoneVector::at_mut(Self::bytecodes(this), jump_location));
        rt::dcheck!(Bytecodes::is_forward_jump(jump_bytecode));
        rt::dcheck!(Bytecodes::is_jump_immediate(jump_bytecode));
        rt::dcheck!(matches!(Bytecodes::get_operand_type(jump_bytecode, 0), OperandType::UImm));
        rt::dcheck!(delta > 0);
        let operand_location = jump_location.wrapping_add(1);
        // DCHECK_EQ(bytecodes()->at(operand_location), k8BitJumpPlaceholder);
        if Bytecodes::scale_for_unsigned_operand(delta as u32) == operand_scale::SINGLE {
            // The jump fits within the range of an UImm8 operand, so cancel
            // the reservation and jump directly.
            ConstantArrayBuilder::discard_reserved_entry(Self::constant_array_builder(this), OperandSize::Byte);
            *ZoneVector::at_mut(Self::bytecodes(this), operand_location) = delta as u8;
        } else {
            // The jump does not fit within the range of an UImm8 operand, so
            // commit reservation putting the offset into the constant pool,
            // and update the jump instruction and operand.
            let entry = ConstantArrayBuilder::commit_reserved_entry(
                Self::constant_array_builder(this),
                OperandSize::Byte,
                Smi::from_int(delta),
            );
            rt::dcheck!(matches!(Bytecodes::size_for_unsigned_operand(entry as u32), OperandSize::Byte));
            jump_bytecode = get_jump_with_constant_operand(jump_bytecode);
            *ZoneVector::at_mut(Self::bytecodes(this), jump_location) = Bytecodes::to_byte(jump_bytecode);
            *ZoneVector::at_mut(Self::bytecodes(this), operand_location) = entry as u8;
        }
    }

    pub unsafe fn patch_jump_with16_bit_operand(this: *mut Self, jump_location: usize, delta: i32) {
        let mut jump_bytecode = Bytecodes::from_byte(*ZoneVector::at_mut(Self::bytecodes(this), jump_location));
        rt::dcheck!(Bytecodes::is_forward_jump(jump_bytecode));
        rt::dcheck!(Bytecodes::is_jump_immediate(jump_bytecode));
        rt::dcheck!(matches!(Bytecodes::get_operand_type(jump_bytecode, 0), OperandType::UImm));
        rt::dcheck!(delta > 0);
        let mut operand_location = jump_location.wrapping_add(1);
        let mut operand_bytes = rt::room!([u8; 2]);
        if Bytecodes::scale_for_unsigned_operand(delta as u32) <= operand_scale::DOUBLE {
            // The jump fits within the range of an Imm16 operand, so cancel
            // the reservation and jump directly.
            ConstantArrayBuilder::discard_reserved_entry(Self::constant_array_builder(this), OperandSize::Short);
            write_unaligned_value(&raw mut operand_bytes as *mut u8 as usize, delta as u16);
        } else {
            // The jump does not fit within the range of an Imm16 operand, so
            // commit reservation putting the offset into the constant pool,
            // and update the jump instruction and operand.
            let entry = ConstantArrayBuilder::commit_reserved_entry(
                Self::constant_array_builder(this),
                OperandSize::Short,
                Smi::from_int(delta),
            );
            jump_bytecode = get_jump_with_constant_operand(jump_bytecode);
            *ZoneVector::at_mut(Self::bytecodes(this), jump_location) = Bytecodes::to_byte(jump_bytecode);
            write_unaligned_value(&raw mut operand_bytes as *mut u8 as usize, entry as u16);
        }
        // DCHECK(bytecodes()->at(operand_location) == k8BitJumpPlaceholder && bytecodes()->at(operand_location + 1) ==
        //     k8BitJumpPlaceholder);
        *ZoneVector::at_mut(Self::bytecodes(this), {
            let v = operand_location;
            operand_location = v.wrapping_add(1);
            v
        }) = operand_bytes[0];
        *ZoneVector::at_mut(Self::bytecodes(this), operand_location) = operand_bytes[1];
    }

    pub unsafe fn patch_jump_with32_bit_operand(this: *mut Self, jump_location: usize, delta: i32) {
        // DCHECK(Bytecodes::is_jump_immediate(Bytecodes::from_byte(bytecodes()->at(jump_location))));
        ConstantArrayBuilder::discard_reserved_entry(Self::constant_array_builder(this), OperandSize::Quad);
        let mut operand_bytes = rt::room!([u8; 4]);
        write_unaligned_value(&raw mut operand_bytes as *mut u8 as usize, delta as u32);
        let mut operand_location = jump_location.wrapping_add(1);
        // DCHECK(bytecodes()->at(operand_location) == k8BitJumpPlaceholder && bytecodes()->at(operand_location + 1) ==
        //     k8BitJumpPlaceholder && bytecodes()->at(operand_location + 2) == k8BitJumpPlaceholder &&
        //     bytecodes()->at(operand_location + 3) == k8BitJumpPlaceholder);
        *ZoneVector::at_mut(Self::bytecodes(this), {
            let v = operand_location;
            operand_location = v.wrapping_add(1);
            v
        }) = operand_bytes[0];
        *ZoneVector::at_mut(Self::bytecodes(this), {
            let v = operand_location;
            operand_location = v.wrapping_add(1);
            v
        }) = operand_bytes[1];
        *ZoneVector::at_mut(Self::bytecodes(this), {
            let v = operand_location;
            operand_location = v.wrapping_add(1);
            v
        }) = operand_bytes[2];
        *ZoneVector::at_mut(Self::bytecodes(this), operand_location) = operand_bytes[3];
    }

    pub unsafe fn patch_jump(this: *mut Self, jump_target: usize, jump_location: usize) {
        let mut jump_bytecode = Bytecodes::from_byte(*ZoneVector::at_mut(Self::bytecodes(this), jump_location));
        let mut delta = jump_target.wrapping_sub(jump_location) as i32;
        let mut prefix_offset: i32 = 0;
        let mut operand_scale = operand_scale::SINGLE;
        if Bytecodes::is_prefix_scaling_bytecode(jump_bytecode) {
            // If a prefix scaling bytecode is emitted the target offset is one
            // less than the case of no prefix scaling bytecode.
            delta = delta.wrapping_sub(1);
            prefix_offset = 1;
            operand_scale = Bytecodes::prefix_bytecode_to_operand_scale(jump_bytecode);
            jump_bytecode = Bytecodes::from_byte(*ZoneVector::at_mut(
                Self::bytecodes(this),
                jump_location.wrapping_add(prefix_offset as usize),
            ));
        }
        rt::dcheck!(Bytecodes::is_jump(jump_bytecode));
        match operand_scale {
            operand_scale::SINGLE => {
                Self::patch_jump_with8_bit_operand(this, jump_location, delta);
            }
            operand_scale::DOUBLE => {
                Self::patch_jump_with16_bit_operand(this, jump_location.wrapping_add(prefix_offset as usize), delta);
            }
            operand_scale::QUADRUPLE => {
                Self::patch_jump_with32_bit_operand(this, jump_location.wrapping_add(prefix_offset as usize), delta);
            }
            _ => {
                unreachable!();
            }
        }
        (*this).unbound_jumps = (*this).unbound_jumps.wrapping_sub(1);
    }

    pub unsafe fn patch_jump_table_size(this: *mut Self, table: *mut BytecodeJumpTable, size: i32) {
        check_lt!(size, BytecodeJumpTable::size(table), c"size < table->size()");
        let switch_location = BytecodeJumpTable::switch_bytecode_offset(table);
        let operand_scale = BytecodeJumpTable::switch_bytecode_operand_scale(table);
        let switch_bytecode = Bytecodes::from_byte(*ZoneVector::at_mut(Self::bytecodes(this), switch_location));
        // Currently only switch_on_generator_state is supported, since uses of
        // switch_on_smi_no_feedback can ensure that it is correctly sized.
        let _cmp = cmp_eq_impl_bytecode(switch_bytecode, Bytecode::SwitchOnGeneratorState);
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
        let operand_ptr = ZoneVector::at_mut(Self::bytecodes(this), size_operand_location);
        match operand_scale {
            operand_scale::SINGLE => {
                write_unaligned_value(operand_ptr as usize, checked_cast_u8_i32(size));
            }
            operand_scale::DOUBLE => {
                write_unaligned_value(operand_ptr as usize, checked_cast(size));
            }
            operand_scale::QUADRUPLE => {
                write_unaligned_value(operand_ptr as usize, checked_cast_u32_i32(size));
            }
            _ => {
                unreachable!();
            }
        }
        // Set the dead constant pool entries to Smi::zero, so that an invalid access
        // to one of them ends up hanging rather than jumping randomly.
        let constant_pool_index = BytecodeJumpTable::constant_pool_index(table);
        let mut i = size;
        while i < BytecodeJumpTable::size(table) {
            ConstantArrayBuilder::set_jump_table_smi(
                (*this).constant_array_builder,
                constant_pool_index.wrapping_add(i as usize),
                Smi::zero(),
            );
            i += 1;
        }
        BytecodeJumpTable::set_size(table, size);
    }

    pub unsafe fn emit_jump_loop(this: *mut Self, node: *mut BytecodeNode, loop_header: *mut BytecodeLoopHeader) {
        rt::dcheck!(matches!(BytecodeNode::bytecode(node), Bytecode::JumpLoop));
        rt::dcheck!(0 == BytecodeNode::operand(node, 0));
        let current_offset = ZoneVector::size(Self::bytecodes(this));
        check_ge_2!(current_offset, (*loop_header).offset(), c"current_offset >= loop_header->offset()");
        check_le!(current_offset, MAX_UINT32 as usize, c"current_offset <= static_cast<size_t>(kMaxUInt32)");
        // Update the actual jump offset now that we know the bytecode offset of both
        // the target loop header and this JumpLoop bytecode.
        //
        // The label has been bound already so this is a backwards jump.
        let mut delta = current_offset.wrapping_sub((*loop_header).offset()) as u32;
        // This JumpLoop bytecode itself may have a Wide or ExtraWide prefix; if
        // so, bump the delta to account for it.
        let emits_prefix_bytecode =
            Bytecodes::operand_scale_requires_prefix_bytecode(BytecodeNode::operand_scale(node))
                || Bytecodes::operand_scale_requires_prefix_bytecode(Bytecodes::scale_for_unsigned_operand(delta));
        if emits_prefix_bytecode {
            delta = delta.wrapping_add(PREFIX_BYTECODE_SIZE as u32);
            rt::dcheck!(Bytecodes::size(Bytecode::Wide, operand_scale::SINGLE) == PREFIX_BYTECODE_SIZE);
            rt::dcheck!(Bytecodes::size(Bytecode::ExtraWide, operand_scale::SINGLE) == PREFIX_BYTECODE_SIZE);
        }
        BytecodeNode::update_operand0(node, delta);
        rt::dcheck!(
            Bytecodes::operand_scale_requires_prefix_bytecode(BytecodeNode::operand_scale(node))
                == emits_prefix_bytecode
        );
        Self::emit_bytecode(this, node);
    }
}

pub const PREFIX_BYTECODE_SIZE: i32 = 1;

impl BytecodeArrayWriter {
    pub unsafe fn emit_jump(this: *mut Self, node: *mut BytecodeNode, label: *mut BytecodeLabel) {
        rt::dcheck!(Bytecodes::is_forward_jump(BytecodeNode::bytecode(node)));
        rt::dcheck!(0 == BytecodeNode::operand(node, 0));
        let current_offset = ZoneVector::size(Self::bytecodes(this));
        // The label has not yet been bound so this is a forward reference
        // that will be patched when the label is bound. We create a
        // reservation in the constant pool so the jump can be patched
        // when the label is bound. The reservation means the maximum size
        // of the operand for the constant is known and the jump can
        // be emitted into the bytecode stream with space for the operand.
        (*this).unbound_jumps = (*this).unbound_jumps.wrapping_add(1);
        BytecodeLabel::set_referrer(label, current_offset);
        let reserved_operand_size = ConstantArrayBuilder::create_reserved_entry(
            Self::constant_array_builder(this),
            OperandSize::from_raw(BytecodeNode::operand_scale(node)),
        );
        rt::dcheck!(!matches!(BytecodeNode::bytecode(node), Bytecode::JumpLoop));
        match reserved_operand_size {
            OperandSize::None => {
                unreachable!();
            }
            OperandSize::Byte => {
                BytecodeNode::update_operand0(node, (*this)._8_bit_jump_placeholder);
            }
            OperandSize::Short => {
                BytecodeNode::update_operand0(node, (*this)._16_bit_jump_placeholder);
            }
            OperandSize::Quad => {
                BytecodeNode::update_operand0(node, (*this)._32_bit_jump_placeholder);
            }
        }
        Self::emit_bytecode(this, node);
    }

    pub unsafe fn emit_switch(this: *mut Self, node: *mut BytecodeNode, jump_table: *mut BytecodeJumpTable) {
        rt::dcheck!(Bytecodes::is_switch(BytecodeNode::bytecode(node)));
        let mut current_offset = ZoneVector::size(Self::bytecodes(this));
        if BytecodeNode::operand_scale(node) > operand_scale::SINGLE {
            // Adjust for scaling byte prefix.
            current_offset = current_offset.wrapping_add(1);
        }
        BytecodeJumpTable::set_switch_bytecode_offset(jump_table, current_offset, BytecodeNode::operand_scale(node));
        Self::emit_bytecode(this, node);
    }
}

/// The most bytes that one node becomes: a prefix, the bytecode and five operands of four bytes.
const LARGEST: usize = 2 + 5 * size_of::<u32>();
